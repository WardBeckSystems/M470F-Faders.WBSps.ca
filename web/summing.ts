/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The SUMMING tab (MIX): eight M473 sub-group modules and the M479 AUX masters.
 *
 * Why: the user asked for it (user, 2026-12-09: "there is also a need for a summing tab. this means there is M473
 * module needed", "this is a sub group module summing point", "busses can be however big into a sub group", "it can
 * route to the masters and auxes"). The TAP does the sums (Faders.WBSps.ca/rust, /api/faders {group}).
 *
 * Each M473 n takes SUB n of the console directly, in the mix of the TAP (user, 2026-12-09: "the M473 should be
 * getting their inputs from the console busses", "as direct as possible": never out to the network and back). From the
 * top to the foot:
 * - INSERT and ON (the INPUTS router patches the return, INS SG n).
 * - The red selector: SUB n only, or a flow of any width added beside it (the mix of the placement, a PRE-MIX bus …;
 *   never an output of the rack).
 * - M1 · M2 onto the masters (folded to stereo: 4.0 and 5.1 by the ITU fold).
 * - The four AUX sends, as on the M470R (ON, PRE / PST, level; from its mono sum).
 * - The P&G fader with one meter bar for each channel.
 * - Its masking tape.
 *
 * Sub-group 1 starts on the mix of the placement. Used by: src/app.ts (SummingView).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { ELMA_KNOB, ELMA_GAIN } from '../../src/modules/elma-knob';
import { StripMeters, stripBars, stripVu } from './strip-meter';
import { PG_CAP, installPgDefs, pgCapAttr } from '../../src/modules/pg-fader';
import { squareVuSvg, moveDial, SQVU_DEFS } from '../../src/modules/square-vu';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { maskingTape, tapeStore, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { placement } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { faders, GROUPS, FADER_OFF, AUXILIARY_OFF, AUXILIARY_MAXIMUM, faderDecibels, faderPosition, faderMark, type Group } from './faders';
import { lostSource } from './lost-source';
import { esc, pgPos, auxRot, MF_SCALE, key, wink, winkKey, winkRow, dB, insKey, insRx, auxSilk, NO_TAP_WHY } from './M470F';
import { announce } from '../../src/app/announce';

/** The names of the sub-groups on their tapes, kept in this browser. */
const names = tapeStore('xtm.summing');
/** The AUX tapes of the M479 (user, 2026-12-10: "masking tape below the aux silk"). */
const auxNames = tapeStore('xtm.summing.aux');

/** Tells if `id` is an output of the rack. Why: the selector never offers one (a loop; SUB n is already wired in directly). */

/** Gives the red input selector of sub-group `g`: SUB n only, or a flow added beside it. */
function pick(g: Group): string {
  const { attr, opts } = flowOptions('summing', () => false, g.flow); // every flow: the POOL MANAGER bars feedback
  const lost = lostSource(g.flow, g.label, 4);
  return `<select class="ir-rx-pick mf-pick"${attr} data-sg-group="${g.group}" data-dm-cols="4" data-dm-rows="2" aria-label="${esc(`SUB GROUP ${g.group}: SUB ${g.group} direct, plus a flow`)}" title="${esc(!faders.online ? 'Start the Ward-Beck Audio Tap: it does the summing' : lost.title || `SUB ${g.group} comes in directly; pick a flow to sum in beside it`)}"${faders.online ? '' : ' disabled'}><option value="">${faders.online ? `SUB ${g.group}` : 'no TAP'}</option>${lost.option}${opts}</select>`;
}

/** Gives the meter of the bus beside the fader (user, 2026-12-09: "these meter should be the ams81 ones"): one micro
 *  POD-22 bar for each channel, or the vertical VU in the .ca themes (strip-meter.ts). */
const meterOf = (g: Group, title: string) => stripBars(g.channels, 'mf-bars sg-bars sg-p22', title) + stripVu();

/** Gives the HTML of the M473 of sub-group n. Why: SummingView draws the rack from these modules. */
export function m473Html(n: number): string {
  const g = faders.group(n);
  const aux = g.aux.map((a, i) => `<div class="mf-aux">
      ${winkKey(`data-mf-key="aon${i + 1}"`, a.on !== false, 'green', 'ON', `AUX ${i + 1} ON`)}
      ${winkKey(`data-mf-key="pre${i + 1}"`, a.pre, 'amber', a.pre ? 'PRE' : 'PST', `AUX ${i + 1}: PRE (lit) before the fader, PST after it`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="aux${i + 1}" min="${AUXILIARY_OFF}" max="${AUXILIARY_MAXIMUM}" step="0.5" value="${a.level_db}" aria-label="${esc(`AUX ${i + 1} send`)}" title="${esc(`AUX ${i + 1} ${dB(a.level_db, AUXILIARY_OFF)}`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">${i + 1}</span>
    </div>`).reverse().join('');
  const width = g.channels ? `${g.channels} CH` : '';
  const rx = insRx('sg', n, g); // Its INSERT return in the bottom screw.
  return `<section class="wbs-mod mf-mod sg-mod${faders.online ? '' : ' ir-idle'}${rx.className}" data-mf-mod="${n}" aria-label="${esc(`M473 sub group ${n}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M473</span></div>
    <div class="mf-page sg-page">
      <!-- INSERT and CH ON above the screen, the AUXes on the right above the meter, the fader the full height, the meter
           and the tape at the foot (user, 2026-12-10: "i would like the fader larger here. aux move to the right above the
           meter. meter and masking downward... ch on and insert above the dot matrix screen") -->
      <!-- 2026-12-14: the screen 4 wide so the AUXes move up beside it, CH ON just above the fader (user: "this could be
           compacted to 4 wide as well so the aux knobs cab more up", "the CH on button should be above the fader") -->
      <div class="mf-auxes sg-auxes"><span class="sg-aux-hd">AUX</span>${aux}</div>
      <!-- 2026-12-19: CH ON top left, INSERT beside it (user: "the ch on button needs to be top left and insert moves over") -->
      <div class="mf-foot-keys sg-top">
        <div class="sg-on"><button type="button" class="wr-chon mf-on${g.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${g.on}" aria-label="ON, group ${n}" title="${faders.online ? `ON: group ${n} on or off` : NO_TAP_WHY}"${faders.online ? '' : ' aria-disabled="true"'}><span>ON</span></button></div>
        ${insKey(g, `INS SG ${n}`)}
      </div>
      ${pick(g)}
      <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', g.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', g.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
      <div class="mf-fm sg-fm" data-strip-meter="${n}">
        <div class="pgf mf-pg"${pgCapAttr(names.col[String(n)])} style="--pos:${pgPos(g.level_db)}">${MF_SCALE}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
          <input type="range" class="pgf-range" data-mf="lvl" min="0" max="1" step="0.001" value="${pgPos(g.level_db).toFixed(3)}" aria-label="${esc(`group ${n} level`)}" title="${esc(`Level ${faderMark(g.level_db)} (bottom = off; Ctrl + click or double-click: −15, unity)`)}"${faders.online ? '' : ' disabled'}></div>
        ${meterOf(g, esc(width))}
      </div>
    </div>
    ${maskingTape(names, String(n), g.label ? g.label.toUpperCase().slice(0, 12) : `GROUP ${n}`, { cls: 'mf-name', attrs: ` data-sg-name="${n}"` })}
    <div class="wbs-mod-does">SUB GROUP</div>
    ${rx.html}
  </section>`;
}

/**
 * Gives the HTML of the M479 (user, 2026-12-09: "aux 1234 need an M479 aux summing module"): AUX 4 … 1, each with a
 * square VU above its ON and LEVEL, the printed name, then a masking tape for its name (user, 2026-12-10: "above the
 * channel knobs should be square vu meters. and masking tape below the aux silk").
 *
 * Why: the AUX masters are after the sum (TAP: Faders.WBSps.ca/rust, /api/faders {aux_master}).
 */
/** `top`: the highest AUX of the module, AUX top … top − 3 from the top down: two M479s hold the eight (user, 2026-12-17: "8 auxiliaries"). */
export function m479Html(top = 4): string {
  const rows = [top, top - 1, top - 2, top - 3].map((n) => {
    const a = faders.s.aux_masters[n - 1] ?? { level_db: 0, on: true };
    return `<div class="sg-auxm">
      <div class="sg-auxvu" data-am-vu="${n - 1}">${squareVuSvg(undefined, 'crop')}</div>
      ${winkKey(`data-mf-key="am${n}"`, a.on, 'green', 'ON', `AUX ${n} ON`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${auxSilk(true)}${ELMA_GAIN}
        <input type="range" class="wr-mix-pan" data-mf="am${n}" min="${AUXILIARY_OFF}" max="${AUXILIARY_MAXIMUM}" step="0.5" value="${a.level_db}" aria-label="${esc(`AUX ${n} master`)}" title="${esc(`AUX ${n} ${dB(a.level_db, AUXILIARY_OFF)} (double-click: 0 dB)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">AUX ${n}</span>
      ${maskingTape(auxNames, String(n), '', { cls: 'mf-name sg-auxtape', attrs: ` data-am-name="${n}"` })}
    </div>`;
  }).join('');
  return `<section class="wbs-mod mf-mod sg-mod sg-m479${faders.online ? '' : ' ir-idle'}" data-mf-mod="m479${top > 4 ? '.2' : ''}" aria-label="M479 aux summing ${top - 3}-${top}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M479</span></div>
    <div class="mf-page sg-auxms">${rows}</div>
    <div class="wbs-mod-does">AUX ${top - 3}-${top}</div>
  </section>`;
}

/** The SUMMING rack view. Why: the XTM mounts one view for each rack. */
export class SummingView {
  /** True while a fader or knob is held: the rack is not drawn again. */
  private held = false;
  /** The client stamp of the last paint. */
  private stamp = -1;
  /** The time of the last POST of each control, ms. */
  private last = new Map<string, number>();
  /** True after the first sub-group was set to the mix of the placement. */
  private seeded = false;

  constructor(private el: HTMLElement) {}

  /** Connects the view to the TAP and the racks, and sets the event handlers. Why: the XTM calls it once. */
  build(): this {
    faders.onChange(() => this.render());
    faders.watch(this.el);
    racks.onChange(drawWhenShown(this.el, () => this.render()));
    racks.watch(this.el);
    onState((k) => /^xtm\.(faders|summing|placement)|names/.test(k), () => this.render()); // Only its own keys.
    this.render();
    this.el.addEventListener('change', (e) => {
      const t = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-sg-group]');
      if (t) faders.set({ group: +t.dataset.sgGroup!, flow: t.value });
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, true);
    });
    this.el.addEventListener('input', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, false);
    });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[data-mf]')) this.held = true; });
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } }); // On release: build again only if a build was held back.
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!r) return;
      // An AUX send: off, or unity (0 dB) on CTRL + click (src/modules/ctrl-reset.ts).
      r.value = r.dataset.mf!.startsWith('aux') ? ((e as MouseEvent & { unity?: boolean }).unity ? '0' : '-60') : r.dataset.mf!.startsWith('am') ? '0' : String(faderPosition(0));
      this.send(r, true);
    });
    this.el.addEventListener('click', (e) => {
      const nm = (e.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nm) { e.stopPropagation(); editTape(nm, nm.dataset.amName ? auxNames : names, () => this.render(), 16); return; }
      const b = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const mod = b?.closest<HTMLElement>('[data-mf-mod]');
      if (!b || !mod) return;
      if (!faders.online) { if (b.dataset.mfKey === 'on') announce(`Group ${mod.dataset.mfMod}: no change. ${NO_TAP_WHY}`); return; }
      const am = /^am(\d)$/.exec(b.dataset.mfKey!);
      if (am) { const a = faders.s.aux_masters[+am[1] - 1]; faders.set({ aux_master: +am[1], on: !(a?.on ?? true) }); this.render(); return; }
      const n = +mod.dataset.mfMod!, k = b.dataset.mfKey!, g = faders.group(n);
      const pre = /^pre(\d)$/.exec(k), aon = /^aon(\d)$/.exec(k);
      if (k === 'on' || k === 'm1' || k === 'm2') {
        const now = !g[k]; // set() changes g at once
        faders.set({ group: n, [k]: now });
        if (k === 'on') announce(`Group ${n} ${now ? 'on' : 'off'}`); // XTM#176: heard, not only seen
      } else if (k === 'ins') faders.set({ group: n, ins: !g.ins });
      else if (aon) faders.set({ group: n, aux: +aon[1], on: g.aux[+aon[1] - 1].on === false });
      else if (pre) faders.set({ group: n, aux: +pre[1], pre: !g.aux[+pre[1] - 1].pre });
      this.render();
    });
    shownFrames(this.el, () => { this.paint(); this.paintMeters(); });
    return this;
  }

  /** A build was asked for while a fader was held. */
  private owed = false;

  /**
   * Moves the drawing of a fader or a knob at once, and sends the value approx. 15 times a second (and on release).
   *
   * Why: the control must move without delay, but the TAP must not get a POST for each pixel.
   */
  private send(r: HTMLInputElement, now: boolean): void {
    const n = +r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, k = r.dataset.mf!, v = k === 'lvl' ? faderDecibels(+r.value) : +r.value;
    const am = /^am(\d)$/.exec(k);
    if (am) {
      r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxRot(v)}deg`);
      const id = `m479:${k}`, t = performance.now();
      if (!now && t - (this.last.get(id) ?? 0) < 66) return;
      this.last.set(id, t);
      faders.set({ aux_master: +am[1], level_db: v });
      return;
    }
    if (k === 'lvl') r.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', r.value);
    else r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxRot(v)}deg`);
    const id = `${n}:${k}`, t = performance.now();
    if (!now && t - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, t);
    const aux = /^aux(\d)$/.exec(k);
    if (k === 'lvl') faders.set({ group: n, level_db: v });
    else if (aux) faders.set({ group: n, aux: +aux[1], level_db: v });
  }

  /** Draws the rack again, except while a control is held or a tape is edited. Why: a change of shape needs new modules. */
  private render(): void {
    installPgDefs();
    if (!document.getElementById('sqvu-defs')) document.body.insertAdjacentHTML('beforeend', SQVU_DEFS);
    if (this.held || tapeBusy(this.el)) { this.owed = true; return; }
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
    patchRack(this.el, `<div class="wbs-bay mf-bay sg-bay">${Array.from({ length: GROUPS }, (_, i) => m473Html(i + 1)).join('')}${m479Html(4)}${m479Html(8)}</div>`);
    this.stamp = -1;
    this.meters.bind(this.el);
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
    this.meters.paint((k) => (faders.online ? faders.s.groups.find((x) => x.group === +k)?.dbfs ?? [] : null));
    // The square VUs of the M479, from the aux bus of the TAP (−20 dBFS = 0 VU).
    this.el.querySelectorAll<HTMLElement>('[data-am-vu]').forEach((v) => {
      const d = faders.online ? faders.s.buses.aux.dbfs[+v.dataset.amVu!] ?? -120 : -120, n = v.querySelector('.ir-vusq-needle');
      if (n) moveDial(n, d + 20);
    });
  }
}
