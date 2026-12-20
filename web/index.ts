/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CONSOLE: 128 M470F fader modules (M470F.ts) in sixteen racks of eight (25-128 are not placed: the
 * user's own; a bank's strips are built only when its tab first shows, drawShown). Each module has two pages, FADER and ROUTE. Each FADERS rack ends with a CHANNELS module (Channels.WBSps.ca)
 * that banks the console.
 *
 * Why: the user asked for a rack of faders (user, 2026-12-06: "a rack of faders from the AMS81"). This file draws the
 * racks, handles the clicks and the drags, and paints the faders and meters. faders.ts is the TAP client
 * (Faders.WBSps.ca/rust → /api/faders). Without the TAP, the rack is dim.
 *
 * Used by: src/app.ts (FadersView, for the FADERS and FADER ROUTE racks).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { InsertRack } from '../../src/modules/insert-rack';
import { CONSOLE_EQUALISER_FACES } from './console-inserts';
import { StripMeters } from './strip-meter';
import { racks } from '../../src/audio/engine/racks';
import { shownFrames, isShown, onShown } from '../../src/modules/visible-loop';
import { faders, CHANNELS, SUBS, faderDecibels, faderPosition, FADER_OFF } from './faders';

import { pushRot } from '../../src/modules/elma-knob';
import { announce } from '../../src/app/announce';
import { m470fHtml, NO_TAP_WHY, setAuxiliaryPage, auxiliaryRotation, sensitivityRotation, names, levelOf, faderCapPosition, depthOf, panOf, pushOf, pullOf, placed, placedLive, tapeStack, setTapeStack, stackSource } from './M470F';
import { placement, placementLive, onPlacement, type PlaceLink } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { installPgDefs } from '../../src/modules/pg-fader';
import { editTape, tapeBusy } from '../../src/modules/masking-tape';
import { micExtra, loadMics, anyMic } from './mic-panel';
import { boardSource, openBoardOf } from '../../src/modules/board-parts';
import { channelsHtml, channelsClick, consoleViews, bankOf, BANK, banksPerRow } from '../../src/modules/channels-bank';
import { m526Html } from '../../Status.WBSps.ca/web/m526';
import { m524aHtml, wireM524a } from '../../Status.WBSps.ca/web/m524a';

/**
 * Gives the empty panel of a module: its own opening tag (classes, data-mf-mod, the rack break, the label), no inside.
 *
 * Why: the rack places and sizes a module by its tag (src/app/rack-ratio.ts reads its classes and --rack-units), so
 * the panel takes the same place and the same tab as the module that will replace it (XTM.WBSps.ca#39).
 */
function shellOf(mod: string): string {
  const open = mod.slice(0, mod.indexOf('>') + 1);
  return `${open.replace(/^<section /, '<section data-mf-shell ')}</section>`;
}

/** The localStorage key of the flipped strips: { faders: [n …], fadersroute: [n …] }. */
const FLIP_KEY = 'xtm.faders.flip';
/** Reads the flipped strips of a rack. Why: a strip turned to its other face stays turned after a reload and in a .WBS. */
function flipLoad(rack: string): Set<number> {
  try {
    const v = (JSON.parse(localStorage.getItem(FLIP_KEY) || '{}') ?? {})[rack];
    return new Set(Array.isArray(v) ? v.filter((n): n is number => Number.isInteger(n) && n >= 1 && n <= CHANNELS) : []);
  } catch { return new Set(); }
}
/** Writes the flipped strips of a rack (none: the rack's entry goes). Why: flipLoad reads them back. */
function flipSave(rack: string, set: Set<number>): void {
  try {
    const all = JSON.parse(localStorage.getItem(FLIP_KEY) || '{}') ?? {};
    if (set.size) all[rack] = [...set].sort((a, b) => a - b); else delete all[rack];
    if (Object.keys(all).length) localStorage.setItem(FLIP_KEY, JSON.stringify(all)); else localStorage.removeItem(FLIP_KEY);
  } catch { /* private window */ }
}

