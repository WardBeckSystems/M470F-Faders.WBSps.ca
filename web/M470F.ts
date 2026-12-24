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
 * - ROUTE: the assigns of the M470C, MASTER 1 · 2 and SUB 1 … 8 (PAN between the pairs); SENS, INSERT and TRANSDUCER;
 *   and the four auxiliary sends of the M470A, each with ON, PRE / PST and its level.
 *
 * The key at the foot turns the page. This file draws the module. Other files:
 * - strip-keys.ts: the keys and the text helpers.
 * - placed.ts: the values that a placed channel takes from the placement.
 * - insert-return.ts: the INSERT key and the INSERT RETURN screw.
 * - tape-stack.ts: the name tapes and their stack.
 * - lost-source.ts: the name of a source that is gone.
 *
 * This file re-exports their public items, so that the callers (index.ts, summing.ts, console-inserts.ts, the XTM (Ward-Beck XTM console))
 * import from one place. Used by: index.ts, summing.ts, console-inserts.ts, src/modules/venue/set.ts,
 * PLACE.STAGE.WBSps.ca.
 */

import { stripBars, stripVu } from './strip-meter';
import { ELMA_GAIN, PAN_LAW, PUSH_LAW, PICK_LAW, pushRot } from '../../src/modules/elma-knob';
import { PG_CAP, pgCapAttr } from '../../src/modules/pg-fader';
import { flowOptions } from '../../src/modules/flow-options';
import { faders, FADER_OFF, FADER_MAXIMUM, faderPosition, faderMark, AUXILIARY_OFF, AUXILIARY_MAXIMUM, type FaderCh, SUBS, SENSITIVITY_MINIMUM, SENSITIVITY_MAXIMUM } from './faders';
import { escapeHtml, decibelsText, key, winkKey, wink, winkRow } from './strip-keys';
import { levelOf, panOf, pullOf, pushOf, channelName } from './placed';
import { insertKey, insertReturnSelect } from './insert-return';
import { lostSource } from './lost-source';
import { names, stackedTapes } from './tape-stack';

export { escapeHtml as esc, decibelsText as dB, key, winkKey, wink, winkRow } from './strip-keys';
export { placedLive, placed, levelOf, panOf, pullOf, pushOf, depthOf, channelName as chName } from './placed';
export { insertKey as insKey, insertReturnSelect as insRx } from './insert-return';
export { names, tapeStack, setTapeStack, stackSource, STACK_MAXIMUM as STACK_MAX, type StackedTape } from './tape-stack';

