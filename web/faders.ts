/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the FADERS rack: the state of the console from the TAP, its constants, and the changes to it.
 *
 * Why a separate file: the TAP does the mixing (SUB MODULE - Faders.WBSps.ca/rust, /api/faders). The faces only show the state and
 * send the changes.
 *
 * - The M470F channels (user, 2026-12-09: "so i think we need to make 16 mono channels and routers"; now 128). Channel
 *   n is position n of the placement: its name and level.
 * - The eight M473 sub-groups of the SUMMING tab (summing.ts).
 * - Each strip has a fader, PAN and channel ON onto MASTER 1 / 2, the SUB buses (in pairs, PAN between them) and the four
 *   auxiliary sends (before or after the fader). The TAP transmits MASTER, SUB and auxiliary as three flows.
 *
 * This file polls GET /api/faders four times a second while the rack shows. It shows a change at once and sends it. The
 * next poll gives the TAP's state.
 *
 * Used by: index.ts, M470F.ts, summing.ts, console-inserts.ts and the other files of this face; Channels.WBSps.ca
 * (through src/modules/console-size.ts).
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';
import { clearKeyName, clearListenKeys, listenKeysLit, listenWords, type ListenKeysLit } from './listen-clear';

/** The address of the TAP. Why: the TAP does the mixing and keeps the state. */
const DAEMON = tapBase();

/**
 * The types of GET /api/faders: `Aux`, `FaderCh`, `Group`, `AuxMaster`, `Bus`, `Buses`, `SumOut`, `OutBus` and the reply, `Faders`; and
 * of the POST body, FadersPost.
 *
 * Why: they come from the Rust structs of the TAP (rust/src/types.rs and body.rs → rust/schema/faders*.schema.json →
 * tools/gen-types.mjs of the XTM (Ward-Beck XTM console) → api-types.ts). A field renamed in Rust then fails the type check here (#22).
 */
export type { Aux, FaderCh, Group, AuxMaster, Gca, Bus, Buses, SumOut, OutBus, Faders, FadersPost } from './api-types';
import type { Aux, Bus, FaderCh, Faders, FadersPost, Gca, Group } from './api-types';
import { groupIsShut, groupMark, groupSum } from './group-state';
import { taperDecibels, taperPosition } from './send-taper';
/** An INSERT return: the ROUTER destination `INS CH n` / `INS SG n` (apps/router of the TAP, out 13 … 44). `inputs`: what
 *  is routed there. `channels` > 0 while its flow runs (no flow while nothing is routed). */
export interface InsertReturn { flow: string; label: string; inputs: string[]; channels: number }
/** The INSERT point of a return: before the fader on a channel (`'ch'`) or a sub-group (`'sg'`), and on a channel also
 *  before the equaliser (`'pre_eq'`) and after the fader (`'post'`). The ROUTER names them `ins_<kind>`. */
export type InsertKind = 'ch' | 'sg' | 'pre_eq' | 'post';

/**
 * The number of channels: 128, sixteen banks of eight (user, 2026-12-10: "I would like there to be 24 faders. 3 racks
 * of 8"; 2026-12-12: "add channel 25-48 and their routers and channels accordingly. These are not placed. just wild
 * user specific usages"; 2026-12-13: "Make the console 128 channels wide"). A channel costs the TAP nothing until a
 * flow is assigned to it, and a bank of the face is built only when its tab first shows (index.ts drawShown).
 */
export const CHANNELS = 128;
/** The number of channels that a placement fills (25 … 128 are the user's own). */
export const PLACED = 24;
/** The console's width before 2026-12-13: channel 49 on take insert copies 100 + n (equaliserId, compressorId). */
const WIDE = 48;
/** The number of M473 sub-groups. */
export const GROUPS = 8;
/** The number of SUB buses, SUB 1-8 (user, 2026-12-06: "make 8 subs please"). */
export const SUBS = 8;
/** The range of SENSITIVITY, the input trim: ±20 decibels. */
export const SENSITIVITY_MINIMUM = -20, SENSITIVITY_MAXIMUM = 20;
/** Gives the id of copy `k` of model `m`: "M466" for 1, else "M466.k". Why: copy 1 of a rack module has no number. */
const nth = (model: string, copy: number) => (copy === 1 ? model : `${model}.${copy}`);
/** Gives the equaliser module of channel n, between the router and the fader (user, 2026-12-10): M462B.11 … .18 for channel 1-8,
 *  M462A.11 … .18 for 9-16, M462.11 … .18 for 17-24, then the same at .51 … .58 for 25-48. Channel 49-128: copy 100 + n,
 *  the model going round by bank (M462B.149 … .156, M462A.157 …). Why: the same as insert_module of the TAP
 *  (SUB MODULE - Faders.WBSps.ca/rust names.rs); console-inserts.ts draws them. */
