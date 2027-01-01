/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M470F fader module and its ROUTE page, the M470R.
 *
 * Why: the user asked for it (user, 2026-12-06: "a rack of faders from the AMS81 … those should be called M470F for
 * fader", "each should have two pages", "input routing this should be the auxes from the M470A and the sub masters of
 * the M470C and the stereo faders"). The M470 input modules of 1977|10 had no fader: the P&G fader was in the fader
 * panel of the console. Here each channel has one module with two pages:
 *
 * - FADER: the red input selector (the source, any MXL (Media eXchange Layer) flow), channel ON and SOLO, PAN · PUSH · PICK, and the P&G fader of
 *   the AMS-81 with the meter of the channel beside it.
 * - ROUTE: the assigns of the M470C, MASTER 1 · 2 and SUB 1 … 8 (PAN between the pairs); SENS, the three INSERT keys and TRANSDUCER;
 *   and the four auxiliary sends of the M470A, each with ON, PRE / PST and its level.
 *
 * The key at the foot turns the page. This file draws the module. Other files:
 * - strip-keys.ts: the keys and the text helpers.
 * - placed.ts: the values that a placed channel takes from the placement.
 * - insert-return.ts: the INSERT keys and the INSERT RETURN screw.
 * - tape-stack.ts: the name tapes and their stack.
 * - lost-source.ts: the name of a source that is gone.
 *
 * This file re-exports their public items, so that the callers (index.ts, summing.ts, console-inserts.ts, the XTM (Ward-Beck XTM console))
 * import from one place. Used by: index.ts, summing.ts, console-inserts.ts, src/modules/venue/set.ts,
 * PLACE.STAGE.WBSps.ca.
 */

import { stripBars, stripVu } from './strip-meter';
import { ELMA_GAIN, PAN_LAW, PUSH_LAW, PICK_LAW, pushRot } from '../../src/modules/elma-knob';
import { PG_CAP, pgCapAttribute } from '../../src/modules/pg-fader';
import { flowOptions } from '../../src/modules/flow-options';
import { faders, CHANNELS, FADER_OFF, FADER_MAXIMUM, faderPosition, faderMark, AUXILIARY_OFF, AUXILIARY_MAXIMUM, type FaderCh, type AuxMaster, SUBS, SENSITIVITY_MINIMUM, SENSITIVITY_MAXIMUM } from './faders';
import { decibelsText, key, winkKey, wink, winkRow } from './strip-keys';
import { levelOf, panOf, pullOf, pushOf, channelName } from './placed';
import { automationKeys, channelIdentifier } from './automation-keys';
import { channelInsertKeys, channelInsertReturns } from './insert-return';
import { lostSource, sourceGone } from './lost-source';
import { inputKey, onPlayback, shownFlow, shownInput, shownLabel, shownSensitivity } from './second-input';
import { names, stackedTapes } from './tape-stack';
import { escapeMarkup } from '../../src/core/escape-markup';
import { gcaSpoken } from './group-names';
import { groupMark, groupMarkWords } from './group-state';
import { nameChannelControls } from './parameter-names';

export { decibelsText as dB, key, winkKey, wink, winkRow } from './strip-keys';
export { placedLive, placed, levelOf, panOf, pullOf, pushOf, depthOf, followTap, movingAtTap, positionOf, channelName as chName } from './placed';
export { insertKey as insKey, insertReturnSelect as insRx } from './insert-return';
export { names, tapeStack, setTapeStack, stackSource, STACK_MAXIMUM as STACK_MAX, type StackedTape } from './tape-stack';

/** Gives an Elma knob with its range input and its label. Why: PAN, PUSH and PICK use the same knob. */
const knob = (channel: FaderCh, key: string, value: number, minimum: number, maximum: number, rot: number, label: string, title: string) =>
  `<div class="mf-pan-col"><div class="wr-pan mf-pan" style="--rot:${rot}deg">${key === 'pan' ? PAN_LAW : key === 'push' ? PUSH_LAW : key === 'pull' ? PICK_LAW : ''}${ELMA_GAIN}
      <input type="range" class="wr-mix-pan" data-mf="${key}"${key === 'pan' ? ' data-detents="0"' : ''} min="${minimum}" max="${maximum}" step="0.05" value="${escapeMarkup(value)}" aria-label="${escapeMarkup(`${channel.ch} ${label}`)}" title="${escapeMarkup(title)}"${faders.online ? '' : ' disabled'}></div>
    <span class="mf-lbl">${label}</span></div>`;

/** Gives the position of the cap for a level (faders.ts faderPos). */
export const faderCapPosition = faderPosition;
/**
 * The silk round an auxiliary level knob (user, 2026-12-17: "this needs the lines and the halo"): the halo, an arc from the
 * bottom stop to the top one, eleven lines out from it (longer at the ends and the middle). `down`: a line from the
 * foot of the knob down to its ON key ("and a vertical line towards the on switch"). Drawn in a 100-unit box about the
 * knob (web-router.css .wr-panlaw), stroked (faders.css .mf-silk).
 */
export const auxiliarySilk = (down = false) => `<svg class="wr-panlaw mf-silk" viewBox="-50 -50 100 100" aria-hidden="true"><path class="mf-silk-halo" d="M-23.3 23.3A33 33 0 1 1 23.3 23.3"/><path d="M-24.7 24.7L-30.4 30.4M-34.7 11.3L-39.0 12.7M-36.1 -5.7L-40.5 -6.4M-29.5 -21.5L-33.2 -24.1M-16.6 -32.5L-18.6 -36.5M0.0 -35.0L0.0 -43.0M16.6 -32.5L18.6 -36.5M29.5 -21.5L33.2 -24.1M36.1 -5.7L40.5 -6.4M34.7 11.3L39.0 12.7M24.7 24.7L30.4 30.4"/>${down ? '<path class="mf-silk-down" d="M0 44V74"/>' : ''}</svg>`;
/** The auxiliary page the M470R strips show: 0 (A1-A4) or 1 (A5-A8), kept. */
export let auxiliaryPage = (() => { try { return +(localStorage.getItem('xtm.faders.auxpage') ?? 0) === 1 ? 1 : 0; } catch { return 0; } })();
/** Shows auxiliary page `page` on every strip. */
export function setAuxiliaryPage(page: number): void { auxiliaryPage = page === 1 ? 1 : 0; try { localStorage.setItem('xtm.faders.auxpage', String(auxiliaryPage)); } catch { /* none */ } }
/** The turns of the SENS pot, end to end (user, 2026-12-17: "this should be a 5 turn pot"). */
export const SENSITIVITY_TURNS = 5;
/** Gives the knob angle of a SENS in decibels: five whole turns from the bottom stop, its pointer at the top at both ends. */
export const sensitivityRotation = (decibels: number) => ((Math.max(SENSITIVITY_MINIMUM, Math.min(SENSITIVITY_MAXIMUM, decibels)) - SENSITIVITY_MINIMUM) / (SENSITIVITY_MAXIMUM - SENSITIVITY_MINIMUM)) * 360 * SENSITIVITY_TURNS;
/** Gives the knob angle of an auxiliary level in decibels, −135° … +135°. */
export const auxiliaryRotation = (decibels: number) => ((Math.max(AUXILIARY_OFF, Math.min(AUXILIARY_MAXIMUM, decibels)) - AUXILIARY_OFF) / (AUXILIARY_MAXIMUM - AUXILIARY_OFF)) * 270 - 135;
/**
 * One knob for an auxiliary send, in place of the PRE / PST key, the level knob and the ON key (user, 2026-12-23): its
 * place is −1 … +1. OFF at 6 o'clock (a detent), left of it PRE fader, right of it POST fader, more level the farther
 * round. The push switch in the middle switches the send off and on again with its tap and level kept. A double-click
 * flips PRE and POST at the same level; Control + click sets 0 decibels.
 */
/** One auxiliary send of a channel or a sub group, as the console holds it. */
type Send = FaderCh['aux'][number];
/** The half width of the OFF detent, as a place of the knob. */
const SEND_DETENT = 0.05;
/** Gives the place −1 … +1 of a send's knob. */
export const sendPosition = (send: Pick<Send, 'level_db' | 'pre'>): number =>
  (send.level_db <= AUXILIARY_OFF ? 0 : (send.pre ? -1 : 1) * Math.max(SEND_DETENT, Math.min(1, (send.level_db - AUXILIARY_OFF) / (AUXILIARY_MAXIMUM - AUXILIARY_OFF))));
/** Gives what a place of the knob writes. In the detent the tap is left as it was, so that OFF never flips it. */
export function sendOfPosition(position: number): Pick<Send, 'level_db'> & Partial<Pick<Send, 'pre'>> {
  if (Math.abs(position) < SEND_DETENT) return { level_db: AUXILIARY_OFF };
  const level = AUXILIARY_OFF + Math.min(1, Math.abs(position)) * (AUXILIARY_MAXIMUM - AUXILIARY_OFF);
  return { level_db: Math.round(level * 2) / 2, pre: position < 0 };
}
/** Gives the tap a place of the knob shows. */
export const sendTap = (position: number): 'off' | 'pre' | 'post' => (Math.abs(position) < SEND_DETENT ? 'off' : position < 0 ? 'pre' : 'post');
/** Gives the PRE rule that cuts send `sendIndex` of `owner` now, or undefined. Why: the M470R and the M473 mark such a knob. */
export const cutRule = (send: Send, owner: { on: boolean; fader_open?: boolean }, sendIndex: number): AuxMaster['pre_rule'] | undefined => {
  const master = faders.s.aux_masters[sendIndex];
  return sendIsCut(send, owner, master) ? master?.pre_rule : undefined;
};
/** Gives the knob angle: 6 o'clock at OFF, the pointer to the left for PRE and to the right for POST. */
export const sendRotation = (position: number): number => 180 - (Math.abs(position) < SEND_DETENT ? 0 : position) * 150;
/** The scale round the knob: the PRE arc on the left, the POST arc on the right, the OFF mark at the bottom. */
const SEND_SCALE = '<svg class="mf-send-scale" viewBox="-50 -50 100 100" aria-hidden="true"><path class="mf-send-pre" d="M-16 41.1A44 44 0 0 1 -29.4 -32.7"/><path class="mf-send-post" d="M16 41.1A44 44 0 0 0 29.4 -32.7"/><path class="mf-send-zero" d="M0 40V49"/></svg>';
/** Where a send's drag stops: OFF, and unity (0 decibels) on the PRE side and the POST side. */
const AUXILIARY_DETENTS = [-sendPosition({ level_db: 0, pre: false }), 0, sendPosition({ level_db: 0, pre: false })].map((position) => position.toFixed(3)).join(' ');
/** The words of each PRE rule of an auxiliary master (M479): on its window, and in full for the tooltip and the spoken name. */
export const BEFORE_FADER_RULES: Record<AuxMaster['pre_rule'], { window: string; says: string }> = {
  channel_on: { window: 'CH ONLY', says: 'cut by CH ON only' },
  cut_when_closed: { window: 'CUT DOWN', says: 'cut when the fader is closed' },
  cut_when_open: { window: 'CUT UP', says: 'cut when the fader is open' },
};
/**
 * Tells if the PRE rule of the auxiliary master cuts PRE-FADER send `send` of `owner` (a channel or a sub-group) now
 * (XTM #433). It is the rule of the TAP (rust/src/before_fader_rule.rs), from the `fader_open` that the TAP gives. An older
 * TAP gives no rule and no `fader_open`: then nothing is cut.
 */
export function sendIsCut(send: Pick<Send, 'pre' | 'on' | 'level_db'>, owner: { on: boolean; fader_open?: boolean }, master: Partial<Pick<AuxMaster, 'pre_rule'>> | undefined): boolean {
  if (!send.pre || send.on === false || send.level_db <= AUXILIARY_OFF || !owner.on || owner.fader_open === undefined) return false;
  return master?.pre_rule === 'cut_when_closed' ? !owner.fader_open : master?.pre_rule === 'cut_when_open' ? owner.fader_open : false;
}
/** Gives the knob of one auxiliary send with its push switch. `cutBy`: the PRE rule that cuts the send now (`sendIsCut`). */
export function sendKnob(send: Send, sendIndex: number, online: boolean, cutBy?: AuxMaster['pre_rule']): string {
  const number = sendIndex + 1, position = sendPosition(send), tap = sendTap(position), on = send.on !== false;
  const kept = `${send.pre ? 'PRE' : 'POST'} ${decibelsText(send.level_db, AUXILIARY_OFF)}`;
  const says = !on ? `off (kept: ${kept})` : tap === 'off' ? 'OFF' : cutBy ? `${kept}, cut now: the M479 of AUX ${number} has its PRE sends ${BEFORE_FADER_RULES[cutBy].says}` : kept;
  return `<div class="mf-send" data-tap="${tap}" data-on="${on}"${cutBy ? ' data-cut="true"' : ''}>${SEND_SCALE}
        <div class="wr-pan mf-auxknob" style="--rot:${sendRotation(position)}deg">${ELMA_GAIN}
          <input type="range" class="wr-mix-pan" data-mf="aux${number}" data-detents="${AUXILIARY_DETENTS}" min="-1" max="1" step="0.005" value="${position.toFixed(3)}" aria-label="${escapeMarkup(`AUX ${number} send, PRE to the left, POST to the right`)}" title="${escapeMarkup(`AUX ${number} ${says}. Left PRE, right POST; double-click: the other tap at the same level; right click: PAN`)}"${online ? '' : ' disabled'}></div>
        <button type="button" class="mf-send-push" data-mf-key="aon${number}" aria-pressed="${on}" title="${escapeMarkup(`AUX ${number}: push to switch the send ${on ? 'off' : 'on'}`)}" aria-label="${escapeMarkup(`AUX ${number} ON`)}"></button></div>`;
}
/**
 * Draws a send knob at its slider's place while it turns (the rack is built again when the hand lets go), and gives that
 * place. A wheel notch or an arrow key is narrower than the OFF detent: from OFF, one step goes to the detent's edge.
 */
export function paintSendKnob(slider: HTMLInputElement, held: boolean): number {
  const send = slider.closest<HTMLElement>('.mf-send');
  let position = +slider.value;
  if (!send) return position;
  if (!held && position && sendTap(position) === 'off' && send.dataset.tap === 'off') {
    position = Math.sign(position) * SEND_DETENT;
    slider.value = String(position);
  }
  send.dataset.tap = sendTap(position);
  send.querySelector<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${sendRotation(position)}deg`);
  return position;
}

/**
 * The marks of the scale of the M470F fader, drawn again from the fader of the console (user, 2026-12-07: "the fader
 * needs to really be redone … the fader cap is wrong sized", with a photograph of the P&G fader and a drawing of it).
 *
 * The fader is a long black slot, the scale beside it, and the black cap. The cap has ribs across it, a bright edge at
 * each end where it rounds over, and a white line across the middle. The cap is 0.64 as wide as it is tall. Its line
 * sits on the mark: 0 at the top, −15 at unity, ∞ (off) at the bottom (faders.ts FADER_TAPER).
 */
const FADER_MARKS: [number, string][] = [0, -5, -10, -15, -20, -30, -40, -50, -60, -70].map((decibels) => [decibels + FADER_MAXIMUM, String(-decibels)] as [number, string]).concat([[FADER_OFF, '∞']]);
/** Gives the scale of the fader (its marks). Why: the M470F and the M473 show the same scale. */
export const FADER_SCALE = `<span class="pgf-scale" aria-hidden="true">${FADER_MARKS.map(([decibels, text]) => `<b style="--at:${faderCapPosition(decibels)}"${text === '∞' ? ' class="pgf-inf"' : ''}>${text}</b>`).join('')}</span>`;
/** Gives the red input selector, two lines of `cols` letters: any MXL flow, but not the outputs of the rack. */
/**
 * Gives the source window of a strip on playback (REPLAY, XTM #430): it says PLAYBACK, so that nobody takes the strip
 * for a live microphone. It is no selector: the inputs of the strip stay as they are, and come back with REPLAY off.
 * GONE on the second line: the recorder does not play (the strip is silent, and still on playback).
 */
function playbackWindow(channel: FaderCh, flow: string, columns: number): string {
  // Four letters wide (M470R): PLAY over BACK, and PBCK over GONE.
  const gone = sourceGone(flow), words = !gone ? 'PLAYBACK' : columns === 4 ? 'PBCKGONE' : 'PLAYBACK GONE';
  const title = `PLAYBACK: this strip plays the recording (${flow}), not its input. REPLAY off brings its input back`;
  return `<select class="ir-rx-pick mf-pick" data-flow-pick data-replay="true" data-mf-ch="${channel.ch}" data-dm-cols="${columns}" data-dm-rows="2"${columns === 4 ? ' data-dm-split="chars"' : ''} aria-label="${escapeMarkup(`Channel ${channel.ch} is on playback`)}" title="${escapeMarkup(title)}" disabled><option value="${escapeMarkup(flow)}" selected>${escapeMarkup(words)}</option></select>`;
}

function pick(channel: FaderCh, columns = 8): string {
  // Every flow, the console's own outputs too: the POOL MANAGER bars the ones this channel feeds (user, 2026-12-14:
  // "the console should be able to see any output - only condition no feedback possibilities").
  // The window shows the input that the key IN 1 / IN 2 names (second-input.ts): input 2 while it is heard.
  const flowShown = shownFlow(channel);
  if (onPlayback(channel)) return playbackWindow(channel, flowShown, columns);
  const { attribute: attribute, options: options } = flowOptions('faders-ch', () => false, flowShown, { title: (flow) => `${flow.domain} · ${flow.channels} ch · ${flow.id}` });
  const lost = lostSource(flowShown, shownLabel(channel), columns);
  const name = `${channel.stereo ? `ST ${channel.ch}` : channelName(channel.ch)}${shownInput(channel) === 2 ? ' input 2' : ''}`;
  const title = faders.online ? lost.title && ` title="${escapeMarkup(lost.title)}"` : ` disabled title="${NO_TAP_WHY}"`;
  return `<select class="ir-rx-pick mf-pick"${attribute} data-mf-ch="${channel.ch}" data-dm-cols="${columns}" data-dm-rows="2"${columns === 4 ? ' data-dm-split="chars"' : ''} aria-label="${escapeMarkup(`${name} source`)}"${title}><option value="">${faders.online ? `${escapeMarkup(name)} —` : 'no TAP'}</option>${lost.option}${options}</select>`;
}

/** Gives the meter of the channel (strip-meter.ts): the bars of the AMS-81, one bar for each channel (stereo: two), or
 *  the vertical VU (Volume Unit) in the .ca themes. The levels of the TAP move it (index.ts StripMeters). */
const meterOf = (channel: FaderCh, className: string) => stripBars(channel.stereo ? 2 : 1, className) + stripVu();

/** Why a mixing key does nothing without the TAP (its title, so its description; the source picker says the same). */
export const NO_TAP_WHY = 'Start the Ward-Beck Audio Tap: it does the mixing';

/**
 * Gives channel ON, beside the knob on the FADER page (the M470R has none). Named with its channel (XTM#174: 16 keys were
 * all `"CH ON"`); without the TAP it is aria-disabled, not disabled, so Tab still reaches it and its title says why
 * (index.ts ignores the press).
 */
const channelOn = (channel: FaderCh) => `<button type="button" class="wr-chon${channel.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${escapeMarkup(channel.on)}" aria-label="CH ON, channel ${channel.ch}" title="${faders.online ? `CH ON: channel ${channel.ch} on or off` : NO_TAP_WHY}"${faders.online ? '' : ' aria-disabled="true"'}><span>CH ON</span></button>`;

/** Why the PFL and AFL keys do nothing with an Audio Tap that has no listen busses. */
const NO_LISTEN_WHY = 'This Audio Tap has no PFL / AFL busses: update it';

/**
 * Gives the keys over the meter: SOLO, PFL (pre-fader listen), AFL (after-fader listen) and SOLO SAFE. A key is lit
 * only while the TAP has the bus or the mode that it names. SOLO is red and reads SIP while solo in place is on.
 */
function listenKeys(channel: FaderCh): string {
  const inPlace = faders.soloInPlace();
  const solo = key('data-mf-key="solo"', !!channel.solo, inPlace ? 'red' : 'amber', inPlace ? 'SIP' : 'SOLO', inPlace
    ? 'SOLO IN PLACE IS ON: while a channel is soloed, the masters and subs carry only the soloed and the SOLO SAFE channels'
    : 'SOLO: the monitor hears the channel after its fader (the AFL bus); the masters and subs do not change');
  const listen = (name: 'pfl' | 'afl', lit: boolean, colour: string, title: string) => {
    const bus = faders.online && !!faders.s.buses[name];
    const html = key(`data-mf-key="${name}"`, bus && lit, colour, name.toUpperCase(), bus || !faders.online ? title : NO_LISTEN_WHY);
    return bus ? html : html.replace('<button ', '<button disabled ');
  };
  const safe = faders.online && faders.s.solo_in_place !== undefined;
  const safeKey = key('data-mf-key="solo_safe"', safe && channel.solo_safe, 'green', 'S SAFE', safe || !faders.online ? 'SOLO SAFE: solo in place does not mute this channel' : 'This Audio Tap has no SOLO SAFE: update it');
  return `<div class="mf-solo${inPlace ? ' mf-solo-in-place' : ''}">${solo}${listen('pfl', channel.pfl, 'amber', 'PFL: the monitor hears the channel before its fader')}${listen('afl', channel.afl, 'green', 'AFL: the monitor hears the channel after its fader, PAN kept')}${safe ? safeKey : safeKey.replace('<button ', '<button disabled ')}</div>`;
}

/** Gives why the fader of a held strip does not move: "GCA (Group Control Amplifier) 1 GUESTS is off. This fader is held until the group opens". */
export const heldWords = (channel: FaderCh): string => groupMarkWords(channel, faders.masterOf(channel), gcaSpoken(channel.gca ?? 0));
/**
 * Gives the sign of a strip on its GCA key (XTM #440): the attribute that draws it in a corner (faders.css), and the
 * words with the numbers for the title. No sign: both empty.
 */
function groupSign(channel: FaderCh): { attribute: string; words: string } {
  const master = faders.masterOf(channel), mark = groupMark(channel, master);
  return mark === 'none' ? { attribute: '', words: '' } : { attribute: ` data-group-mark="${mark}"`, words: groupMarkWords(channel, master, gcaSpoken(channel.gca ?? 0)) };
}

/** Gives the FADER page: the input selector, channel ON, SOLO, PAN · PUSH · PICK, the fader and the meter. */
function faderPage(channel: FaderCh): string {
  // a strip on a shut GCA is held (XTM #440): the cap is dim and read only, not disabled, so the keyboard still reaches it and hears why
  const held = faders.held(channel);
  return `<div class="mf-page mf-fader-page">
    ${pick(channel)}
    <!-- CH ON to the left of the BAL / PAN knob, the knob still centred (user, 2026-12-08: "CH ON should be beside to
         the left of the BAL knob on the 470F") -->
    <div class="mf-pan-row mf-pan3">
    <!-- CH ON left of the three knobs, as big as it can be; the knobs on the right; SOLO above the VU (user, 2026-12-13:
         "the 3 knobs should be moved to the right. Then The channel on should be on the left of the 3 as big as
         possible. then the solo button boes above the VU meter") -->
    <div class="mf-on-solo">${channelOn(channel)}</div>
    <!-- three knobs (user, 2026-12-09: "pan is left to right.... we need push that is depth far and near then LIFT this
         is height of the sound", "3 knobs", "PAN PUSH and not lift PULL", "and pull up and pull down", "push away", "closer and
         away"): PAN and PUSH where the placement's position n stands, PICK its height (was PULL, 2026-12-10) -->
    <div class="mf-knobs3">
    ${knob(channel, 'pan', panOf(channel), -1, 1, panOf(channel) * 135, channel.stereo ? 'BAL' : 'PAN', 'PAN: left … right (double-click: centre)')}
    ${knob(channel, 'push', pushOf(channel), -1, 1, pushRot(pushOf(channel)), 'PUSH', 'PUSH: F front, closer … B back, away (double-click: centre)')}
    ${knob(channel, 'pull', pullOf(channel), -1, 1, pushRot(pullOf(channel)), 'PICK', 'PICK: the height of the sound, C ceiling … F floor (double-click: level)')}
    </div>
    </div>
    <div class="mf-fm" data-strip-meter="${channel.ch}">
      ${inputKey(channel)}
      ${listenKeys(channel)}
      ${automationKeys(channelIdentifier(channel.ch))}
      <div class="pgf mf-pg"${held ? ' data-group-held' : ''} style="--pos:${faderCapPosition(levelOf(channel))}">${FADER_SCALE}${FADER_SCALE.replace('class="pgf-scale"', 'class="pgf-scale pgf-scale-r"')}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
        <input type="range" class="pgf-range" data-mf="lvl" data-detents="${faderCapPosition(0).toFixed(3)}" min="0" max="1" step="0.001" value="${faderCapPosition(levelOf(channel)).toFixed(3)}" aria-label="${escapeMarkup(`${channel.ch} level`)}"${held ? ' aria-readonly="true"' : ''} title="${escapeMarkup(held ? `Level ${faderMark(levelOf(channel))}. ${heldWords(channel)}` : `Level ${faderMark(levelOf(channel))} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
      ${meterOf(channel, 'mf-bars')}
    </div>
  </div>`;
}

/** From this channel on, the ROUTE page has the assign keys of the M460 (user, 2026-12-23: channels 1-56 M470, 57-128 M460). */
export const M460_FIRST_CHANNEL = 57;
/** Says whether send `sendIndex` (0 … 7) is a foldback on this channel: on the M460 strips sends 5-8 are FOLD BACK 5-8. */
const foldBack = (channel: FaderCh, sendIndex: number) => channel.ch >= M460_FIRST_CHANNEL && sendIndex >= 4;
/**
 * Gives the M460 assign bank of a channel: rectangular white keys for the masters and the sub groups, amber keys for the
 * auxiliary sends, the same buses as the M470R's keys.
 */
function assignBank(channel: FaderCh): string {
  // Wink keys with their names on the lens (user, 2026-12-24: "these should be winks"): white for the buses, amber for the sends.
  const assignKey = (keyName: string, on: boolean, text: string, tone: 'white' | 'amber') =>
    winkKey(`data-mf-key="${keyName}"`, on, 'amber', text, `CH ${channel.ch}: ${text} assign`)
      .replace('mf-wink-amber', `mf-assign mf-wink-${tone}`);
  const buses = assignKey('m1', !!channel.m1, 'M1', 'white') + assignKey('m2', !!channel.m2, 'M2', 'white')
    + Array.from({ length: SUBS }, (_, subIndex) => assignKey(`sub${subIndex + 1}`, !!channel.subs[subIndex], `SUB ${subIndex + 1}`, 'white')).join('');
  const sends = channel.aux.map((send, sendIndex) => assignKey(`aon${sendIndex + 1}`, send.on !== false, `${foldBack(channel, sendIndex) ? 'FB' : 'A'}${sendIndex + 1}`, 'amber')).join('');
  return `<div class="mf-assign-bank"><div class="mf-assign-grid">${buses}</div><div class="mf-assign-grid mf-assign-sends">${sends}</div></div>`;
}

/**
 * Gives the ROUTE page, with the layout of the M520 (user, 2026-12-06: "look at the M470A", "the WINK buttons are
 * needed", `"for the pre and the On button look at the M520 how the aux is done"`, "master is M1 and M2", "make 8
 * subs"): M1 · M2 and SUB 1-8 as wink keys side by side, then auxiliary 1 … 4 from the top down. Each auxiliary is one
 * row: PRE / PST, its level knob, its name, ON (user, 2026-12-16: "the ON on the right of the text").
 */
function routePage(channel: FaderCh): string {
  const sub = Array.from({ length: SUBS }, (_, subIndex) => !!channel.subs[subIndex]);
  const sw = (subIndex: number) => wink(`data-mf-key="sub${subIndex + 1}"`, sub[subIndex], `SUB ${subIndex + 1}`);
  // The highest pair is at the top, as 3 · 4 above 1 · 2 on the M470A.
  const subs = Array.from({ length: SUBS / 2 }, (_, pair) => SUBS / 2 - 1 - pair).map((pairNumber) => winkRow(String(2 * pairNumber + 1), sw(2 * pairNumber), sw(2 * pairNumber + 1), String(2 * pairNumber + 2))).join('');
  // Eight auxiliary sends on two pages of four (user, 2026-12-17: "8 auxiliaries"; four rows are all the strip holds): 1-4 or 5-8.
  const firstSend = auxiliaryPage * 4;
  // One key for the two pages, named for the other one (user, 2026-12-25: "only have one button to toggle"). The knobs
  // stand two by two, 1 · 2 over 3 · 4 (5 · 6 over 7 · 8); the key stands between the columns.
  const otherPage = 1 - auxiliaryPage, otherName = `${foldBack(channel, otherPage * 4) ? 'FB' : 'A'}${otherPage * 4 + 1}-${otherPage * 4 + 4}`;
  const pageKey = channel.aux.length > 4 ? `<div class="mf-auxpage"><button type="button" class="wbs-key mf-auxpage-key" data-mf-auxpage="${otherPage}" title="${otherName} on the strips">${otherName}</button></div>` : '';
  const auxiliaryHtml = channel.aux.slice(firstSend, firstSend + 4).map((send, pageIndex) => { const sendIndex = firstSend + pageIndex; return `<div class="mf-aux mf-send-row">
      ${sendKnob(send, sendIndex, faders.online, cutRule(send, channel, sendIndex))}
      <span class="mf-lbl" data-auxiliary-open="${sendIndex + 1}" role="button" tabindex="0" title="${foldBack(channel, sendIndex) ? 'FOLD BACK' : 'AUX'} ${sendIndex + 1}: touch to put its sends on faders (AUX SENDS)">${foldBack(channel, sendIndex) ? 'FB' : 'A'}${sendIndex + 1}</span>
    </div>`; }).join('') + pageKey; // 1 2 3 4 from the top down (user, 2026-12-09: `"the aux should be stack 1 2 3 4"`).
  // SENS is the trim of the input that the key IN 1 / IN 2 names.
  const sensitivity = shownSensitivity(channel);
  return `<div class="mf-page mf-route-page">
    <!-- the channel's meter, vertical, right beside its routing (user, 2026-12-08) -->
    <div class="mf-route-top" data-strip-meter="${channel.ch}">
      <div class="mf-route-keys">
        ${channel.ch >= M460_FIRST_CHANNEL ? assignBank(channel) : `<div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', channel.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', channel.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
        <div class="mf-winks mf-subs">${subs}</div>`}
        <!-- the input selector, the same as the fader's, right below SUB 1-2 (user, 2026-12-12): its first 8 characters on
             two rows of 4 ("first 8 chars across 2 rows of 4") -->
        <div class="mf-route-pick">${pick(channel, 4)}</div>
      </div>
      ${meterOf(channel, 'mf-bars mf-route-bars')}
    </div>
    <!-- SENS, the input trim (user, 2026-12-06: "we need a sensitivity knob here"; the M470A's SENS) -->
    <div class="mf-sens-row">
    ${inputKey(channel)}
    <div class="mf-sens">
      <div class="wr-pan mf-auxknob wr-multiturn" style="--rot:${sensitivityRotation(sensitivity)}deg">${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="sens" data-turns="${SENSITIVITY_TURNS}" min="${SENSITIVITY_MINIMUM}" max="${SENSITIVITY_MAXIMUM}" step="0.5" value="${sensitivity}" aria-label="${escapeMarkup(`${channel.ch} sensitivity`)}" title="${escapeMarkup(`SENS ${sensitivity > 0 ? '+' : ''}${sensitivity.toFixed(1)} dB (double-click: 0)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">SENS</span>
    </div>
    <!-- TRANSDUCER beside SENS (user, 2026-12-09: "beside the sens should be a button called Transducer, this should load the
         microphone selector from the data list"): opens this channel's microphone (mic-panel.ts), as holding the model number does -->
    ${channelInsertKeys(channel)}
    <div class="mf-sens mf-xdcr">
      ${winkKey('data-mf-key="mic"', false, 'amber', 'MIC', 'TRANSDUCER: pick this channel\'s microphone (maker, model, type, pattern) from the microphone list').replace(' disabled', '')}
      <span class="mf-lbl">TRANSDUCER</span>
    </div>
    </div>
    <div class="mf-auxes">${auxiliaryHtml}</div>
  </div>`;
}

/** Gives the channels of the bank of a channel as its bank key names them: "17-24". */
const homeBank = (channelNumber: number): string => { const first = channelNumber - ((channelNumber - 1) % 8); return `${first}-${Math.min(first + 7, CHANNELS)}`; };
/**
 * Gives the two turn keys at the foot of a strip. On a strip of a bank: ROUTE (or FADER) and the equaliser key. On a pinned strip (XTM
 * #441) the same two places hold its home bank, which turns the console there, and UNPIN: a pinned strip never turns over.
 */
function turnKeys(channelNumber: number, route: boolean, pinned: boolean): string {
  if (pinned) {
    return `<div class="mf-foot-keys mf-foot-route mf-foot-pinned">
      <button type="button" class="mf-turn mf-home" data-mf-key="home" title="${escapeMarkup(`Channels ${homeBank(channelNumber)}: turn the console to the bank of this strip`)}" aria-label="${escapeMarkup(`Home bank ${homeBank(channelNumber)} of channel ${channelNumber}`)}">${homeBank(channelNumber)}</button>
      <button type="button" class="mf-turn mf-unpin" data-mf-key="unpin" title="UNPIN: take this strip out of the PINS bucket; it stays in its bank">UNPIN</button>
    </div>`;
  }
  return `<div class="mf-foot-keys mf-foot-route">
      <button type="button" class="mf-turn" data-mf-key="page" title="${route ? 'FADER: turn this strip over to its fader face (M470F); the others stay' : 'ROUTE: turn this strip over to its router face (M470R: MASTER, SUB, AUX); the others stay'}">${route ? 'FADER' : 'ROUTE'}</button>
      <!-- the triangle (user, 2026-12-10: "fader and EQ on the router... router and fader on the eq and router and eq
           buttons on the fader", "it is a triangle now"): EQ opens this channel's EQ rack in this rack's place -->
      <button type="button" class="mf-turn mf-eq" data-mf-key="eq" title="EQ: this channel's equalizer (CONSOLE EQ)">EQ</button>
    </div>`;
}

/**
 * Gives the HTML (HyperText Markup Language) of the module of channel n: the M470F (FADER page) or, with `route`, the M470R (ROUTE page).
 *
 * Why: the user asked for a fader module with two pages (user, 2026-12-06: "a rack of faders from the AMS81 … those
 * should be called M470F for fader", "each should have two pages"). index.ts draws the racks from these modules.
 */
export function faderModuleHtml(channelNumber: number, route: boolean, pinned = false): string {
  const channel = faders.ch(channelNumber);
  const name = channel.stereo ? `ST ${channelNumber}` : channelName(channelNumber);
  const routeModel = channelNumber >= M460_FIRST_CHANNEL ? 'M460' : 'M470R';
  const insertReturn = channelInsertReturns(channel);
  const sign = groupSign(channel);
  return nameChannelControls(`<section class="wbs-mod mf-mod${route ? ' mf-route' : ''}${pinned ? ' mf-pinned' : ''}${faders.online ? '' : ' ir-idle'}${onPlayback(channel) ? ' mf-playback' : ''}${insertReturn.className}" data-mf-mod="${channelNumber}"${!pinned && channelNumber > 1 && channelNumber % 8 === 1 ? ' data-rack-break="rack"' : ''} aria-label="${escapeMarkup(`${route ? `${routeModel} assignment` : 'M470F fader'} ${name}`)}">
    <!-- M470F the fader, M470R its routing page (user, 2026-12-06: "M470F … f Fader", "then the M470R") -->
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${route ? routeModel : 'M470F'}</span></div>
    ${route ? routePage(channel) : faderPage(channel).replace('class="pgf mf-pg"', `class="pgf mf-pg"${pgCapAttribute(names.colours[String(channelNumber)])}`)}
    <!-- the channel's name, the user's to give (user, 2026-12-06: "yellow channel name here"; 2026-12-07: "this yellow
         should be a masking tape"; "two lines and a bit wider"): written, coloured or drawn on (src/modules/masking-tape.ts);
         no FLT / COMP keys above it (user, 2026-12-07: "get rid of filter and compresor") -->
    <!-- the four keys in one row above the tape (user, 2026-12-14: "the yellow buttons should all be alined above the masking") -->
    <div class="mf-foot-row">
    ${turnKeys(channelNumber, route, pinned)}
    <!-- GCA (user, 2026-12-13: "we need 2 more buttons on the console... GCA,,,, this is assigning it to a GCA"): the
         assign steps the strip through GCA 1 … 8 and off (lit while on one); GCAS opens the M470G rack (SUMMING ▸ GCA) -->
    <div class="mf-foot-keys mf-foot-gca">
      <button type="button" class="mf-turn mf-gca${channel.gca ? ' lit' : ''}" data-mf-key="gca"${sign.attribute} aria-pressed="${!!channel.gca}" title="${channel.gca ? escapeMarkup(`${sign.words ? `${sign.words}. ` : ''}On GCA ${channel.gca}: push for the next GCA (after 8: none)`) : 'GCA: push to put this strip on GCA 1, again for the next'}"${faders.online ? '' : ' disabled'}>${channel.gca ? `GCA ${escapeMarkup(channel.gca)}` : 'GCA –'}</button>
      <button type="button" class="mf-turn" data-mf-key="gcas" title="GCAS: the eight M470G GCA masters (SUMMING ▸ GCA)">GCAS</button>
    </div>
    </div>
    <!-- the tape at the foot (user, 2026-12-09: "masking down") -->
    ${stackedTapes(channelNumber, name)}
    <div class="wbs-mod-does">${route ? 'ASSIGNMENT' : 'FADER'}</div><!-- the M470R is an assignment module (user, 2026-12-09) -->
    <!-- the rack and channel ID, at the foot's bottom left (user, 2026-12-09: "it should show the instance of the channel so
         1-12 in the bottom left corner", "they each need a rack and channel ID"): the FADERS rack, channel 1 … 12 -->
    <div class="mod-id" aria-hidden="true">FDR1·${channelNumber}</div>
    ${insertReturn.html}
  </section>`, channelNumber);
}
