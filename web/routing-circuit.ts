/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The routing of a console channel on its circuit board (hold the model number of the M470F, or of its route face).
 *
 * Why: the user asked for the routing of a channel in circuit mode (user, 2026-12-31): the assignment, the pan, main,
 * auxiliary, group and track (multitrack out) routing, with their state from the TAP.
 *
 * Why a separate file: M470F.ts draws the face and is large. The layout is shared with the M460
 * (src/modules/routing-board.ts); this file gives it the state of one channel of the rack and sends its changes.
 *
 * Used by: index.ts.
 */
import { boardChanged, type Extra } from '../../src/modules/board-parts';
import { routingHtml, tracksHtml, wireRouting, type Routing, type RoutingKey, type KeyDrawer, type Tracks } from '../../src/modules/routing-board';
import { faders, AUXILIARY_OFF, FADER_OFF, SUBS, type FaderCh } from './faders';
import { winkKey } from './strip-keys';

/** The wink key of the M470F: amber for every key. */
const drawKey: KeyDrawer = (attributes, key) => {
  const html = winkKey(attributes, key.lit, 'amber', key.text, key.title);
  return key.disabled && faders.online ? html.replace('<button ', '<button disabled ') : html;
};

/** Gives the constant-power share of one side for a PAN (the pan law of the TAP), in decibels. */
const panDecibels = (pan: number, right: boolean): number => {
  const angle = ((pan + 1) * Math.PI) / 4;
  return 20 * Math.log10(Math.max(1e-9, right ? Math.sin(angle) : Math.cos(angle)));
};
/** Gives a level as words. */
const levelText = (decibels: number): string => (decibels <= -90 ? 'OFF' : `${decibels > 0 ? '+' : ''}${decibels.toFixed(1)} dB`);

/** Gives what each bus takes from the channel, after its fader, CHANNEL ON and GCA (Group Control Amplifier). */
function contributionRows(channel: FaderCh): [string, string][] {
  const amplifier = channel.gca ? faders.gca(channel.gca) : null;
  const silent = !channel.on || channel.level_db <= FADER_OFF || (amplifier !== null && (!amplifier.on || amplifier.level_db <= FADER_OFF));
  const post = silent ? -Infinity : channel.level_db + (amplifier?.level_db ?? 0);
  const soloed = faders.s.channels.some((other) => other.solo) && !channel.solo;
  const side = (right: boolean): string => (soloed ? 'muted by SOLO' : levelText(post + panDecibels(channel.pan, right)));
  const rows: [string, string][] = [];
  if (channel.m1) rows.push(['MAIN 1 left', side(false)]);
  if (channel.m2) rows.push(['MAIN 1 right', side(true)]);
  channel.subs.forEach((on, index) => { if (on) rows.push([`GROUP ${index + 1}`, side(index % 2 === 1)]); });
  channel.aux.forEach((send, index) => {
    if (!send.on || send.level_db <= AUXILIARY_OFF) return;
    const before = send.pre ? (channel.on ? send.level_db : -Infinity) : send.level_db + post;
    rows.push([`AUX ${index + 1} ${send.pre ? 'PRE' : 'POST'}`, levelText(before)]);
  });
  for (const track of channel.tracks ?? []) rows.push([`TRACK ${track}`, levelText(post + (channel.track_pan ? panDecibels(channel.pan, track % 2 === 0) : 0))]);
  return rows;
}

/** Gives the routing of channel `channel` as the board shows it. */
function routingOf(channel: FaderCh, hasTracks: boolean, contributionOpen: boolean): Routing {
  const offline = !faders.online;
  const assign = (action: string, text: string, lit: boolean, title: string): RoutingKey => ({ action, text, lit, title });
  const name = `${channel.stereo ? 'ST' : 'CH'} ${channel.ch}`;
  return {
    key: drawKey,
    fader: name,
    width: channel.stereo ? 'STEREO' : 'MONO',
    source: channel.label || channel.flow || 'NO SOURCE',
    presets: [{ action: 'snapshots', text: 'SNAPSHOTS', lit: false, title: 'The snapshots of the console: store and recall' }],
    contribution: { open: contributionOpen, rows: contributionRows(channel) },
    trackPan: hasTracks ? assign('trackpan', 'PAN', channel.track_pan, 'PAN TO TRACK: the channel PAN shares the signal between the odd and even tracks') : 'this Audio Tap has no track busses',
    mainPan: { position: channel.pan, disabled: offline },
    main: [assign('main:m1', '1 L', channel.m1, 'MAIN 1 left (MASTER 1)'), assign('main:m2', '1 R', channel.m2, 'MAIN 1 right (MASTER 2)')],
    auxiliary: channel.aux.map((send, index) => ({ ...assign(`aux:${index + 1}`, String(index + 1), send.on && send.level_db > AUXILIARY_OFF, `AUX ${index + 1}: ${send.pre ? 'PRE' : 'POST'} fader, ${levelText(send.level_db <= AUXILIARY_OFF ? -Infinity : send.level_db)}`), send: true })),
    group: Array.from({ length: SUBS }, (_, index) => assign(`group:${index + 1}`, String(index + 1), !!channel.subs[index], `GROUP ${index + 1} (SUB ${index + 1}, to the M473)`)),
    note: offline ? 'NO TAP: nothing here changes a sound' : '',
  };
}

