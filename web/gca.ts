/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The GCA rack (SUMMING ▸ GCA): eight M470G GCA masters.
 *
 * Why: the user asked for it (user, 2026-12-13: "this is assigning it to a GCA.... there should be 8 GCA to start. it
 * then should assing to a new moguile that is in the Summing tab. the summing tab need s a new group called GCA. this
 * is GCA 1-8"). A GCA carries no audio: its fader is a gain on the fader of each strip assigned to it (the GCA key on
 * the M470F / M470R), in the mix of the TAP (Faders.WBSps.ca/rust Gca, /api/faders {gca}). Its post-fader sends follow;
 * its pre-fader sends do not.
 *
 * Each M470G, from the top: ON, the strips on it (lit numbers; push one to take it off), the P&G fader the full height,
 * its masking tape. Used by: src/app.ts (GcaView).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { PG_CAP, installPgDefs, pgCapAttr } from '../../src/modules/pg-fader';
import { shownFrames } from '../../src/modules/visible-loop';
import { maskingTape, tapeStore, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { onState } from '../../src/state/statebase';
import { faders, faderDecibels, faderPosition, faderMark } from './faders';
import { esc, pgPos, MF_SCALE, dB, chName } from './M470F';

/** The number of GCA masters (the TAP's GCAS). */
export const GCAS = 8;
/** The names of the GCAs on their tapes, kept in this browser (in the .WBS too). */
export const gcaNames = tapeStore('xtm.gca');
/** Gives the name of GCA `n`: its tape, or GCA n. */
export const gcaName = (n: number) => gcaNames.text[String(n)] || `GCA ${n}`;

/** Gives the HTML of the M470G of GCA n. */
export function m470gHtml(n: number): string {
  const g = faders.gca(n);
  const chs = g.strips.length
    ? g.strips.map((c) => `<button type="button" class="wbs-key gca-ch active" data-gca-off="${c}" title="${esc(`${chName(c)} is on ${gcaName(n)}: push to take it off`)}">${c}</button>`).join('')
    : '<span class="gca-none">NO CHANNELS</span>';
  return `<section class="wbs-mod mf-mod sg-mod gca-mod${faders.online ? '' : ' ir-idle'}" data-gca-mod="${n}" aria-label="${esc(`M470G GCA ${n}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M470G</span></div>
    <div class="mf-page gca-page">
      <div class="mf-foot-keys sg-top">
        <button type="button" class="wr-chon mf-on${g.on ? ' lit' : ''}" data-gca-key="on" aria-pressed="${g.on}" title="ON: off mutes every strip on this GCA"${faders.online ? '' : ' disabled'}><span>ON</span></button>
      </div>
      <div class="gca-chs" title="The strips on this GCA (the GCA key of each M470F / M470R)">${chs}</div>
      <div class="mf-fm gca-fm">
        <div class="pgf mf-pg"${pgCapAttr(gcaNames.col[String(n)])} style="--pos:${pgPos(g.level_db)}">${MF_SCALE}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
          <input type="range" class="pgf-range" data-gca="lvl" min="0" max="1" step="0.001" value="${pgPos(g.level_db).toFixed(3)}" aria-label="${esc(`GCA ${n} level`)}" title="${esc(`GCA ${n} ${faderMark(g.level_db)} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
      </div>
    </div>
    ${maskingTape(gcaNames, String(n), `GCA ${n}`, { cls: 'mf-name', attrs: ` data-gca-name="${n}"` })}
    <div class="wbs-mod-does">GCA ${n}</div>
  </section>`;
}

/** The GCA rack view. Why: the XTM mounts one view for each rack. */
export class GcaView {
  private held = false;
  private owed = false;
  private last = new Map<string, number>();
  constructor(private el: HTMLElement) {}

  build(): this {
    faders.onChange(() => this.render());
    faders.watch(this.el);
    onState((k) => /^xtm\.(faders|gca)|names/.test(k), () => this.render());
    this.render();
    this.el.addEventListener('input', (e) => { const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]'); if (r) this.send(r, false); });
    this.el.addEventListener('change', (e) => { const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]'); if (r) this.send(r, true); });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[data-gca]')) this.held = true; });
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } });
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-gca]');
      if (r) { r.value = String(faderPosition(0)); this.send(r, true); }
    });
    this.el.addEventListener('click', (e) => {
      const nm = (e.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nm) { e.stopPropagation(); editTape(nm, gcaNames, () => this.render(), 16); return; }
      const mod = (e.target as HTMLElement).closest<HTMLElement>('[data-gca-mod]');
      if (!mod || !faders.online) return;
      const n = +mod.dataset.gcaMod!;
      const off = (e.target as HTMLElement).closest<HTMLElement>('[data-gca-off]');
      if (off) { faders.set({ ch: +off.dataset.gcaOff!, gca: 0 }); this.render(); return; }
      if ((e.target as HTMLElement).closest('[data-gca-key="on"]')) { faders.set({ gca: n, on: !faders.gca(n).on }); this.render(); }
    });
    shownFrames(this.el, () => {});
    return this;
  }

  /** Moves the fader at once and sends approx. 15 times a second (and on release). */
  private send(r: HTMLInputElement, now: boolean): void {
    const n = +r.closest<HTMLElement>('[data-gca-mod]')!.dataset.gcaMod!;
    r.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', r.value);
    const t = performance.now();
    if (!now && t - (this.last.get(String(n)) ?? 0) < 66) return;
    this.last.set(String(n), t);
    faders.set({ gca: n, level_db: faderDecibels(+r.value) });
  }

  private render(): void {
    installPgDefs();
    if (this.held || tapeBusy(this.el)) { this.owed = true; return; }
    this.owed = false;
    patchRack(this.el, `<div class="wbs-bay mf-bay sg-bay gca-bay">${Array.from({ length: GCAS }, (_, i) => m470gHtml(i + 1)).join('')}</div>`);
  }
}