/** Gives an Elma knob with its range input and its label. Why: PAN, PUSH and PICK use the same knob. */
const knob = (channel: FaderCh, key: string, value: number, minimum: number, maximum: number, rot: number, label: string, title: string) =>
  `<div class="mf-pan-col"><div class="wr-pan mf-pan" style="--rot:${rot}deg">${key === 'pan' ? PAN_LAW : key === 'push' ? PUSH_LAW : key === 'pull' ? PICK_LAW : ''}${ELMA_GAIN}
      <input type="range" class="wr-mix-pan" data-mf="${key}" min="${minimum}" max="${maximum}" step="0.05" value="${value}" aria-label="${escapeHtml(`${channel.ch} ${label}`)}" title="${escapeHtml(title)}"${faders.online ? '' : ' disabled'}></div>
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
function pick(channel: FaderCh, columns = 8): string {
  // Every flow, the console's own outputs too: the POOL MANAGER bars the ones this channel feeds (user, 2026-12-14:
  // "the console should be able to see any output - only condition no feedback possibilities").
  const { attribute: attribute, options: options } = flowOptions('faders-ch', () => false, channel.flow, { title: (flow) => `${flow.domain} · ${flow.channels} ch · ${flow.id}` });
  const lost = lostSource(channel.flow, channel.label, columns);
  const name = channel.stereo ? `ST ${channel.ch}` : channelName(channel.ch);
  const title = faders.online ? lost.title && ` title="${escapeHtml(lost.title)}"` : ` disabled title="${NO_TAP_WHY}"`;
  return `<select class="ir-rx-pick mf-pick"${attribute} data-mf-ch="${channel.ch}" data-dm-cols="${columns}" data-dm-rows="2"${columns === 4 ? ' data-dm-split="chars"' : ''} aria-label="${escapeHtml(`${name} source`)}"${title}><option value="">${faders.online ? `${name} —` : 'no TAP'}</option>${lost.option}${options}</select>`;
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
const channelOn = (channel: FaderCh) => `<button type="button" class="wr-chon${channel.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${channel.on}" aria-label="CH ON, channel ${channel.ch}" title="${faders.online ? `CH ON: channel ${channel.ch} on or off` : NO_TAP_WHY}"${faders.online ? '' : ' aria-disabled="true"'}><span>CH ON</span></button>`;

/** Gives the FADER page: the input selector, channel ON, SOLO, PAN · PUSH · PICK, the fader and the meter. */
function faderPage(channel: FaderCh): string {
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
      <div class="mf-solo">${key('data-mf-key="solo"', !!channel.solo, 'amber', 'SOLO', 'SOLO: while any channel is soloed, the masters and subs carry only the soloed ones')}</div>
      <div class="pgf mf-pg" style="--pos:${faderCapPosition(levelOf(channel))}">${FADER_SCALE}${FADER_SCALE.replace('class="pgf-scale"', 'class="pgf-scale pgf-scale-r"')}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
        <input type="range" class="pgf-range" data-mf="lvl" min="0" max="1" step="0.001" value="${faderCapPosition(levelOf(channel)).toFixed(3)}" aria-label="${escapeHtml(`${channel.ch} level`)}" title="${escapeHtml(`Level ${faderMark(levelOf(channel))} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
      ${meterOf(channel, 'mf-bars')}
    </div>
  </div>`;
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
  const pages = channel.aux.length > 4 ? `<div class="mf-auxpage">${[0, 1].map((page) => `<button type="button" class="wbs-key mf-auxpage-key${page === auxiliaryPage ? ' active' : ''}" data-mf-auxpage="${page}" aria-pressed="${page === auxiliaryPage}" title="AUX ${page * 4 + 1}-${page * 4 + 4} on the strips">A${page * 4 + 1}-${page * 4 + 4}</button>`).join('')}</div>` : '';
  const auxiliaryHtml = pages + channel.aux.slice(firstSend, firstSend + 4).map((send, pageIndex) => { const sendIndex = firstSend + pageIndex; return `<div class="mf-aux">
      ${winkKey(`data-mf-key="aon${sendIndex + 1}"`, send.on !== false, 'green', 'ON', `AUX ${sendIndex + 1} ON`)}
      ${winkKey(`data-mf-key="pre${sendIndex + 1}"`, send.pre, 'amber', send.pre ? 'PRE' : 'PST', `AUX ${sendIndex + 1}: PRE (lit) before the fader, PST after it`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxiliaryRotation(send.level_db)}deg">${auxiliarySilk()}${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="aux${sendIndex + 1}" min="${AUXILIARY_OFF}" max="${AUXILIARY_MAXIMUM}" step="0.5" value="${send.level_db}" aria-label="${escapeHtml(`AUX ${sendIndex + 1} send`)}" title="${escapeHtml(`AUX ${sendIndex + 1} ${decibelsText(send.level_db, AUXILIARY_OFF)}`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl" title="AUX ${sendIndex + 1}">A${sendIndex + 1}</span>
    </div>`; }).join(''); // 1 2 3 4 from the top down (user, 2026-12-09: `"the aux should be stack 1 2 3 4"`).
  return `<div class="mf-page mf-route-page">
    <!-- the channel's meter, vertical, right beside its routing (user, 2026-12-08) -->
    <div class="mf-route-top" data-strip-meter="${channel.ch}">
      <div class="mf-route-keys">
        <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', channel.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', channel.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
        <div class="mf-winks mf-subs">${subs}</div>
        <!-- the input selector, the same as the fader's, right below SUB 1-2 (user, 2026-12-12): its first 8 characters on
             two rows of 4 ("first 8 chars across 2 rows of 4") -->
        <div class="mf-route-pick">${pick(channel, 4)}</div>
      </div>
      ${meterOf(channel, 'mf-bars mf-route-bars')}
    </div>
    <!-- SENS, the input trim (user, 2026-12-06: "we need a sensitivity knob here"; the M470A's SENS) -->
    <div class="mf-sens-row">
    <div class="mf-sens">
      <div class="wr-pan mf-auxknob" style="--rot:${sensitivityRotation(channel.sens_db ?? 0)}deg">${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="sens" data-turns="${SENSITIVITY_TURNS}" min="${SENSITIVITY_MINIMUM}" max="${SENSITIVITY_MAXIMUM}" step="0.5" value="${channel.sens_db ?? 0}" aria-label="${escapeHtml(`${channel.ch} sensitivity`)}" title="${escapeHtml(`SENS ${(channel.sens_db ?? 0) > 0 ? '+' : ''}${(channel.sens_db ?? 0).toFixed(1)} dB (double-click: 0)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">SENS</span>
    </div>
    <!-- TRANSDUCER beside SENS (user, 2026-12-09: "beside the sens should be a button called Transducer, this should load the
         microphone selector from the data list"): opens this channel's microphone (mic-panel.ts), as holding the model number does -->
    ${insertKey(channel, `INS CH ${channel.ch}`)}
    <div class="mf-sens mf-xdcr">
      ${winkKey('data-mf-key="mic"', false, 'amber', 'MIC', 'TRANSDUCER: pick this channel\'s microphone (maker, model, type, pattern) from the microphone list').replace(' disabled', '')}
      <span class="mf-lbl">TRANSDUCER</span>
    </div>
    </div>
    <div class="mf-auxes">${auxiliaryHtml}</div>
  </div>`;
}

/**
 * Gives the HTML (HyperText Markup Language) of the module of channel n: the M470F (FADER page) or, with `route`, the M470R (ROUTE page).
 *
 * Why: the user asked for a fader module with two pages (user, 2026-12-06: "a rack of faders from the AMS81 … those
 * should be called M470F for fader", "each should have two pages"). index.ts draws the racks from these modules.
 */
export function m470fHtml(channelNumber: number, route: boolean): string {
  const channel = faders.ch(channelNumber);
  const name = channel.stereo ? `ST ${channelNumber}` : channelName(channelNumber);
  const insertReturn = insertReturnSelect('ch', channelNumber, channel);
  return `<section class="wbs-mod mf-mod${route ? ' mf-route' : ''}${faders.online ? '' : ' ir-idle'}${insertReturn.className}" data-mf-mod="${channelNumber}"${channelNumber > 1 && channelNumber % 8 === 1 ? ' data-rack-break="rack"' : ''} aria-label="${escapeHtml(`${route ? 'M470R assignment' : 'M470F fader'} ${name}`)}">
    <!-- M470F the fader, M470R its routing page (user, 2026-12-06: "M470F … f Fader", "then the M470R") -->
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i>${route ? '<span>M470R</span>' : '<span>M470F</span>'}</div>
    ${route ? routePage(channel) : faderPage(channel).replace('class="pgf mf-pg"', `class="pgf mf-pg"${pgCapAttr(names.col[String(channelNumber)])}`)}
    <!-- the channel's name, the user's to give (user, 2026-12-06: "yellow channel name here"; 2026-12-07: "this yellow
         should be a masking tape"; "two lines and a bit wider"): written, coloured or drawn on (src/modules/masking-tape.ts);
         no FLT / COMP keys above it (user, 2026-12-07: "get rid of filter and compresor") -->
    <!-- the four keys in one row above the tape (user, 2026-12-14: "the yellow buttons should all be alined above the masking") -->
    <div class="mf-foot-row">
    <div class="mf-foot-keys mf-foot-route">
      <button type="button" class="mf-turn" data-mf-key="page" title="${route ? 'FADER: turn this strip over to its fader face (M470F); the others stay' : 'ROUTE: turn this strip over to its router face (M470R: MASTER, SUB, AUX); the others stay'}">${route ? 'FADER' : 'ROUTE'}</button>
      <!-- the triangle (user, 2026-12-10: "fader and EQ on the router... router and fader on the eq and router and eq
           buttons on the fader", "it is a triangle now"): EQ opens this channel's EQ rack in this rack's place -->
      <button type="button" class="mf-turn mf-eq" data-mf-key="eq" title="EQ: this channel's equalizer (CONSOLE EQ)">EQ</button>
    </div>
    <!-- GCA (user, 2026-12-13: "we need 2 more buttons on the console... GCA,,,, this is assigning it to a GCA"): the
         assign steps the strip through GCA 1 … 8 and off (lit while on one); GCAS opens the M470G rack (SUMMING ▸ GCA) -->
    <div class="mf-foot-keys mf-foot-gca">
      <button type="button" class="mf-turn mf-gca${channel.gca ? ' lit' : ''}" data-mf-key="gca" aria-pressed="${!!channel.gca}" title="${channel.gca ? `On GCA ${channel.gca}: push for the next GCA (after 8: none)` : 'GCA: push to put this strip on GCA 1, again for the next'}"${faders.online ? '' : ' disabled'}>${channel.gca ? `GCA ${channel.gca}` : 'GCA –'}</button>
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
  </section>`;
}