export const equaliserId = (channel: number) => {
  if (channel > WIDE) return `${['M462B', 'M462A', 'M462'][Math.floor((channel - 1) / 8) % 3]}.${100 + channel}`;
  const placedIndex = (channel - 1) % PLACED;
  return `${['M462B', 'M462A', 'M462'][Math.floor(placedIndex / 8)]}.${(channel > PLACED ? 51 : 11) + (placedIndex % 8)}`;
};
/** Gives the COMPRESSOR module of channel n: M466, M466.2 … .24, then M466.51 … .74 for 25-48 (.31 … .48 are the sub-groups'
 *  and the INTERCOM's), M466.149 … .228 for 49-128. Why: the same as insert_module of the TAP. */
export const compressorId = (channel: number) => (channel > WIDE ? `M466.${100 + channel}` : channel > PLACED ? `M466.${50 + channel - PLACED}` : nth('M466', channel));
/** The ranges of the fader and the auxiliary sends, decibels. The bottom is off. Why: the same ranges as the TAP. */
export const FADER_OFF = -80, FADER_MAXIMUM = 15, AUXILIARY_OFF = -60, AUXILIARY_MAXIMUM = 10;
/**
 * The taper of the P&G fader (user, 2026-12-07: "0 at the top", the photograph of the fader of the console): 0 at the
 * top, then the attenuation 5 10 15 20 30 40 50 60 70, down to ∞ (off, FADER_OFF). Each mark is where the scale of the
 * photograph has it (0 = the bottom of the travel, 1 = the top).
 * The levels here are the gain: the top (mark 0) is +15 decibels and unity (0 decibels) is the mark −15, where a fader starts
 * (user, 2026-12-16: "across all things 0 is the top and -15 is unity and the starting point").
 * FADER_RANGE in SUB MODULE - Faders.WBSps.ca/rust is the same −80 … +15.
 *
 * Why: the cap must sit at the same mark as on the real fader.
 */
export const FADER_TAPER: [number, number][] = [
  [15, 1], [10, 0.8784], [5, 0.7621], [0, 0.6315], [-5, 0.517], [-15, 0.3918], [-25, 0.2683], [-35, 0.1556],
  [-45, 0.1002], [-55, 0.0465], [FADER_OFF, 0],
];
/** Gives the level as the scale of the fader reads it: 0 at the top, −15 at unity. Why: the words of a fader agree with
 *  its marks. */
export const faderMark = (decibels: number): string => (decibels <= FADER_OFF ? 'OFF' : decibels === 0 ? '−15 dB (unity)' : decibels >= FADER_MAXIMUM ? '0 dB (full)' : `−${(FADER_MAXIMUM - decibels).toFixed(1)} dB`);
/** Gives the position of the cap for a level in decibels: 0 bottom … 1 top. Why: the faders draw the cap from the level. */
export function faderPosition(decibels: number): number {
  return taperPosition(FADER_TAPER, decibels);
}
/** Gives the level in decibels for a position of the cap, to 0.5 decibels (the bottom is off). Why: a drag sets the level. */
export function faderDecibels(position: number): number {
  return taperDecibels(FADER_TAPER, position);
}
/** The transmitters of the rack. Why: a channel must not take them (a loop). */
export const OWN = ['wbs-faders-master', 'wbs-faders-sub', 'wbs-faders-aux'];

/**
 * Gives channel `ch` with the defaults of the TAP. Why: the face draws the rack before the first poll.
 * It has no `second`, as the reply of a TAP from before the second input: the key IN 1 / IN 2 is made when a TAP
 * answers with one, so the launch of the console builds no control that nobody can use yet (second-input.ts).
 */
