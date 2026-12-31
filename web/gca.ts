/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The GCA (Group Control Amplifier) rack (SUMMING ▸ GCA): eight M470G GCA masters.
 *
 * Why: the user asked for it (user, 2026-12-13: "this is assigning it to a GCA.... there should be 8 GCA to start. it
 * then should assing to a new moguile that is in the Summing tab. the summing tab need s a new group called GCA. this
 * is GCA 1-8"). A GCA carries no audio: its fader is a gain on the fader of each strip assigned to it (the GCA key on
 * the M470F / M470R), in the mix of the TAP (SUB MODULE - Faders.WBSps.ca/rust Gca, /api/faders {gca}). Its post-fader sends follow;
 * its pre-fader sends do not.
 *
 * Each M470G, from the top: ON, the strips on it (lit numbers; push one to take it off), the P&G fader the full height,
 * its masking tape. Used by: src/app.ts (GcaView).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { PG_CAP, installPgDefinitions, pgCapAttribute } from '../../src/modules/pg-fader';
import { shownFrames } from '../../src/modules/visible-loop';
import { maskingTape, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { onState } from '../../src/state/statebase';
import { faders, faderDecibels, faderPosition, faderMark } from './faders';
import { faderCapPosition, FADER_SCALE, dB, chName } from './M470F';
import { escapeMarkup } from '../../src/core/escape-markup';
import { gcaNames, gcaName, gcaSpoken } from './group-names';
import { groupMark, groupMarkWords } from './group-state';

/** The number of GCA masters (the TAP's group control amplifiers). */
export const GROUP_CONTROL_AMPLIFIERS = 8;
export { gcaNames, gcaName } from './group-names';

/** Gives the HTML (HyperText Markup Language) of the M470G of GCA n. */
export function m470gHtml(amplifierNumber: number): string {
  const amplifier = faders.gca(amplifierNumber);
  const strips = amplifier.strips.length
    ? amplifier.strips.map((stripNumber) => {
      // the sign of each strip on its number (XTM #440): held while this master is shut, or its sum past an end of the range
      const strip = faders.ch(stripNumber), mark = groupMark(strip, amplifier), words = groupMarkWords(strip, amplifier, gcaSpoken(amplifierNumber));
      return `<button type="button" class="wbs-key gca-ch active"${mark === 'none' ? '' : ` data-group-mark="${mark}"`} data-gca-off="${escapeMarkup(stripNumber)}" title="${escapeMarkup(`${chName(stripNumber)} is on ${gcaName(amplifierNumber)}: push to take it off${words ? `. ${words}` : ''}`)}">${escapeMarkup(stripNumber)}</button>`;
    }).join('')
    : '<span class="gca-none">NO CHANNELS</span>';
  return `<section class="wbs-mod mf-mod sg-mod gca-mod${faders.online ? '' : ' ir-idle'}" data-gca-mod="${amplifierNumber}" aria-label="${escapeMarkup(`M470G GCA ${amplifierNumber}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M470G</span></div>
    <div class="mf-page gca-page">
      <div class="mf-foot-keys sg-top">
        <button type="button" class="wr-chon mf-on${amplifier.on ? ' lit' : ''}" data-gca-key="on" aria-pressed="${escapeMarkup(amplifier.on)}" title="ON: off mutes every strip on this GCA"${faders.online ? '' : ' disabled'}><span>ON</span></button>
      </div>
      <div class="gca-chs" title="The strips on this GCA (the GCA key of each M470F / M470R)">${strips}</div>
      <div class="mf-fm gca-fm">
        <div class="pgf mf-pg"${pgCapAttribute(gcaNames.colours[String(amplifierNumber)])} style="--pos:${faderCapPosition(amplifier.level_db)}">${FADER_SCALE}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
          <input type="range" class="pgf-range" data-gca="lvl" data-detents="${faderCapPosition(0).toFixed(3)}" min="0" max="1" step="0.001" value="${faderCapPosition(amplifier.level_db).toFixed(3)}" aria-label="${escapeMarkup(`GCA ${amplifierNumber} level`)}" title="${escapeMarkup(`GCA ${amplifierNumber} ${faderMark(amplifier.level_db)} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
      </div>
    </div>
    ${maskingTape(gcaNames, String(amplifierNumber), `GCA ${amplifierNumber}`, { className: 'mf-name', attributes: ` data-gca-name="${amplifierNumber}"` })}
    <div class="wbs-mod-does">GCA ${amplifierNumber}</div>
  </section>`;
}

/** The GCA rack view. Why: the XTM (Ward-Beck XTM console) mounts one view for each rack. */
export class GcaView {
  private held = false;
  private owed = false;
  private last = new Map<string, number>();
  constructor(private element: HTMLElement) {}

  build(): this {
    faders.onChange(() => this.render());
    faders.watch(this.element);
    onState((storageKey) => /^xtm\.(faders|gca)|names/.test(storageKey), () => this.render());
    this.render();
    this.element.addEventListener('input', (inputEvent) => { const slider = (inputEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]'); if (slider) this.send(slider, false); });
    this.element.addEventListener('change', (changeEvent) => { const slider = (changeEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]'); if (slider) this.send(slider, true); });
    this.element.addEventListener('pointerdown', (pointerEvent) => { if ((pointerEvent.target as HTMLElement).closest('input[data-gca]')) this.held = true; });
    for (const eventName of ['pointerup', 'pointercancel'] as const) window.addEventListener(eventName, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } });
    this.element.addEventListener('dblclick', (doubleClick) => {
      const slider = (doubleClick.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]');
      if (slider) { slider.value = String(faderPosition(0)); this.send(slider, true); }
    });
    this.element.addEventListener('click', (clickEvent) => {
      const nameTape = (clickEvent.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nameTape) { clickEvent.stopPropagation(); editTape(nameTape, gcaNames, () => this.render(), 16); return; }
      const module = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-gca-mod]');
      if (!module || !faders.online) return;
      const amplifierNumber = +module.dataset.gcaMod!;
      const off = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-gca-off]');
      if (off) { faders.set({ ch: +off.dataset.gcaOff!, gca: 0 }); this.render(); return; }
      if ((clickEvent.target as HTMLElement).closest('[data-gca-key="on"]')) { faders.set({ gca: amplifierNumber, on: !faders.gca(amplifierNumber).on }); this.render(); }
    });
    shownFrames(this.element, () => this.paint());
    return this;
  }

  /** Moves the fader at once and sends about 15 times a second (and on release). */
  private send(slider: HTMLInputElement, now: boolean): void {
    const amplifierNumber = +slider.closest<HTMLElement>('[data-gca-mod]')!.dataset.gcaMod!;
    slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', slider.value);
    const time = performance.now();
    if (!now && time - (this.last.get(String(amplifierNumber)) ?? 0) < 66) return;
    this.last.set(String(amplifierNumber), time);
    faders.set({ gca: amplifierNumber, level_db: faderDecibels(+slider.value) });
  }

  /**
   * Moves each cap to the level of the TAP in each frame while the rack shows, but not while a cap is in the hand.
   *
   * Why: a master moved in another window, by a recall or by automation stayed wrong here until something else changed
   * (XTM #440): the redraw test of faders.ts leaves the levels out, as it does for the strips.
   */
  private paint(): void {
    if (this.held) return;
    this.element.querySelectorAll<HTMLElement>('[data-gca-mod]').forEach((module) => {
      const fader = module.querySelector<HTMLElement>('.pgf'), slider = module.querySelector<HTMLInputElement>('input[data-gca]');
      const at = faderCapPosition(faders.gca(+module.dataset.gcaMod!).level_db).toFixed(3);
      if (!fader || fader.style.getPropertyValue('--pos') === at) return;
      fader.style.setProperty('--pos', at);
      if (slider) slider.value = at;
    });
  }

  private render(): void {
    installPgDefinitions();
    if (this.held || tapeBusy(this.element)) { this.owed = true; return; }
    this.owed = false;
    patchRack(this.element, `<div class="wbs-bay mf-bay sg-bay gca-bay">${Array.from({ length: GROUP_CONTROL_AMPLIFIERS }, (_, amplifierIndex) => m470gHtml(amplifierIndex + 1)).join('')}</div>`);
  }
}