/** The FADERS or FADER ROUTE rack view. Why: the XTM mounts one view for each rack. */
export class FadersView {
  /** The channels turned to the other face (M470F in the ROUTE rack, M470R in the FADERS rack), kept (flipLoad). */
  private route = new Set<number>();
  private held = false;      // A fader or knob is in the hand: do not draw over it.
  /** The client stamp of the last paint. */
  private stamp = -1;
  private last = new Map<string, number>(); // The time of the last send of each control (approx. 15 a second).
  /** `routeRack`: the FADERS ROUTE rack, with each M470F on its ROUTE page (user, 2026-12-06: "When the faders are on
   *  the bottom the routing should open up top", "and visa versa"). */
  /** The channels turned to their EQ face, in this rack only (user, 2026-12-13: "pushing these eq buttons should only
   *  flip the eq of the module being pushed"), kept as the flips are (flipLoad, '<rack>eq'). */
  private eq = new Set<number>();
  constructor(private el: HTMLElement, private routeRack = false) { this.route = flipLoad(this.rackKey); this.eq = flipLoad(`${this.rackKey}eq`); }
  /** The name of this rack in the kept flips ('faders' or 'fadersroute'). */
  private get rackKey(): string { return this.routeRack ? 'fadersroute' : 'faders'; }