const freshChannel = (channel: number): FaderCh => ({
  ch: channel, stereo: false, flow: '', label: '', sens_db: 0, filt: true, comp: false, filt_module: '', comp_module: '', ins: false, ins_send: '', ins_ret: '', ins_label: '',
  ins_pre_eq: false, ins_pre_eq_send: '', ins_pre_eq_ret: '', ins_pre_eq_label: '', ins_post: false, ins_post_send: '', ins_post_ret: '', ins_post_label: '',
  level_db: 0, pan: 0, push: 0, pull: 0, on: true, solo: false, solo_safe: false, pfl: false, afl: false, m1: true, m2: true, tracks: [], track_pan: false,
  subs: Array(SUBS).fill(false), gca: 0, aux: Array.from({ length: 8 }, () => 0).map(() => ({ level_db: AUXILIARY_OFF, pre: false, on: true, pan: null, rear: 0 })), dbfs: [], fader_open: true, on_air: false, tone: false, tone_from: '',
  input: 1, input_in_use: 1, trims_linked: false, fall_back: false, input_dbfs: [[], []], inputs_on_air: [false, false],
  replay_set: false, replay: false, replay_flow: '',
} as Omit<FaderCh, 'second'> as FaderCh);
/** Puts the track and SUB assigns of a POST on a channel as the TAP will: a TAP without the track busses has no list. */
function applyAssigns(channel: FaderCh, tracks?: Record<string, boolean>, subs?: boolean[] | Record<string, boolean>): void {
  if (Array.isArray(subs)) channel.subs = subs;
  else for (const [number, on] of Object.entries(subs ?? {})) channel.subs[Number(number) - 1] = on;
  for (const [number, on] of Object.entries(channel.tracks ? tracks ?? {} : {})) channel.tracks = [...channel.tracks.filter((track) => track !== Number(number)), ...(on ? [Number(number)] : [])];
}
/** Gives a bus without levels. */
const freshBus = (flow: string): Bus => ({ flow, dbfs: [] });
/** Gives sub-group `group` with the defaults of the TAP. */
const freshGroup = (group: number): Group => ({
  group, sub: group, flow: '', label: '', channels: 0, filt: true, comp: true, filt_module: '', comp_module: '', ins: false, ins_send: '', ins_ret: '', ins_label: '',
  level_db: 0, on: true, m1: true, m2: true, aux: Array.from({ length: 8 }, () => 0).map(() => ({ level_db: AUXILIARY_OFF, pre: false, on: true, pan: null, rear: 0 })), dbfs: [], fader_open: true, on_air: false, tone: false, tone_from: '',
});

/** The reply as a TAP gives it: one from before the SOLO mode, the PFL point, "on air" (XTM #401) or the tone look (XTM #403) has none of them. */
type Reply = Omit<Faders, 'solo_in_place' | 'pfl_point' | 'listen_clear' | 'listen' | 'replay' | 'on_air' | 'tone'> & Partial<Pick<Faders, 'solo_in_place' | 'pfl_point' | 'listen_clear' | 'listen' | 'replay' | 'on_air' | 'tone'>>;

/** The state of the console, its poll and its changes. Why: one client for all the racks of the console. */
class FadersClient {
  s: Reply = { channels: [], groups: [], aux_masters: [], gcas: [], buses: { master: freshBus(OWN[0]), sub: freshBus(OWN[1]), aux: freshBus(OWN[2]) }, outs: [], error: '', tracks: [], track_feeds: [] };
  /** True when the last poll got an answer from the TAP. */
  online = false;
  /** Goes up by 1 at each new state. Why: the views paint only after a change. */
  stamp = 0;
  private listeners = new Set<() => void>();
  private shape = '';
  private timer = new ShownTimer(250, () => void this.poll());
  private busy = false;
  /** The INSERT returns as the ROUTER has them (GET /api/router, once a second while the faders show). */
  ret: Record<InsertKind, InsertReturn[]> = { ch: [], sg: [], pre_eq: [], post: [] };
  private polls = 0;