/** Gives the track busses as the board shows them for channel `channel`. */
function tracksOf(channel: FaderCh): Tracks {
  const all = faders.s.tracks ?? [];
  return {
    key: drawKey,
    missing: !faders.online ? 'no Audio Tap' : all.length ? '' : 'this Audio Tap has no track busses: update it',
    assigned: channel.tracks ?? [],
    others: new Map(all.map((track) => [track.track, track.channels.filter((other) => other !== channel.ch).map((other) => `CH ${other}`).join(', ')] as [number, string]).filter(([, names]) => names)),
    outputs: all.map((track) => ({ track: track.track, level: track.level_db, on: track.on })),
  };
}

/** Sends the change of one key of the routing of channel `channelNumber`. */
function press(channelNumber: number, action: string): void {
  const channel = faders.ch(channelNumber), [kind, value] = action.split(':'), number = Number(value);
  if (kind === 'main') faders.set(value === 'm1' ? { ch: channelNumber, m1: !channel.m1 } : { ch: channelNumber, m2: !channel.m2 });
  else if (kind === 'group') faders.set({ ch: channelNumber, subs: { [value!]: !channel.subs[number - 1] } });
  else if (kind === 'aux') {
    const send = channel.aux[number - 1]!, live = send.on && send.level_db > AUXILIARY_OFF;
    // a send that was never turned up comes in at 0 decibels
    faders.set({ ch: channelNumber, aux: number, on: !live, ...(!live && send.level_db <= AUXILIARY_OFF ? { level_db: 0 } : {}) });
  } else if (kind === 'track') faders.set({ ch: channelNumber, tracks: { [value!]: !(channel.tracks ?? []).includes(number) } });
  else if (kind === 'trackpan') faders.set({ ch: channelNumber, track_pan: !channel.track_pan });
  else if (kind === 'snapshots') location.hash = '#snapshots';
}

/** Gives what a strip adds to its circuit board: its routing on CIRCUIT and its tracks on SETTINGS. */
export function routingExtra(channelNumber: number): Extra {
  let contributionOpen = false, seen = -1;
  return {
    params: true,
    parts() {
      const channel = faders.ch(channelNumber);
      return { circuit: routingHtml(routingOf(channel, !!faders.s.tracks?.length, contributionOpen)), settings: tracksHtml(tracksOf(channel)) };
    },
    wire: (root) => wireRouting(root, {
      press: (action) => {
        if (action === 'contribution') contributionOpen = !contributionOpen;
        else press(channelNumber, action);
        boardChanged();
      },
      pan: (position) => { faders.set({ ch: channelNumber, pan: position }); boardChanged(); },
      output: (track, change) => { faders.set({ track, ...change }); boardChanged(); },
      redraw: boardChanged,
      isOn: (track) => faders.s.tracks?.find((candidate) => candidate.track === track)?.on ?? true,
    }),
    // the state of the TAP came in since the last frame
    paint: () => { if (faders.stamp !== seen) { seen = faders.stamp; boardChanged(); } },
  };
}

/**
 * Gives the board of a route face, which has a microphone too: the routing, or the microphone when TRANSDUCER opened it.
 * The MICROPHONE and ROUTING key at the foot of the part turns it. `asked`: TRANSDUCER was pushed; `taken` forgets that.
 */
export function withMicrophone(routing: Extra, microphone: Extra, asked: () => boolean, taken: () => void): Extra {
  let shown = asked();
  taken();
  const turn = (text: string): string => `<button type="button" class="wbs-key rb-turn" data-rb-turn>${text}</button>`;
  return {
    params: true,
    parts() {
      if (!shown) { const parts = routing.parts(); return { ...parts, circuit: `${parts.circuit}${turn('MICROPHONE')}` }; }
      const parts = microphone.parts();
      return { ...parts, circuit: `${parts.circuit}${turn('ROUTING')}` };
    },
    wire(root) {
      routing.wire?.(root);
      microphone.wire?.(root);
      root.addEventListener('click', (clickEvent) => { if ((clickEvent.target as HTMLElement).closest('[data-rb-turn]')) { shown = !shown; boardChanged(); } });
    },
    drawn: (root) => { if (shown) microphone.drawn?.(root); },
    paint: (root) => routing.paint?.(root),
  };
}