  /** Connects the view to the TAP, the racks and the placement, and sets the event handlers. Why: the XTM calls it once. */
  build(): this {
    // the rack's width in modules (rack-ratio.ts): as many banks a row as it holds, built again when that changes
    const across = (n: number) => { const per = banksPerRow(n); if (per !== this.per) { this.per = per; this.render(); } };
    document.addEventListener('rack-across', (e) => { if ((e.target as Element).contains(this.el)) across(+((e as CustomEvent).detail?.n ?? 10)); });
    const was = this.el.closest<HTMLElement>('[data-rack-across]')?.dataset.rackAcross;
    if (was) this.per = banksPerRow(+was);
    faders.onChange(() => this.renderSoon());
    faders.watch(this.el);
    racks.onChange(() => this.renderSoon());
    racks.watch(this.el);
    // Channel n is position n of the placement: its name and level. The placement is polled while the faders show.
    this.follow();
    onPlacement(() => this.follow());
    // A name or a tape changed in another window (the statebase). Only the keys of the faders, of the placement and the
    // names (user, 2026-12-10: "when i let go of a fader things get slow": each statebase change built all the strips again).
    onState((k) => /^xtm\.(faders|placement)|names/.test(k), () => this.renderSoon());
    this.render();
    // The circuit board of a strip (hold its model number; src/modules/module-board.ts): its channel is its copy, and the
    // M470R has its microphone on it. #mix/mxl/m470r.3 opens it again.
    boardSource({
      root: this.el,
      of: (mod) => {
        const n = +(mod.dataset.mfMod ?? 0), route = mod.classList.contains('mf-route');
        return n ? { id: `${route ? 'm470r' : 'm470f'}${n > 1 ? `.${n}` : ''}`, model: route ? 'M470R' : 'M470F', copy: n, open: async () => ({ ...(route ? micExtra(n) : { parts: () => ({}) }), stages: ['SENS', 'EQ', 'COMP', 'INSERT', '*'], levels: () => this.boardLevels(n) }) } : null;
      },
      find: (id) => {
        const m = /^m470([rf])(?:\.(\d+))?$/.exec(id);
        return m ? this.el.querySelector<HTMLElement>(`${m[1] === 'r' ? '.mf-route' : '.mf-mod:not(.mf-route)'}[data-mf-mod="${m[2] ?? 1}"]`) : null;
      },
    });
    this.el.addEventListener('change', (e) => {
      const t = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-mf-ch]');
      if (t) faders.set({ ch: +t.dataset.mfCh!, flow: t.value });
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, true);
    });
    this.el.addEventListener('input', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, false);
    });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[data-mf]')) this.held = true; });
    // On release: build again only if a build was held back while the fader moved (render() returned early).
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } });
    // A rack that is not on the screen is drawn again once when it shows, not at each change while it is hidden.
    onShown(this.el, (on) => { if (on && this.owed) this.render(); });
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!r) return;
      // The fader to unity, its −15 mark; PAN, PUSH, PICK to the centre. An AUX send: off, or unity (0 dB) on CTRL + click (src/modules/ctrl-reset.ts).
      r.value = r.dataset.mf!.startsWith('aux') ? ((e as MouseEvent & { unity?: boolean }).unity ? '0' : '-60') : r.dataset.mf === 'lvl' ? String(faderPosition(0)) : '0';
      this.send(r, true);
    });
    // ROUTER / FADER on a strip turned to its EQ: back to that face, this strip only (before the EQ face's own handler).
    this.el.addEventListener('click', (e) => {
      const k = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-eq] [data-ceq-to]');
      if (!k) return;
      e.stopPropagation();
      const n = +k.dataset.ceqCh!, route = k.dataset.ceqTo === 'fadersroute';
      this.eq.delete(n);
      flipSave(`${this.rackKey}eq`, this.eq);
      if (route !== (this.routeRack !== this.route.has(n))) { if (!this.route.delete(n)) this.route.add(n); flipSave(this.rackKey, this.route); }
      this.render();
    }, true);
    this.el.addEventListener('click', (e) => {
      // CHANNELS: the console to another bank. On the FADER ROUTE rack, ROUTE / EQ / FADER turn the rack.
      if (channelsClick(e, this.routeRack ? 'fadersroute' : 'faders')) return;
      const nm = (e.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nm) {
        e.stopPropagation();
        const ch = +(nm.dataset.mfName ?? 0);
        editTape(nm, names, () => this.render(), 16, ch && tapeStack(ch).length ? () => { setTapeStack(ch, []); } : undefined);
        return;
      }
      // A strip of an old tape: back to that source (its tape comes back to the top: stackSource).
      const back = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-back]');
      if (back) { e.stopPropagation(); if (faders.online) faders.set({ ch: +back.dataset.mfBack!, flow: back.dataset.mfBackFlow ?? '' }); return; }
      // AUX 1-4 / 5-8 on every strip
      const ap = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-auxpage]');
      if (ap) { e.stopPropagation(); setAuxiliaryPage(+ap.dataset.mfAuxpage!); this.render(); return; }
      const b = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const mod = b?.closest<HTMLElement>('[data-mf-mod]');
      if (!b || !mod) return;
      const n = +mod.dataset.mfMod!, k = b.dataset.mfKey!, c = faders.ch(n);
      if (k === 'mic') { openBoardOf(mod); return; } // TRANSDUCER: the microphone, on the circuit board.
      if (k === 'gcas') { window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.rackKey, to: 'gca', page: 0 } })); return; }
      if (k === 'gca') { if (faders.online) faders.set({ ch: n, gca: ((c.gca ?? 0) + 1) % 9 }); this.render(); return; }
      if (k === 'eq' && CONSOLE_EQUALISER_FACES[n - 1]) {
        // Only this strip turns to its EQ (its CONSOLE EQ module, the same copy as the CONSOLE EQ rack); its ROUTER /
        // FADER keys turn it back (below).
        this.eq.add(n);
        flipSave(`${this.rackKey}eq`, this.eq);
        this.render();
        return;
      }
      if (k === 'eq') {
        window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.routeRack ? 'fadersroute' : 'faders', to: 'consoleeq', page: Math.floor((n - 1) / 8) } }));
        return;
      }
      if (k === 'page') {
        // Only that channel turns over (user, 2026-12-09: "when a fader or router is push only that channel should show
        // up as a router the whole pannel should not change"). This is in each rack; the other rack does not open or close.
        // Kept per channel and per rack (user, 2026-12-13: a toggle that swaps one module between its router face and
        // its fader face, in either direction): localStorage, so it is in the whole-console .WBS too (config-whole.ts
        // takes every key). Only the face turns: no audio state changes.
        if (!this.route.delete(n)) this.route.add(n);
        flipSave(this.rackKey, this.route);
        this.render();
        return;
      }
      if (!faders.online) { if (k === 'on') announce(`Channel ${n}: no change. ${NO_TAP_WHY}`); return; }
      // A wink key winks when it is pushed, through the draws that follow (render).
      if (b.classList.contains('mf-wink')) this.winked = { n, k, at: performance.now() };
      const sub = /^sub(\d)$/.exec(k), pre = /^pre(\d)$/.exec(k), aon = /^aon(\d)$/.exec(k);
      if (k === 'on' || k === 'm1' || k === 'm2') {
        const now = !c[k]; // set() changes c at once
        faders.set({ ch: n, [k]: now });
        if (k === 'on') announce(`Channel ${n} ${now ? 'on' : 'off'}`); // XTM#176: heard, not only seen
      } else if (k === 'solo') faders.set({ ch: n, solo: !c.solo });
      else if (k === 'ins') faders.set({ ch: n, ins: !c.ins });
      else if (sub) { const subs = Array.from({ length: SUBS }, (_, i) => !!c.subs[i]); subs[+sub[1] - 1] = !subs[+sub[1] - 1]; faders.set({ ch: n, subs }); }
      else if (aon) faders.set({ ch: n, aux: +aon[1], on: c.aux[+aon[1] - 1].on === false });
      else if (pre) faders.set({ ch: n, aux: +pre[1], pre: !c.aux[+pre[1] - 1].pre });
      this.render();
    });
    shownFrames(this.el, () => this.paint());
    return this;
  }

  /**
   * Moves the drawing of a fader or a knob at once, and sends the value approx. 15 times a second (and on release). A
   * placed channel also moves its position on the placement.
   *
   * Why: the control must move without delay, but the TAP must not get a POST for each pixel.
   */
  private send(r: HTMLInputElement, now: boolean): void {
    // The range of the fader is the position of the cap (0 … 1). The level comes from the P&G taper (faders.ts faderDb).
    const n = +r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, k = r.dataset.mf!, v = k === 'lvl' ? faderDecibels(+r.value) : +r.value;
    if (k === 'lvl') r.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', r.value);
    else if (k === 'push' || k === 'pull') r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${pushRot(v)}deg`);
    else if (k === 'pan') r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${v * 135}deg`);
    else r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${k === 'sens' ? sensitivityRotation(v) : auxiliaryRotation(v)}deg`);
    const id = `${n}:${k}`, t = performance.now();
    if (!now && t - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, t);
    const aux = /^aux(\d)$/.exec(k);
    if (k === 'lvl') {
      faders.set({ ch: n, level_db: v });
      placed(n)?.setLevel(n, v <= FADER_OFF ? -60 : v);
    }
    else if (k === 'pan' || k === 'push') {
      faders.set({ ch: n, [k]: v });
      // Position n of the placement moves with them (x, its depth).
      const p = placed(n);
      if (p) { const [x, y] = p.xy(n); p.setXY(n, k === 'pan' ? v : x, k === 'push' ? depthOf(v)! : y); }
    } else if (k === 'pull') { faders.set({ ch: n, pull: v }); placedLive(n)?.setZ?.(n, -v); }
    else if (aux) faders.set({ ch: n, aux: +aux[1], level_db: v });
    else if (k === 'sens') faders.set({ ch: n, sens_db: v });
  }

  /** The placement that the rack follows. */
  private followed: PlaceLink | null = null;
  /** Stops the poll of the followed placement. */
  private unwatch: (() => void) | null = null;
  /** Follows the placement on the map: it is polled while this rack shows, and the rack is drawn again at a change (names). */
  private follow(): void {
    const p = placement();
    if (p !== this.followed) {
      this.unwatch?.();
      this.followed = p;
      this.unwatch = p?.watch(this.el) ?? null;
    }
    this.renderSoon();
  }
  /** The frame request of the next build (0: none). */
  private soon = 0;
  /** Builds once in the next frame, for all requests (a placement change made three: its pick, its poll, the statebase). */
  private renderSoon(): void { if (!this.soon) this.soon = requestAnimationFrame(() => { this.soon = 0; this.render(); }); }

  /** The level after the fader of channel n, and the buses that it feeds. Why: the face has them, so its circuit board asks the Tap for the input only. */
  private boardLevels(n: number): { online: boolean; out: number[] | null; from: string; to: string } {
    const c = faders.ch(n), to = [c.m1 && 'M1', c.m2 && 'M2', ...c.subs.map((s, i) => s && `SUB ${i + 1}`)].filter(Boolean).join(' ');
    return { online: faders.online, out: c.flow ? c.dbfs : null, from: '', to: to || 'NO BUS' };
  }

  /**
   * Draws the rack. It holds back while a control is in the hand, a tape is
   * edited, or the rack is hidden.
   *
   * Why: a change of shape needs new modules. Only the changed modules are drawn again (src/modules/rack-patch.ts).
   */
  /** Fills each new EQ stand-in with the strip's CONSOLE EQ module (an InsertRack of one, in the host's rack). */
  private eqMount(): void {
    this.el.querySelectorAll<HTMLElement>('.mf-eq-slot[data-mf-eq]:not([data-mf-eq-up])').forEach((h) => {
      const n = +h.dataset.mfEq!, f = CONSOLE_EQUALISER_FACES[n - 1];
      if (!f) return;
      h.dataset.mfEqUp = '1';
      new InsertRack(h, [{ ...f, rackBreak: false, after: undefined }], 'CEQ', { seen: this.el }).build();
    });
    this.eqFit();
  }
  /** The strips' height, seen: each EQ in a strip's place is fitted to it (below). */
  private eqSeen: ResizeObserver | null = null;
  /**
   * Gives each EQ standing in a strip's place the strips' zoom, so it is their height and one strip wide.
   *
   * Why: the CONSOLE EQ module drawn at its own size stood taller than its row in every look (user, 2026-12-19: "weird
   * eq height"); a module's top and bottom are always seen (modules fit the height).
   */
  private eqFit(): void {
    const fit = (): void => {
      const eqs = Array.from(this.el.querySelectorAll<HTMLElement>('.mf-eq-slot .ir-slot > .wbs-mod'));
      if (!eqs.length) return;
      // the zoom the bucket gives its strips (src/app/rack-ratio.ts sets it on each .ir-slot strip, not on the EQ inside
      // its own slot): a strip that is seen
      const strip = Array.from(this.el.querySelectorAll<HTMLElement>('.mf-mod')).find((x) => x.offsetHeight > 0);
      const z = strip ? getComputedStyle(strip).zoom : '';
      eqs.forEach((m) => { if (m.style.zoom !== z) m.style.zoom = z && z !== '1' ? z : ''; });
    };
    fit();
    if (!this.eqSeen) {
      // the module comes a moment later (its face loads lazily), and the strips change height with the window
      let owed = false;
      const soon = (): void => { if (owed) return; owed = true; requestAnimationFrame(() => { owed = false; fit(); }); };
      this.eqSeen = new ResizeObserver(soon);
      this.eqSeen.observe(this.el);
      new MutationObserver(soon).observe(this.el, { childList: true, subtree: true });
    }
  }
  private render(): void {
    installPgDefs();
    if (anyMic()) loadMics(() => this.render()); // The mic sketches of the scribble strips (once: loadMics keeps it).
    if (this.held || tapeBusy(this.el)) { this.owed = true; return; }
    // (#66: FADER ROUTE behind FADERS was drawn again with it, at each change from the TAP while it opened.)
    if (this.built && !isShown(this.el)) { this.owed = true; return; }
    this.owed = false;
    // A channel on a new source: a new tape on the old one (tape-stack.ts stackSource).
    if (faders.online) for (let i = 1; i <= CHANNELS; i++) stackSource(faders.ch(i));
    // Each FADERS bank ends with its CHANNELS module (Channels.WBSps.ca), in the space that its rack of ten has, with
    // its ROUTE · EQ · FADER keys on every rack (user, 2026-12-13: "I want to see the faders and the EQ buttons there").
    // A bank not shown yet is its modules' empty panels (shellOf): the strips are built when their tab first shows.
    // A wide rack holds `per` banks a row (user, 2026-12-14: "if there are this many module spaces... fill it with the
    // others"): their strips, one blank, then one CHANNELS module for the row ("the grouping modules should follow …
    // with a space between"). Each row starts its own rack.
    const per = this.per, row = BANK * per;
    const status = (first: number) => (this.routeRack ? m524aHtml(first) : m526Html(first));
    if (this.routeRack) wireM524a();
    const mods = Array.from({ length: CHANNELS }, (_, i) => {
      // a strip turned to its EQ: a stand-in, filled with its EQ module once (eqMount); patchRack keeps it while it stays
      const n = i + 1;
      let mod = this.eq.has(n) && CONSOLE_EQUALISER_FACES[n - 1] ? `<div class="mf-eq-slot" data-mf-eq="${n}"></div>` : m470fHtml(n, this.routeRack !== this.route.has(n));
      mod = mod.replace(' data-rack-break="rack"', '');
      if (n > 1 && (n - 1) % row === 0) mod = mod.replace(/^<(\w+) /, '<$1 data-rack-break="rack" ');
      // the row's CHANNELS module too (XTM#170: its sixteen dot-matrix bank keys, 140 elements, were built on each of the
      // 16 banks, 15 of them hidden: +1,500 elements at launch)
      const lead = bankOf(n - ((n - 1) % row)), banks = channelsHtml(lead, consoleViews(this.routeRack ? 'fadersroute' : 'faders'), per);
      return (this.drawn.has(bankOf(n)) ? mod : shellOf(mod))
        // the blank before CHANNELS: the M526 CHANNEL STATUS on FADERS (user, 2026-12-19: "a channel status module called
        // an M526"), the M524A COMPUTER STATUS on FADER ROUTE ("M524A should be a computer status module")
        + ((n % row === 0 || n === CHANNELS) ? (this.drawn.has(lead) ? status(n - ((n - 1) % row)) : shellOf(status(n - ((n - 1) % row)))) + (this.drawn.has(lead) ? banks : shellOf(banks)) : '');
    }).join('');
    // The same rack as the last time (the poll of a placement asks each second): build nothing (#66, a trace 2026-12-11:
    // the whole rack was built and fitted again at each poll, approx. 0.3 s each time).
    const html = `<div class="wbs-bay mf-bay">${mods}</div>`;
    if (html === this.built && this.el.querySelector('.mf-bay')) return;
    this.built = html;
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    patchRack(this.el, html);
    this.eqMount();
    this.meters.bind(this.el);
    this.stamp = -1;
    // The key that was just pushed continues its wink where it was (faders.css .mf-wink-now).
    const w = this.winked, t = w ? performance.now() - w.at : 1e9;
    const el = w && t < 600 ? this.el.querySelector<HTMLElement>(`[data-mf-mod="${w.n}"] .mf-wink[data-mf-key="${w.k}"]`) : null;
    if (!el) this.winked = null;
    // A key updated in place keeps its classes (rack-patch.ts, #43): take the wink off the keys that are done.
    this.el.querySelectorAll<HTMLElement>('.mf-wink-now').forEach((k) => { if (k !== el) { k.classList.remove('mf-wink-now'); delete k.dataset.winkAt; } });
    if (el && w && el.dataset.winkAt !== String(w.at)) {
      // A new push of a key that kept its element: start its wink again.
      if (el.classList.contains('mf-wink-now')) { el.classList.remove('mf-wink-now'); void el.offsetWidth; }
      el.dataset.winkAt = String(w.at);
      el.classList.add('mf-wink-now');
      el.style.setProperty('--wink-t', `${-t}ms`);
    }
  }
  /**
   * The banks whose strips are built. The others are empty panels (shellOf) until their tab shows (drawShown).
   *
   * Why: XTM.WBSps.ca#39. One bank of 8 strips shows at a time, and each strip is about 210 elements: the 40 strips
   * of the other banks were 8,400 of the 16,500 elements at launch.
   */
  private drawn = new Set<number>([bankOf(1)]);

  /**
   * Builds the strips of a bank whose empty panels are now on the shown tab. The paint loop calls it in each frame.
   *
   * Why: the rack (src/app/rack-ratio.ts) puts .rack-spill on the modules of the tabs that do not show. An empty panel
   * without it is on screen, so its bank is built now (the panel has the module's place and width, so nothing moves).
   */
  private drawShown(): void {
    if (!this.el.classList.contains('rack-fitted')) return; // before the first fit no tab is known
    let more = false;
    this.el.querySelectorAll<HTMLElement>('[data-mf-shell]:not(.rack-spill)').forEach((m) => {
      // a strip's panel, or a row's CHANNELS module (data-mf-bank: its first bank)
      const b = m.dataset.mfMod ? bankOf(+m.dataset.mfMod) : +(m.dataset.mfBank ?? 0);
      if (!this.drawn.has(b)) { this.drawn.add(b); more = true; }
    });
    if (more) this.render();
  }

  /** The banks a row of the rack holds (banksPerRow of its width). */
  private per = 1;
  /** The wink key that was pushed last, and when. */
  private winked: { n: number; k: string; at: number } | null = null;
  /** The HTML of the rack at the last build. */
  private built = '';
  /** A build was asked for while a fader was held (or the rack was hidden). */
  private owed = false;

  /**
   * Paints each frame while the rack shows: the caps and knobs (from the TAP and the placement), and the
   * meters.
   *
   * Why: the values change at each poll and on the map. A paint is faster than a new build of the rack.
   */
  private paint(): void {
    this.drawShown();
    // The levels of the placement as they move (dragged on the map): the caps follow, but not the cap in the hand.
    // Each value is as the TAP has it, so that two windows on one TAP show the same (user, 2026-12-09: "say i have two
    // windows... and one local core... they should be mirrored no?"): caps, PAN / PUSH, PICK, SENS and the AUX knobs.
    if (!this.held) {
      this.el.querySelectorAll<HTMLInputElement>('[data-mf-mod] input[data-mf]').forEach((r) => {
        const k = r.dataset.mf!, c = faders.ch(+r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!), aux = /^aux(\d)$/.exec(k);
        const v = k === 'pull' ? pullOf(c) : k === 'sens' ? c.sens_db ?? 0 : aux ? c.aux[+aux[1] - 1]?.level_db : undefined;
        if (v === undefined || +r.value === v) return;
        r.value = String(v);
        r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${k === 'pull' ? pushRot(v) : k === 'sens' ? sensitivityRotation(v) : auxiliaryRotation(v)}deg`);
      });
    }
    if (!this.held) {
      this.el.querySelectorAll<HTMLElement>('[data-mf-mod] .pgf.mf-pg').forEach((g) => {
        const n = +g.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, at = faderCapPosition(levelOf(faders.ch(n))).toFixed(3);
        if (g.style.getPropertyValue('--pos') !== at) {
          g.style.setProperty('--pos', at);
          const r = g.querySelector<HTMLInputElement>('input[data-mf="lvl"]');
          if (r) r.value = at;
        }
      });
      // PAN and PUSH from the position (dragged on the map).
      this.el.querySelectorAll<HTMLInputElement>('[data-mf-mod] input[data-mf="pan"], [data-mf-mod] input[data-mf="push"]').forEach((r) => {
        const c = faders.ch(+r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!), push = r.dataset.mf === 'push', v = push ? pushOf(c) : panOf(c), rot = `${(push ? pushRot(v) : v * 135).toFixed(1)}deg`;
        const k = r.closest<HTMLElement>('.wr-pan');
        if (k && k.style.getPropertyValue('--rot') !== rot) { k.style.setProperty('--rot', rot); r.value = String(v); }
      });
    }
    // The meters of the strips in each frame (the vane of the VU and the bars have their own ballistics).
    this.meters.paint((k) => (faders.online ? faders.ch(+k).dbfs : null));
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
  }
  /** The meter of each strip, by theme (strip-meter.ts). */
  private meters = new StripMeters();
}
