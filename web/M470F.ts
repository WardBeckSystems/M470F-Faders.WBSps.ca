/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M470F fader module and its ROUTE page, the M470R.
 *
 * Why: the user asked for it (user, 2026-12-06: "a rack of faders from the AMS81 … those should be called M470F for
 * fader", "each should have two pages", "input routing this should be the auxes from the M470A and the sub masters of
 * the M470C and the stereo faders"). The M470 input modules of 1977|10 had no fader: the P&G fader was in the fader
 * panel of the console. Here each channel has one module with two pages:
 *
 * - FADER: the red input selector (the source, any MXL flow), CH ON and SOLO, PAN · PUSH · PICK, and the P&G fader of
 *   the AMS-81 with the meter of the channel beside it.
 * - ROUTE: the assigns of the M470C, MASTER 1 · 2 and SUB 1 … 8 (PAN between the pairs); SENS, INSERT and TRANSDUCER;
 *   and the four AUX sends of the M470A, each with ON, PRE / PST and its level.
 *
 * The key at the foot turns the page. This file draws the module. Other files:
 * - strip-keys.ts: the keys and the text helpers.
 * - placed.ts: the values that a placed channel takes from the placement.
 * - insert-return.ts: the INSERT key and the INSERT RETURN screw.
 * - tape-stack.ts: the name tapes and their stack.
 * - lost-source.ts: the name of a source that is gone.
 *
 * This file re-exports their public items, so that the callers (index.ts, summing.ts, console-inserts.ts, the XTM)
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
const knob = (c: FaderCh, k: string, v: number, min: number, max: number, rot: number, label: string, title: string) =>
  `<div class="mf-pan-col"><div class="wr-pan mf-pan" style="--rot:${rot}deg">${k === 'pan' ? PAN_LAW : k === 'push' ? PUSH_LAW : k === 'pull' ? PICK_LAW : ''}${ELMA_GAIN}
      <input type="range" class="wr-mix-pan" data-mf="${k}" min="${min}" max="${max}" step="0.05" value="${v}" aria-label="${escapeHtml(`${c.ch} ${label}`)}" title="${escapeHtml(title)}"${faders.online ? '' : ' disabled'}></div>
    <span class="mf-lbl">${label}</span></div>`;

/** Gives the position of the cap for a level (faders.ts faderPos). */
export const pgPos = faderPosition;
/**
 * The silk round an AUX level knob (user, 2026-12-17: "this needs the lines and the halo"): the halo, an arc from the
 * bottom stop to the top one, eleven lines out from it (longer at the ends and the middle). `down`: a line from the
 * foot of the knob down to its ON key ("and a vertical line towards the on switch"). Drawn in a 100-unit box about the
 * knob (web-router.css .wr-panlaw), stroked (faders.css .mf-silk).
 */
export const auxSilk = (down = false) => `<svg class="wr-panlaw mf-silk" viewBox="-50 -50 100 100" aria-hidden="true"><path class="mf-silk-halo" d="M-23.3 23.3A33 33 0 1 1 23.3 23.3"/><path d="M-24.7 24.7L-30.4 30.4M-34.7 11.3L-39.0 12.7M-36.1 -5.7L-40.5 -6.4M-29.5 -21.5L-33.2 -24.1M-16.6 -32.5L-18.6 -36.5M0.0 -35.0L0.0 -43.0M16.6 -32.5L18.6 -36.5M29.5 -21.5L33.2 -24.1M36.1 -5.7L40.5 -6.4M34.7 11.3L39.0 12.7M24.7 24.7L30.4 30.4"/>${down ? '<path class="mf-silk-down" d="M0 44V74"/>' : ''}</svg>`;
/** The AUX page the M470R strips show: 0 (A1-A4) or 1 (A5-A8), kept. */
export let auxPage = (() => { try { return +(localStorage.getItem('xtm.faders.auxpage') ?? 0) === 1 ? 1 : 0; } catch { return 0; } })();
/** Shows AUX page `p` on every strip. */
export function setAuxPage(p: number): void { auxPage = p === 1 ? 1 : 0; try { localStorage.setItem('xtm.faders.auxpage', String(auxPage)); } catch { /* none */ } }
/** The turns of the SENS pot, end to end (user, 2026-12-17: "this should be a 5 turn pot"). */
export const SENS_TURNS = 5;
/** Gives the knob angle of a SENS in dB: five whole turns from the bottom stop, its pointer at the top at both ends. */
export const sensRot = (v: number) => ((Math.max(SENSITIVITY_MINIMUM, Math.min(SENSITIVITY_MAXIMUM, v)) - SENSITIVITY_MINIMUM) / (SENSITIVITY_MAXIMUM - SENSITIVITY_MINIMUM)) * 360 * SENS_TURNS;
/** Gives the knob angle of an AUX level in dB, −135° … +135°. */
export const auxRot = (v: number) => ((Math.max(AUXILIARY_OFF, Math.min(AUXILIARY_MAXIMUM, v)) - AUXILIARY_OFF) / (AUXILIARY_MAXIMUM - AUXILIARY_OFF)) * 270 - 135;
/**
 * The marks of the scale of the M470F fader, drawn again from the fader of the console (user, 2026-12-07: "the fader
 * needs to really be redone … the fader cap is wrong sized", with a photograph of the P&G fader and a drawing of it).
 *
 * The fader is a long black slot, the scale beside it, and the black cap. The cap has ribs across it, a bright edge at
 * each end where it rounds over, and a white line across the middle. The cap is 0.64 as wide as it is tall. Its line
 * sits on the mark: 0 at the top, −15 at unity, ∞ (off) at the bottom (faders.ts FADER_TAPER).
 */
const MF_MARKS: [number, string][] = [0, -5, -10, -15, -20, -30, -40, -50, -60, -70].map((d) => [d + FADER_MAXIMUM, String(-d)] as [number, string]).concat([[FADER_OFF, '∞']]);
/** Gives the scale of the fader (its marks). Why: the M470F and the M473 show the same scale. */
export const MF_SCALE = `<span class="pgf-scale" aria-hidden="true">${MF_MARKS.map(([db, t]) => `<b style="--at:${pgPos(db)}"${t === '∞' ? ' class="pgf-inf"' : ''}>${t}</b>`).join('')}</span>`;
/** Gives the red input selector, two lines of `cols` letters: any MXL flow, but not the outputs of the rack. */
function pick(c: FaderCh, cols = 8): string {
  // Every flow, the console's own outputs too: the POOL MANAGER bars the ones this channel feeds (user, 2026-12-14:
  // "the console should be able to see any output - only condition no feedback possibilities").
  const { attr, opts } = flowOptions('faders-ch', () => false, c.flow, { title: (f) => `${f.domain} · ${f.channels} ch · ${f.id}` });
  const lost = lostSource(c.flow, c.label, cols);
  const name = c.stereo ? `ST ${c.ch}` : channelName(c.ch);
  const title = faders.online ? lost.title && ` title="${escapeHtml(lost.title)}"` : ` disabled title="${NO_TAP_WHY}"`;
  return `<select class="ir-rx-pick mf-pick"${attr} data-mf-ch="${c.ch}" data-dm-cols="${cols}" data-dm-rows="2"${cols === 4 ? ' data-dm-split="chars"' : ''} aria-label="${escapeHtml(`${name} source`)}"${title}><option value="">${faders.online ? `${name} —` : 'no TAP'}</option>${lost.option}${opts}</select>`;
}

/** Gives the meter of the channel (strip-meter.ts): the bars of the AMS-81, one bar for each channel (stereo: two), or
 *  the vertical VU in the .ca themes. The levels of the TAP move it (index.ts StripMeters). */
const meterOf = (c: FaderCh, cls: string) => stripBars(c.stereo ? 2 : 1, cls) + stripVu();

/** Why a mixing key does nothing without the TAP (its title, so its description; the source picker says the same). */
export const NO_TAP_WHY = 'Start the Ward-Beck Audio Tap: it does the mixing';

/**
 * Gives CH ON, beside the knob on the FADER page (the M470R has none). Named with its channel (XTM#174: 16 keys were
 * all "CH ON"); without the TAP it is aria-disabled, not disabled, so Tab still reaches it and its title says why
 * (index.ts ignores the press).
 */
const chOn = (c: FaderCh) => `<button type="button" class="wr-chon${c.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${c.on}" aria-label="CH ON, channel ${c.ch}" title="${faders.online ? `CH ON: channel ${c.ch} on or off` : NO_TAP_WHY}"${faders.online ? '' : ' aria-disabled="true"'}><span>CH ON</span></button>`;

/** Gives the FADER page: the input selector, CH ON, SOLO, PAN · PUSH · PICK, the fader and the meter. */
function faderPage(c: FaderCh): string {
  return `<div class="mf-page mf-fader-page">
    ${pick(c)}
    <!-- CH ON to the left of the BAL / PAN knob, the knob still centred (user, 2026-12-08: "CH ON should be beside to
         the left of the BAL knob on the 470F") -->
    <div class="mf-pan-row mf-pan3">
    <!-- CH ON left of the three knobs, as big as it can be; the knobs on the right; SOLO above the VU (user, 2026-12-13:
         "the 3 knobs should be moved to the right. Then The channel on should be on the left of the 3 as big as
         possible. then the solo button boes above the VU meter") -->
    <div class="mf-on-solo">${chOn(c)}</div>
    <!-- three knobs (user, 2026-12-09: "pan is left to right.... we need push that is depth far and near then LIFT this
         is height of the sound", "3 knobs", "PAN PUSH and not lift PULL", "and pull up and pull down", "push away", "closer and
         away"): PAN and PUSH where the placement's position n stands, PICK its height (was PULL, 2026-12-10) -->
    <div class="mf-knobs3">
    ${knob(c, 'pan', panOf(c), -1, 1, panOf(c) * 135, c.stereo ? 'BAL' : 'PAN', 'PAN: left … right (double-click: centre)')}
    ${knob(c, 'push', pushOf(c), -1, 1, pushRot(pushOf(c)), 'PUSH', 'PUSH: F front, closer … B back, away (double-click: centre)')}
    ${knob(c, 'pull', pullOf(c), -1, 1, pushRot(pullOf(c)), 'PICK', 'PICK: the height of the sound, C ceiling … F floor (double-click: level)')}
    </div>
    </div>
    <div class="mf-fm" data-strip-meter="${c.ch}">
      <div class="mf-solo">${key('data-mf-key="solo"', !!c.solo, 'amber', 'SOLO', 'SOLO: while any channel is soloed, the masters and subs carry only the soloed ones')}</div>
      <div class="pgf mf-pg" style="--pos:${pgPos(levelOf(c))}">${MF_SCALE}${MF_SCALE.replace('class="pgf-scale"', 'class="pgf-scale pgf-scale-r"')}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
        <input type="range" class="pgf-range" data-mf="lvl" min="0" max="1" step="0.001" value="${pgPos(levelOf(c)).toFixed(3)}" aria-label="${escapeHtml(`${c.ch} level`)}" title="${escapeHtml(`Level ${faderMark(levelOf(c))} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
      ${meterOf(c, 'mf-bars')}
    </div>
  </div>`;
}

/**
 * Gives the ROUTE page, with the layout of the M520 (user, 2026-12-06: "look at the M470A", "the WINK buttons are
 * needed", "for the pre and the On button look at the M520 how the aux is done", "master is M1 and M2", "make 8
 * subs"): M1 · M2 and SUB 1-8 as wink keys side by side, then AUX 1 … 4 from the top down. Each AUX is one
 * row: PRE / PST, its level knob, its name, ON (user, 2026-12-16: "the ON on the right of the text").
 */
function routePage(c: FaderCh): string {
  const sub = Array.from({ length: SUBS }, (_, i) => !!c.subs[i]);
  const sw = (i: number) => wink(`data-mf-key="sub${i + 1}"`, sub[i], `SUB ${i + 1}`);
  // The highest pair is at the top, as 3 · 4 above 1 · 2 on the M470A.
  const subs = Array.from({ length: SUBS / 2 }, (_, p) => SUBS / 2 - 1 - p).map((p) => winkRow(String(2 * p + 1), sw(2 * p), sw(2 * p + 1), String(2 * p + 2))).join('');
  // Eight AUX on two pages of four (user, 2026-12-17: "8 auxiliaries"; four rows are all the strip holds): 1-4 or 5-8.
  const p0 = auxPage * 4;
  const pages = c.aux.length > 4 ? `<div class="mf-auxpage">${[0, 1].map((p) => `<button type="button" class="wbs-key mf-auxpage-key${p === auxPage ? ' active' : ''}" data-mf-auxpage="${p}" aria-pressed="${p === auxPage}" title="AUX ${p * 4 + 1}-${p * 4 + 4} on the strips">A${p * 4 + 1}-${p * 4 + 4}</button>`).join('')}</div>` : '';
  const aux = pages + c.aux.slice(p0, p0 + 4).map((a, j) => { const i = p0 + j; return `<div class="mf-aux">
      ${winkKey(`data-mf-key="aon${i + 1}"`, a.on !== false, 'green', 'ON', `AUX ${i + 1} ON`)}
      ${winkKey(`data-mf-key="pre${i + 1}"`, a.pre, 'amber', a.pre ? 'PRE' : 'PST', `AUX ${i + 1}: PRE (lit) before the fader, PST after it`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${auxSilk()}${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="aux${i + 1}" min="${AUXILIARY_OFF}" max="${AUXILIARY_MAXIMUM}" step="0.5" value="${a.level_db}" aria-label="${escapeHtml(`AUX ${i + 1} send`)}" title="${escapeHtml(`AUX ${i + 1} ${decibelsText(a.level_db, AUXILIARY_OFF)}`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl" title="AUX ${i + 1}">A${i + 1}</span>
    </div>`; }).join(''); // 1 2 3 4 from the top down (user, 2026-12-09: "the aux should be stack 1 2 3 4").
  return `<div class="mf-page mf-route-page">
    <!-- the channel's meter, vertical, right beside its routing (user, 2026-12-08) -->
    <div class="mf-route-top" data-strip-meter="${c.ch}">
      <div class="mf-route-keys">
        <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', c.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', c.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
        <div class="mf-winks mf-subs">${subs}</div>
        <!-- the input selector, the same as the fader's, right below SUB 1-2 (user, 2026-12-12): its first 8 characters on
             two rows of 4 ("first 8 chars across 2 rows of 4") -->
        <div class="mf-route-pick">${pick(c, 4)}</div>
      </div>
      ${meterOf(c, 'mf-bars mf-route-bars')}
    </div>
    <!-- SENS, the input trim (user, 2026-12-06: "we need a sensitivity knob here"; the M470A's SENS) -->
    <div class="mf-sens-row">
    <div class="mf-sens">
      <div class="wr-pan mf-auxknob" style="--rot:${sensRot(c.sens_db ?? 0)}deg">${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="sens" data-turns="${SENS_TURNS}" min="${SENSITIVITY_MINIMUM}" max="${SENSITIVITY_MAXIMUM}" step="0.5" value="${c.sens_db ?? 0}" aria-label="${escapeHtml(`${c.ch} sensitivity`)}" title="${escapeHtml(`SENS ${(c.sens_db ?? 0) > 0 ? '+' : ''}${(c.sens_db ?? 0).toFixed(1)} dB (double-click: 0)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">SENS</span>
    </div>
    <!-- TRANSDUCER beside SENS (user, 2026-12-09: "beside the sens should be a button called Transducer, this should load the
         microphone selector from the data list"): opens this channel's microphone (mic-panel.ts), as holding the model number does -->
    ${insertKey(c, `INS CH ${c.ch}`)}
    <div class="mf-sens mf-xdcr">
      ${winkKey('data-mf-key="mic"', false, 'amber', 'MIC', 'TRANSDUCER: pick this channel\'s microphone (maker, model, type, pattern) from the microphone list').replace(' disabled', '')}
      <span class="mf-lbl">TRANSDUCER</span>
    </div>
    </div>
    <div class="mf-auxes">${aux}</div>
  </div>`;
}

/**
 * Gives the HTML of the module of channel n: the M470F (FADER page) or, with `route`, the M470R (ROUTE page).
 *
 * Why: the user asked for a fader module with two pages (user, 2026-12-06: "a rack of faders from the AMS81 … those
 * should be called M470F for fader", "each should have two pages"). index.ts draws the racks from these modules.
 */
export function m470fHtml(n: number, route: boolean): string {
  const c = faders.ch(n);
  const name = c.stereo ? `ST ${n}` : channelName(n);
  const rx = insertReturnSelect('ch', n, c);
  return `<section class="wbs-mod mf-mod${route ? ' mf-route' : ''}${faders.online ? '' : ' ir-idle'}${rx.className}" data-mf-mod="${n}"${n > 1 && n % 8 === 1 ? ' data-rack-break="rack"' : ''} aria-label="${escapeHtml(`${route ? 'M470R assignment' : 'M470F fader'} ${name}`)}">
    <!-- M470F the fader, M470R its routing page (user, 2026-12-06: "M470F … f Fader", "then the M470R") -->
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i>${route ? '<span>M470R</span>' : '<span>M470F</span>'}</div>
    ${route ? routePage(c) : faderPage(c).replace('class="pgf mf-pg"', `class="pgf mf-pg"${pgCapAttr(names.col[String(n)])}`)}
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
      <button type="button" class="mf-turn mf-gca${c.gca ? ' lit' : ''}" data-mf-key="gca" aria-pressed="${!!c.gca}" title="${c.gca ? `On GCA ${c.gca}: push for the next GCA (after 8: none)` : 'GCA: push to put this strip on GCA 1, again for the next'}"${faders.online ? '' : ' disabled'}>${c.gca ? `GCA ${c.gca}` : 'GCA –'}</button>
      <button type="button" class="mf-turn" data-mf-key="gcas" title="GCAS: the eight M470G GCA masters (SUMMING ▸ GCA)">GCAS</button>
    </div>
    </div>
    <!-- the tape at the foot (user, 2026-12-09: "masking down") -->
    ${stackedTapes(n, name)}
    <div class="wbs-mod-does">${route ? 'ASSIGNMENT' : 'FADER'}</div><!-- the M470R is an assignment module (user, 2026-12-09) -->
    <!-- the rack and channel ID, at the foot's bottom left (user, 2026-12-09: "it should show the instance of the channel so
         1-12 in the bottom left corner", "they each need a rack and channel ID"): the FADERS rack, channel 1 … 12 -->
    <div class="mod-id" aria-hidden="true">FDR1·${n}</div>
    ${rx.html}
  </section>`;
}
