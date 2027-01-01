/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The SUMMING tab (MIX): eight M473 sub-group modules and the M479 auxiliary masters.
 *
 * Why: the user asked for it (user, 2026-12-09: "there is also a need for a summing tab. this means there is M473
 * module needed", "this is a sub group module summing point", "busses can be however big into a sub group", "it can
 * route to the masters and auxes"). The TAP does the sums (SUB MODULE - Faders.WBSps.ca/rust, /api/faders {group}).
 *
 * Each M473 n takes SUB n of the console directly, in the mix of the TAP (user, 2026-12-09: "the M473 should be
 * getting their inputs from the console busses", "as direct as possible": never out to the network and back). From the
 * top to the foot:
 * - INSERT and ON (the INPUTS router patches the return, `INS SG n`).
 * - The red selector: SUB n only, or a flow of any width added beside it (the mix of the placement, a PRE-MIX bus …;
 *   never an output of the rack).
 * - M1 · M2 onto the masters (folded to stereo: 4.0 and 5.1 by the ITU (International Telecommunication Union) fold).
 * - The four auxiliary sends, as on the M470R (ON, PRE / PST, level; from its mono sum).
 * - The P&G fader with one meter bar for each channel.
 * - Its masking tape.
 *
 * Sub-group 1 starts on the mix of the placement. Used by: src/app.ts (SummingView).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { automationKeys, chooseAutomation, groupIdentifier } from './automation-keys';
import { ELMA_KNOB, ELMA_GAIN } from '../../src/modules/elma-knob';
import { StripMeters, stripBars, stripVu, toneOf } from './strip-meter';
import { PG_CAP, installPgDefinitions, pgCapAttribute } from '../../src/modules/pg-fader';
import { squareVuSvg, moveDial, SQVU_DEFINITIONS } from '../../src/modules/square-vu';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { maskingTape, tapeStore, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { placement } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { faders, GROUPS, FADER_OFF, AUXILIARY_OFF, AUXILIARY_MAXIMUM, faderDecibels, faderPosition, faderMark, type Group, type AuxMaster } from './faders';
import { lostSource } from './lost-source';
import { faderCapPosition, auxiliaryRotation, FADER_SCALE, key, wink, winkKey, winkRow, dB, insKey, insRx, auxiliarySilk, NO_TAP_WHY, sendKnob, sendOfPosition, sendPosition, paintSendKnob, cutRule, BEFORE_FADER_RULES } from './M470F';
import { escapeMarkup } from '../../src/core/escape-markup';
import { openBeforeFaderRule } from './before-fader-rule';
import { announce } from '../../src/app/announce';
import { nameGroupControls, nameMasterControls } from './parameter-names';

/** The names of the sub-groups on their tapes, kept in this browser. */
const names = tapeStore('xtm.summing');
/** The auxiliary tapes of the M479 (user, 2026-12-10: `"masking tape below the aux silk"`). */
export const auxiliaryNames = tapeStore('xtm.summing.aux');

/** Tells if `id` is an output of the rack. Why: the selector never offers one (a loop; SUB n is already wired in directly). */

/** Gives the red input selector of sub-group `g`: SUB n only, or a flow added beside it. */
function pick(group: Group): string {
  const { attribute: attribute, options: options } = flowOptions('summing', () => false, group.flow); // every flow: the POOL MANAGER bars feedback
  const lost = lostSource(group.flow, group.label, 4);
  return `<select class="ir-rx-pick mf-pick"${attribute} data-sg-group="${group.group}" data-dm-cols="4" data-dm-rows="2" aria-label="${escapeMarkup(`SUB GROUP ${group.group}: SUB ${group.group} direct, plus a flow`)}" title="${escapeMarkup(!faders.online ? 'Start the Ward-Beck Audio Tap: it does the summing' : lost.title || `SUB ${group.group} comes in directly; pick a flow to sum in beside it`)}"${faders.online ? '' : ' disabled'}><option value="">${faders.online ? `SUB ${group.group}` : 'no TAP'}</option>${lost.option}${options}</select>`;
}

/** Gives the meter of the bus beside the fader (user, 2026-12-09: "these meter should be the ams81 ones"): one micro
 *  POD-22 bar for each channel, or the vertical VU (Volume Unit) in the .ca themes (strip-meter.ts). */
const meterOf = (group: Group, title: string) => stripBars(group.channels, 'mf-bars sg-bars sg-p22', title) + stripVu();

/** Gives the HTML (HyperText Markup Language) of the M473 of sub-group n. Why: SummingView draws the rack from these modules. */
export function m473Html(groupNumber: number): string {
  const group = faders.group(groupNumber);
  const auxiliaryHtml = group.aux.map((send, sendIndex) => `<div class="mf-aux mf-send-row">
      ${sendKnob(send, sendIndex, faders.online, cutRule(send, group, sendIndex))}
      <span class="mf-lbl">${sendIndex + 1}</span>
    </div>`).reverse().join('');
  const width = group.channels ? `${group.channels} CH` : '';
  const insertReturn = insRx('sg', groupNumber, group); // Its INSERT return in the bottom screw.
  return nameGroupControls(`<section class="wbs-mod mf-mod sg-mod${faders.online ? '' : ' ir-idle'}${insertReturn.className}" data-mf-mod="${groupNumber}" aria-label="${escapeMarkup(`M473 sub group ${groupNumber}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M473</span></div>
    <div class="mf-page sg-page">
      <!-- INSERT and CH ON above the screen, the AUXes on the right above the meter, the fader the full height, the meter
           and the tape at the foot (user, 2026-12-10: "i would like the fader larger here. aux move to the right above the
           meter. meter and masking downward... ch on and insert above the dot matrix screen") -->
      <!-- 2026-12-14: the screen 4 wide so the AUXes move up beside it, CH ON just above the fader (user: "this could be
           compacted to 4 wide as well so the aux knobs cab more up", "the CH on button should be above the fader") -->
      <div class="mf-auxes sg-auxes"><span class="sg-aux-hd">AUX</span>${auxiliaryHtml}</div>
      <!-- 2026-12-19: CH ON top left, INSERT beside it (user: "the ch on button needs to be top left and insert moves over") -->
      <div class="mf-foot-keys sg-top">
        <div class="sg-on"><button type="button" class="wr-chon mf-on${group.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${escapeMarkup(group.on)}" aria-label="ON, group ${groupNumber}" title="${faders.online ? `ON: group ${groupNumber} on or off` : NO_TAP_WHY}"${faders.online ? '' : ' aria-disabled="true"'}><span>ON</span></button></div>
        ${insKey(group, `INS SG ${groupNumber}`)}
      </div>
      ${pick(group)}
      <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', group.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', group.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
      <div class="mf-fm sg-fm" data-strip-meter="${groupNumber}">
        <div class="pgf mf-pg"${pgCapAttribute(names.colours[String(groupNumber)])} style="--pos:${faderCapPosition(group.level_db)}">${FADER_SCALE}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
          <input type="range" class="pgf-range" data-mf="lvl" data-detents="${faderCapPosition(0).toFixed(3)}" min="0" max="1" step="0.001" value="${faderCapPosition(group.level_db).toFixed(3)}" aria-label="${escapeMarkup(`group ${groupNumber} level`)}" title="${escapeMarkup(`Level ${faderMark(group.level_db)} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
        ${meterOf(group, escapeMarkup(width))}
        ${automationKeys(groupIdentifier(groupNumber))}
      </div>
    </div>
    ${maskingTape(names, String(groupNumber), group.label ? group.label.toUpperCase().slice(0, 12) : `GROUP ${groupNumber}`, { className: 'mf-name', attributes: ` data-sg-name="${groupNumber}"` })}
    <div class="wbs-mod-does">SUB GROUP</div>
    ${insertReturn.html}
  </section>`, groupNumber);
}

/**
 * Gives the printed name of auxiliary master `masterNumber`. With a TAP that has the PRE rule (XTM #433) the name is
 * the key of the rule: a click or a right click opens its panel (before-fader-rule.ts), and a rule other than that of the start
 * shows a mark beside the name. The M479 has no room for a window of its own (measured: it went out of the module).
 * An older TAP gives no rule: then the name is only printed.
 */
function printedName(masterNumber: number, rule: AuxMaster['pre_rule'] | undefined): string {
  // An older TAP has no rule: the name only opens the auxiliary sends bucket (XTM #431). With a rule, the panel of the rule has that key.
  if (!rule) return `<span class="mf-lbl" data-auxiliary-open="${masterNumber}" role="button" tabindex="0" title="${escapeMarkup(`AUX ${masterNumber}: touch to put its sends on faders (AUX SENDS)`)}">AUX ${masterNumber}</span>`;
  const says = `AUX ${masterNumber}, PRE sends: ${BEFORE_FADER_RULES[rule].says}`;
  return `<button type="button" class="mf-lbl sg-prerule" data-am-rule="${masterNumber}" data-rule="${rule}" aria-haspopup="dialog" aria-label="${escapeMarkup(says)}" title="${escapeMarkup(`${says}. Click or right click: the PRE rule, and SENDS ON FADERS`)}">AUX ${masterNumber}</button>`;
}

/**
 * Gives the HTML of the M479 (user, 2026-12-09: `"aux 1234 need an M479 aux summing module"`): auxiliary 4 … 1, each with a
 * square VU above its ON and LEVEL, the printed name, then a masking tape for its name (user, 2026-12-10: "above the
 * `channel knobs should be square vu meters. and masking tape below the aux silk"`).
 *
 * Why: the auxiliary masters are after the sum (TAP: SUB MODULE - Faders.WBSps.ca/rust, /api/faders {aux_master}).
 */
/**
 * Gives one row of an M479: the square meter, ON, the level knob, the printed name and the tape of auxiliary master
 * `masterNumber`. Why: the M479 has four of them, and the M479S of the auxiliary sends bucket has the row of the picked one (XTM #431).
 */
export function auxiliaryMasterRow(masterNumber: number): string {
  const master: Partial<AuxMaster> & Pick<AuxMaster, 'level_db' | 'on'> = faders.s.aux_masters[masterNumber - 1] ?? { level_db: 0, on: true };
  return nameMasterControls(`<div class="sg-auxm">
      <div class="sg-auxvu" data-am-vu="${masterNumber - 1}">${squareVuSvg(undefined, 'crop')}</div>
      ${winkKey(`data-mf-key="am${masterNumber}"`, master.on, 'green', 'ON', `AUX ${masterNumber} ON`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxiliaryRotation(master.level_db)}deg">${auxiliarySilk(true)}${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="am${masterNumber}" min="${AUXILIARY_OFF}" max="${AUXILIARY_MAXIMUM}" step="0.5" value="${master.level_db}" aria-label="${escapeMarkup(`AUX ${masterNumber} master`)}" title="${escapeMarkup(`AUX ${masterNumber} ${dB(master.level_db, AUXILIARY_OFF)} (double-click: 0 dB)`)}"${faders.online ? '' : ' disabled'}></div>
      ${printedName(masterNumber, master.pre_rule)}
      ${maskingTape(auxiliaryNames, String(masterNumber), '', { className: 'mf-name sg-auxtape', attributes: ` data-am-name="${masterNumber}"` })}
    </div>`);
}

/** `top`: the highest auxiliary of the module, auxiliary top … top − 3 from the top down: two M479s hold the eight (user, 2026-12-17: "8 auxiliaries"). */
export function m479Html(top = 4): string {
  const rows = [top, top - 1, top - 2, top - 3].map(auxiliaryMasterRow).join('');
  return `<section class="wbs-mod mf-mod sg-mod sg-m479${faders.online ? '' : ' ir-idle'}" data-mf-mod="m479${top > 4 ? '.2' : ''}" aria-label="M479 aux summing ${top - 3}-${top}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M479</span></div>
    <div class="mf-page sg-auxms">${rows}</div>
    <div class="wbs-mod-does">AUX ${top - 3}-${top}</div>
  </section>`;
}

/** The SUMMING rack view. Why: the XTM (Ward-Beck XTM console) mounts one view for each rack. */
export class SummingView {
  /** True while a fader or knob is held: the rack is not drawn again. */
  private held = false;
  /** The client stamp of the last paint. */
  private stamp = -1;
  /** The time of the last POST of each control, milliseconds. */
  private last = new Map<string, number>();
  /** True after the first sub-group was set to the mix of the placement. */
  private seeded = false;

  /** `redraw`: the rack that holds the M473s draws them (the SUMMING EQ · COMP rack); without it, this view draws its own rack. */
  constructor(private element: HTMLElement, private redraw?: () => void) {}

  /** Connects the view to the TAP and the racks, and sets the event handlers. Why: the XTM calls it once. */
  build(): this {
    faders.onChange(() => this.render());
    faders.watch(this.element);
    racks.onChange(drawWhenShown(this.element, () => this.render()));
    racks.watch(this.element);
    onState((storageKey) => /^xtm\.(faders|summing|placement)|names/.test(storageKey), () => this.render()); // Only its own keys.
    this.render();
    this.element.addEventListener('change', (changeEvent) => {
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-sg-group]');
      if (select) faders.set({ group: +select.dataset.sgGroup!, flow: select.value });
      const slider = (changeEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (slider) this.send(slider, true);
    });
    this.element.addEventListener('input', (inputEvent) => {
      const slider = (inputEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (slider) this.send(slider, false);
    });
    this.element.addEventListener('pointerdown', (pointerEvent) => { if ((pointerEvent.target as HTMLElement).closest('input[data-mf]')) this.held = true; });
    for (const eventName of ['pointerup', 'pointercancel'] as const) window.addEventListener(eventName, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } }); // On release: build again only if a build was held back.
    this.element.addEventListener('dblclick', (doubleClick) => {
      const slider = (doubleClick.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!slider) return;
      // An auxiliary send: off, or unity (0 decibels) on control + click (src/modules/ctrl-reset.ts).
      const unity = (doubleClick as MouseEvent & { unity?: boolean }).unity;
      // a send: the other tap at the same level, or 0 decibels on Control + click
      slider.value = slider.dataset.mf!.startsWith('aux') ? String(unity ? (Math.sign(+slider.value) || 1) * sendPosition({ level_db: 0, pre: false }) : -+slider.value) : slider.dataset.mf!.startsWith('am') ? '0' : String(faderPosition(0));
      this.send(slider, true);
    });
    // a right click on the printed name of an auxiliary master: its PRE rule (before-fader-rule.ts); a click does the same
    this.element.addEventListener('contextmenu', (menuEvent) => {
      const name = (menuEvent.target as HTMLElement).closest<HTMLElement>('[data-am-rule]');
      if (!name || !faders.online) return;
      menuEvent.preventDefault();
      menuEvent.stopPropagation();
      openBeforeFaderRule(+name.dataset.amRule!, () => this.render());
    });
    this.element.addEventListener('click', (clickEvent) => {
      const ruleName = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-am-rule]');
      if (ruleName) { clickEvent.stopPropagation(); if (faders.online) openBeforeFaderRule(+ruleName.dataset.amRule!, () => this.render()); return; }
      const nameTape = (clickEvent.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nameTape) { clickEvent.stopPropagation(); editTape(nameTape, nameTape.dataset.amName ? auxiliaryNames : names, () => this.render(), 16); return; }
      const automation = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-automation]');
      if (automation) { clickEvent.stopPropagation(); chooseAutomation(automation); return; }
      const key = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const module = key?.closest<HTMLElement>('[data-mf-mod]');
      if (!key || !module) return;
      if (!faders.online) { if (key.dataset.mfKey === 'on') announce(`Group ${module.dataset.mfMod}: no change. ${NO_TAP_WHY}`); return; }
      const am = /^am(\d)$/.exec(key.dataset.mfKey!);
      if (am) { const master = faders.s.aux_masters[+am[1] - 1]; faders.set({ aux_master: +am[1], on: !(master?.on ?? true) }); this.render(); return; }
      const groupNumber = +module.dataset.mfMod!, keyName = key.dataset.mfKey!, group = faders.group(groupNumber);
      const auxiliaryOn = /^aon(\d)$/.exec(keyName);
      if (keyName === 'on' || keyName === 'm1' || keyName === 'm2') {
        const now = !group[keyName]; // set() changes g at once
        faders.set({ group: groupNumber, [keyName]: now });
        if (keyName === 'on') announce(`Group ${groupNumber} ${now ? 'on' : 'off'}`); // XTM#176: heard, not only seen
      } else if (keyName === 'ins') faders.set({ group: groupNumber, ins: !group.ins });
      else if (auxiliaryOn) faders.set({ group: groupNumber, aux: +auxiliaryOn[1], on: group.aux[+auxiliaryOn[1] - 1].on === false });
      this.render();
    });
    shownFrames(this.element, () => { this.paint(); this.paintMeters(); });
    return this;
  }

  /** A build was asked for while a fader was held. */
  private owed = false;

  /**
   * Moves the drawing of a fader or a knob at once, and sends the value about 15 times a second (and on release).
   *
   * Why: the control must move without delay, but the TAP must not get a POST for each pixel.
   */
  private send(slider: HTMLInputElement, now: boolean): void {
    const groupNumber = +slider.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, keyName = slider.dataset.mf!, value = keyName === 'lvl' ? faderDecibels(+slider.value) : +slider.value;
    const am = /^am(\d)$/.exec(keyName);
    if (am) {
      slider.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxiliaryRotation(value)}deg`);
      const id = `m479:${keyName}`, time = performance.now();
      if (!now && time - (this.last.get(id) ?? 0) < 66) return;
      this.last.set(id, time);
      faders.set({ aux_master: +am[1], level_db: value });
      return;
    }
    if (keyName === 'lvl') slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', slider.value);
    else paintSendKnob(slider, this.held);
    const id = `${groupNumber}:${keyName}`, time = performance.now();
    if (!now && time - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, time);
    const auxiliaryMatch = /^aux(\d)$/.exec(keyName);
    if (keyName === 'lvl') faders.set({ group: groupNumber, level_db: value });
    else if (auxiliaryMatch) faders.set({ group: groupNumber, aux: +auxiliaryMatch[1], ...sendOfPosition(+slider.value) });
  }

  /** Draws the rack again, except while a control is held or a tape is edited. Why: a change of shape needs new modules. */
  private render(): void {
    installPgDefinitions();
    if (!document.getElementById('sqvu-defs')) document.body.insertAdjacentHTML('beforeend', SQVU_DEFINITIONS);
    if (this.held || tapeBusy(this.element)) { this.owed = true; return; }
    this.owed = false;
    // Sub-group 1 starts on the mix of the placement (once, in this browser).
    if (!this.seeded && faders.online && faders.s.groups.length) {
      this.seeded = true;
      let done = false;
      try { done = !!localStorage.getItem('xtm.summing.seeded'); localStorage.setItem('xtm.summing.seeded', '1'); } catch { /* none */ }
      const mix = placement()?.mix;
      if (!done && mix && !faders.group(1).flow) faders.set({ group: 1, flow: mix });
    }
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    if (this.redraw) this.redraw();
    else patchRack(this.element, `<div class="wbs-bay mf-bay sg-bay">${Array.from({ length: GROUPS }, (_, groupIndex) => m473Html(groupIndex + 1)).join('')}${m479Html(4)}${m479Html(8)}</div>`);
    this.stamp = -1;
    this.meters.bind(this.element);
  }

  /** Records the stamp of the last state. The meters move in paintMeters. */
  private paint(): void {
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
  }

  /** The meter of each sub-group (strip-meter.ts: its own ballistics). */
  private meters = new StripMeters();
  /** Moves the meters of the sub-groups and the square VUs of the M479 in each frame. */
  private paintMeters(): void {
    this.meters.paint((groupKey) => (faders.online ? faders.s.groups.find((group) => group.group === +groupKey)?.dbfs ?? [] : null), (groupKey) => toneOf(faders.online ? faders.s.groups.find((group) => group.group === +groupKey) : null));
    // The square VUs of the M479, from the auxiliary bus of the TAP (−20 dBFS = 0 VU).
    this.element.querySelectorAll<HTMLElement>('[data-am-vu]').forEach((meter) => {
      const level = faders.online ? faders.s.buses.aux.dbfs[+meter.dataset.amVu!] ?? -120 : -120, needle = meter.querySelector('.ir-vusq-needle');
      if (needle) moveDial(needle, level + 20);
    });
  }
}