  /** Calls `cb` when the shape of the console changes. Why: the views draw their racks again. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Calls each listener. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }
  /** Polls only while `el` shows. Why: a hidden view must not load the TAP ("lazy off screen"). */
  watch(element: Element): void { this.timer.watch(element); }

  /** Tells if solo in place is on. A TAP from before the SOLO mode has no other SOLO than in place. */
  soloInPlace(): boolean {
    return this.online && (this.s.solo_in_place ?? true);
  }

  /** Gives the channels whose SOLO, PFL or AFL key is lit. Why: each clear key lights from it and names it. */
  listenKeysLit(): ListenKeysLit {
    return this.online ? listenKeysLit(this.s) : { any: false, solo: [], beforeFader: [], afterFader: [] };
  }

  /** Gives the words for what is lit (`PFL 3, 7; SOLO 12`), or '' for nothing. Why: the M460 in the console shows them. */
  listenWords(): string {
    return listenWords(this.listenKeysLit(), this.soloInPlace());
  }

  /** Gives the name of clear key `keyName` with what is lit: `SOLO CLEAR: PFL 3, 7; SOLO 12`. */
  clearKeyName(keyName: string): string {
    return clearKeyName(keyName, this.listenKeysLit(), this.soloInPlace());
  }

  /**
   * SOLO CLEAR: puts every SOLO, PFL and AFL key out, then reads the Tap again. Gives false when the Tap did not take
   * it. Why: S/OFF of the M524A, the M460 in the console and each monitor module press the same action (XTM issue 404).
   */
  async clearListenKeys(): Promise<boolean> {
    if (!this.online) return false;
    const done = await clearListenKeys(`${DAEMON}/api/faders`, this.listenKeysLit(), (address, request) => fetch(address, request));
    await this.poll();
    return done;
  }

  /** Gives channel `n`, or its defaults before the first poll. */
  ch(channelNumber: number): FaderCh {
    return this.s.channels.find((channel) => channel.ch === channelNumber) ?? freshChannel(channelNumber);
  }

  /**
   * Gets GET /api/faders (and each 4th time the INSERT returns) and tells the listeners when the shape changes.
   *
   * Why: the meters change each poll, but the modules are drawn again only on a change of shape.
   */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const reply: Partial<Faders> = await (await fetch(`${DAEMON}/api/faders`, { cache: 'no-store' })).json();
      this.s = { solo_in_place: reply.solo_in_place, pfl_point: reply.pfl_point, listen_clear: reply.listen_clear, listen: reply.listen, channels: reply.channels ?? [], groups: reply.groups ?? [], aux_masters: reply.aux_masters ?? [], gcas: reply.gcas ?? [], buses: reply.buses ?? this.s.buses, outs: reply.outs ?? [], error: reply.error ?? '', tracks: reply.tracks ?? [], track_feeds: reply.track_feeds ?? [], replay: reply.replay, on_air: reply.on_air, tone: reply.tone };
      this.online = true;
      this.stamp++;
    } catch {
      if (this.online) { this.online = false; this.stamp++; this.shape = ''; this.emit(); }
      else if (!this.shape) { this.shape = 'off'; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    if (this.polls++ % 4 === 0) await this.pollReturns();
    // Draw again only when a value other than the meters (and the fader in the hand) changed.
    const shape = JSON.stringify([Object.values(this.ret).map((returns) => returns.map((insertReturn) => [insertReturn.inputs, insertReturn.channels > 0])),this.s.channels.map((channel) => [channel.flow, channel.label, channel.on, channel.solo, channel.solo_safe, channel.pfl, channel.afl, channel.filt, channel.comp, channel.ins, channel.ins_label, channel.ins_pre_eq, channel.ins_pre_eq_label, channel.ins_post, channel.ins_post_label, channel.m1, channel.m2, channel.subs, channel.gca, channel.fader_open, channel.input, channel.input_in_use, channel.second?.flow, channel.second?.label, channel.trims_linked, channel.fall_back, channel.replay, channel.replay_flow, channel.aux.map((send) => [send.pre, send.on])]),
      this.s.groups.map((group) => [group.flow, group.label, group.channels, group.ins, group.ins_label, group.on, group.m1, group.m2, group.fader_open, group.aux.map((send) => [send.pre, send.on])]), this.s.aux_masters.map((master) => [master.on, master.pre_rule]), this.s.error, this.s.solo_in_place, !!this.s.buses.pfl, !!this.s.buses.afl,
      // the GCA masters (XTM #440): ON, shut or open, and the sign of each strip on one, with its sum while it carries a sign
      this.s.gcas.map((amplifier) => [amplifier.on, groupIsShut(amplifier)]), this.s.channels.filter((channel) => channel.gca).map((channel) => this.groupShape(channel))]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** Gets the INSERT returns of the ROUTER (an older TAP has none). Why: the INSERT RETURN screws show them. */
  private async pollReturns(): Promise<void> {
    try {
      const reply = await (await fetch(`${DAEMON}/api/router`, { cache: 'no-store' })).json();
      const outputs: any[] = Array.isArray(reply?.outputs) ? reply.outputs : [];
      const of = (kind: string) => outputs.filter((output) => output?.kind === kind).sort((first, second) => first.n - second.n)
        .map((output) => ({ flow: String(output.flow ?? ''), label: String(output.label ?? ''), inputs: Array.isArray(output.inputs) ? output.inputs.map(String) : [], channels: +output.channels || 0 }));
      this.ret = { ch: of('ins_ch'), sg: of('ins_sg'), pre_eq: of('ins_pre_eq'), post: of('ins_post') };
    } catch { /* The router answers with the rest. */ }
  }

  /** Gives INSERT return n of kind `kind`, if the router of the TAP has it (an older TAP has no `pre_eq` and `post`). */
  insReturn(kind: InsertKind, returnNumber: number): InsertReturn | undefined {
    return this.ret[kind][returnNumber - 1];
  }

  /**
   * Patches `flow` ('' for none) into INSERT return n: the ROUTER destination. What is routed there comes back in.
   *
   * Why: the INSERT RETURN screw of a module patches its return.
   */
  setReturn(kind: InsertKind, returnNumber: number, flow: string): void {
    const insertReturn = this.insReturn(kind, returnNumber);
    if (!this.online || !insertReturn) return;
    insertReturn.inputs = flow ? [flow] : [];
    this.stamp++;
    this.emit();
    void fetch(`${DAEMON}/api/router`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ [`ins_${kind}`]: returnNumber, inputs: insertReturn.inputs }) })
      .then(() => this.pollReturns()).catch(() => {});
  }

  /** Gives GCA (Group Control Amplifier) master `n` (M470G), or its defaults (0 decibels, ON, no strips) before the first poll or on an older TAP. */
  gca(amplifierNumber: number): Gca {
    return this.s.gcas.find((amplifier) => amplifier.gca === amplifierNumber) ?? { gca: amplifierNumber, level_db: 0, on: true, strips: [] };
  }

  /** Gives the GCA master of a strip, or null when the strip is on none. Why: the hold and the signs ask it (group-state.ts). */
  masterOf(channel: Pick<FaderCh, 'gca'>): Gca | null {
    return channel.gca ? this.gca(channel.gca) : null;
  }

  /** Says whether a strip is held: it is on a GCA that is shut (XTM #440). On an older TAP without the masters: never. */
  held(channel: Pick<FaderCh, 'gca'>): boolean {
    const master = this.masterOf(channel);
    return !!master && groupIsShut(master);
  }

  /** Gives what the redraw test keeps of a strip on a GCA: its sign, and its sum while it carries one (the title names it). */
  private groupShape(channel: FaderCh): [string, number] {
    const master = this.masterOf(channel), mark = groupMark(channel, master);
    return [mark, master && (mark === 'above' || mark === 'below') ? groupSum(channel, master) : 0];
  }

  /** Gives sub-group `n`, or its defaults before the first poll. */
  group(groupNumber: number): Group {
    return this.s.groups.find((group) => group.group === groupNumber) ?? freshGroup(groupNumber);
  }

  /** The request of the last `set` that sent one. */
  private lastRequest: Promise<unknown> = Promise.resolve();

  /**
   * Sets a listen key (SOLO, PFL or AFL) of a channel, and gives its request: done when the TAP answered, or could not.
   * Why: a held key sends on, then off; the off must wait for the on (src/core/tap-or-hold.ts). The request is sent
   * with `keepalive`, so that the off of a held key still goes when the page closes.
   */
  setListenKey(channelNumber: number, keyName: ListenKeyName, on: boolean): Promise<unknown> {
    this.lastRequest = Promise.resolve();
    this.set({ ch: channelNumber, [keyName]: on } as FadersPost);
    return this.lastRequest;
  }

  /** Sends a change (`{ch, …}`, `{ch, aux, …}`, `{group, …}`, `{group, aux, …}` or `{aux_master, …}`) and shows it at once.
   *  Why: the face must not wait for the next poll. The body's type (FadersPost) comes from the Rust POST body (#22). */
  set(body: FadersPost): void {
    if (!this.online) return;
    const post = () => { this.lastRequest = fetch(`${DAEMON}/api/faders`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), keepalive: isListenKey(body) }).catch(() => {}); };
    // The settings of the console as a whole (the SOLO mode, the PFL point): the next poll shows them.
    if ('solo_in_place' in body || 'pfl_point' in body || 'listen_clear' in body || 'tone_off' in body) return post();
    if ('gca' in body && !('ch' in body)) {
      // a GCA master (M470G): {gca, level_db?, on?}
      const amplifier = this.s.gcas.find((amplifier) => amplifier.gca === body.gca);
      if (!amplifier) return; // A TAP without the GCA masters.
      { const { gca: _omittedAmplifier, ...rest } = body; Object.assign(amplifier, rest); }
      this.stamp++;
      post();
      return;
    }
    if ('track' in body) {
      // the output of a track: {track, level_db?, on?}
      const track = this.s.tracks.find((candidate) => candidate.track === body.track);
      if (!track) return; // A TAP without the track busses.
      { const { track: _omittedTrack, ...rest } = body; Object.assign(track, rest); }
      this.stamp++;
      post();
      return;
    }
    if ('feed' in body) return; // The M460 rack sends its own (m460-circuit.ts).
    if ('aux_master' in body) {
      const master = this.s.aux_masters[body.aux_master - 1];
      if (!master) return; // A TAP without the M479 masters.
      { const { aux_master: _omittedMaster, ...rest } = body; Object.assign(master, rest); }
      this.stamp++;
      post();
      return;
    }
    const owner: { aux: Aux[] } | undefined = 'group' in body ? this.s.groups.find((group) => group.group === body.group) : 'ch' in body ? this.s.channels.find((channel) => channel.ch === body.ch) : undefined;
    // Send only what this TAP has. An older TAP (12 channels, no sub-groups) answers 500 to the rest, and a drag sends one each frame.
    if (!owner) return;
    if ('aux' in body) {
      const { aux: auxiliary, ...rest } = body;
      const { ch: _omittedChannel, group: _omittedGroup, ...keys } = rest as typeof rest & { ch?: number; group?: number };
      Object.assign(owner.aux[auxiliary - 1], keys);
      // FOLLOW: the send's own PAN goes, as the TAP does it
      if ((keys as { follow?: boolean }).follow) owner.aux[auxiliary - 1].pan = null;
    } else {
      // the assigns come as {n: true or false}: the rack keeps lists
      const { tracks, subs, second, ...keys } = body as typeof body & { tracks?: Record<string, boolean>; subs?: boolean[] | Record<string, boolean>; second?: Partial<FaderCh['second']>; input?: number };
      Object.assign(owner, keys);
      // The second input (second-input.ts): its keys go into `second`, and a pick is heard at once. A TAP from before it has none.
      const channel = owner as Partial<FaderCh>;
      if (second && channel.second) Object.assign(channel.second, second);
      if (keys.input && channel.second) channel.input_in_use = keys.input;
      applyAssigns(owner as FaderCh, tracks, subs);
    }
    this.stamp++;
    post();
  }
}

/** The listen keys of a channel: on only while somebody listens, and never saved. */
export type ListenKeyName = 'solo' | 'pfl' | 'afl';
/** Tells if the body sets a listen key of a channel. */
const isListenKey = (body: FadersPost): boolean => 'ch' in body && ('solo' in body || 'pfl' in body || 'afl' in body);

/** The one client of the console. */
export const faders = new FadersClient();
