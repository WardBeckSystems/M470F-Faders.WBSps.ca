/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The racks of the inserts of the console: the modules that the TAP wires to the channels and the sub-groups
 * (Faders.WBSps.ca/rust insert_module and the inserts of the sub-groups).
 *
 * Why a separate file: these racks show the faces of the FILTERS and COMPRESSOR racks, at the copies of the console.
 * src/app.ts mounts ConsoleEqView and SummingFxView.
 *
 * - CONSOLE EQ (user, 2026-12-10: "a rack of M462B for channels 1-8, M462A for 9-16, then … M462 for 17-24", "the EQs
 *   are inserted between the router and the fader"): sixteen racks of eight, the EQ insert of CH n. Module k of bank b
 *   is <model>.<11 + k>: M462B.11 … M462B.18, M462A.11 … .18, M462.11 … .18. CH 25-48 (2026-12-12, not placed) use
 *   the same three models at .51 … .58. CH 49-128 (2026-12-13: "Make the console 128 channels wide") use copy 100 + n,
 *   the model going round M462B, M462A, M462 by bank (faders.ts filtId).
 * - SUMMING FX (user, 2026-12-10: "in the summing section, I would like a compressor and EQ for each summing", "M466M
 *   with those compressors"): the EQ M462B.<30 + n> of sub-group n, its compressor M466.<30 + n>, and the M466M meter
 *   of that compressor. Rack 1 has the eight EQs. Racks 2 and 3 have four M466 + M466M pairs each.
 *
 * The faces come through the XTM shell (src/modules/insert-faces.ts, src/modules/channels-bank.ts), not from the
 * Filters, Compressor or Channels repositories.
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { M462B, M462A, M462, M466, m466m, inY } from '../../src/modules/insert-faces';
import { equaliserId as eqId, faders, CHANNELS } from './faders';
import { names as chTapes, chName } from './M470F';
import { maskingTape, tapeStore, type TapeStore } from '../../src/modules/masking-tape';
import { channelsHtml, channelsClick, consoleViews, banksPerRow, GAP_HTML } from '../../src/modules/channels-bank';

/** The names of the sub-groups: the tapes on the M473s (summing.ts uses the same store, xtm.summing). */
const sgTapes = tapeStore('xtm.summing');
/** Gives the name of sub-group `g`: its flow label, or GROUP g. Why: the tape shows it until the user writes a name. */
const sgName = (g: number) => { const l = faders.group(g).label; return l ? l.toUpperCase().slice(0, 12) : `GROUP ${g}`; };

/**
 * Gives an EQ face with a piece of masking tape in the gap above its EQ IN row. On a channel EQ (`ch` > 0), it also
 * gives the ROUTER and FADER keys.
 *
 * Why: the user asked for it (user, 2026-12-10: "the EQ need masking tape as well that follows the channel", "and sub
 * group names"). The tape is the same as the tape of its channel (or sub-group), so a name written on one shows on both.
 */
const taped = (f: InsertFace, store: TapeStore, id: string, fallback: () => string, ch = 0): InsertFace => {
  const p = f.panel!;
  // A channel EQ: the ROUTER and FADER keys left of the LF gain, the other two corners of the triangle (user, 2026-12-10:
  // "router and fader on the eq", "it is a triangle now").
  const nav = ch ? [{ kind: 'html' as const, key: 'nav', at: [+(p.w * 0.24).toFixed(2), inY(p) + 20] as [number, number], w: +(p.w * 0.36).toFixed(2) }] : [];
  return {
    ...f, tapes: store, tapeMax: 16,
    panel: { ...p, items: [...p.items, { kind: 'html', key: 'tape', at: [p.w / 2, inY(p) + 9], w: p.w - 8 }, ...nav] },
    html: (s) => ({
      ...(f.html?.(s) ?? {}), tape: maskingTape(store, id, fallback(), { cls: 'ir-tape' }),
      ...(ch ? { nav: `<div class="ceq-nav"><button type="button" class="mf-turn" data-ceq-to="fadersroute" data-ceq-ch="${ch}" title="ROUTER: this channel's routing (M470R)">ROUTER</button><button type="button" class="mf-turn" data-ceq-to="faders" data-ceq-ch="${ch}" title="FADER: this channel's fader (M470F)">FADER</button></div>` } : {}),
    }),
  };
};

/** The banks of eight of the console, each with its EQ face and first channel: 1-24 the placement's, 25-128 the
 *  user's own (filtId: copies .51 …, then 100 + n). The model goes round M462B, M462A, M462 by bank, as filtId. */
const BANKS: [InsertFace, number][] = Array.from({ length: CHANNELS / 8 }, (_, b): [InsertFace, number] => [[M462B, M462A, M462][b % 3], 1 + 8 * b]);
/** Gives the EQ id of sub-group `g`. Why: the same copy as group_insert_module of the TAP. */
export const groupEqId = (g: number) => `M462B.${30 + g}`;
/** Gives the compressor id of sub-group `g`. */
export const groupCompId = (g: number) => `M466.${30 + g}`;

/** The places 1 … 8 in a bank. */
const CH = [1, 2, 3, 4, 5, 6, 7, 8];
/**
 * Gives the faces of the CONSOLE EQ racks: sixteen banks of eight EQs, `per` banks a row (a wide rack: user,
 * 2026-12-14, "fill it with the others"), each row's EQs then one blank and its CHANNELS module, as in the FADER ROUTE
 * rack (user, 2026-12-12: "the channel and eq selectors with the EQ as well"): its banks, then ROUTE · EQ (lit) · FADER.
 */
export const consoleEqFaces = (per = 1): InsertFace[] => BANKS.flatMap(([f, from], b) =>
  CH.map((k) => {
    const last = k === CH.length && ((b + 1) % per === 0 || b === BANKS.length - 1), lead = b - (b % per);
    return {
      ...taped({ ...f, id: eqId(from + k - 1), rackBreak: b > 0 && b % per === 0 && k === 1 }, chTapes, String(from + k - 1), () => chName(from + k - 1), from + k - 1),
      ...(last ? { after: () => GAP_HTML + channelsHtml(lead, consoleViews('consoleeq'), per) } : {}),
    };
  }));
/** The faces of the CONSOLE EQ racks at one bank a row (a strip turned to its EQ takes its face from here). */
export const CONSOLE_EQ_FACES: InsertFace[] = consoleEqFaces(1);

/** The faces of the SUMMING FX racks: the eight sub-group EQs, then four M466 + M466M pairs in each of two racks. */
export const SUMMING_FX_FACES: InsertFace[] = [
  ...CH.map((g) => taped({ ...M462B, id: groupEqId(g) }, sgTapes, String(g), () => sgName(g))),
  ...CH.flatMap((g): InsertFace[] => [{ ...M466, id: groupCompId(g), rackBreak: g === 1 || g === 5 }, m466m(groupCompId(g), { store: sgTapes, id: String(g), fallback: () => sgName(g) })]),
];

/** The CONSOLE EQ view. Why: the XTM mounts one view for each rack. */
export class ConsoleEqView {
  constructor(private el: HTMLElement) {}
  /** Builds the rack and handles the CHANNELS keys and the ROUTER / FADER keys. Why: the XTM calls it once. */
  build(): this {
    // the rack's width in modules (rack-ratio.ts): as many banks a row as it holds
    const was = this.el.closest<HTMLElement>('[data-rack-across]')?.dataset.rackAcross;
    let per = was ? banksPerRow(+was) : 1;
    const rack = new InsertRack(this.el, consoleEqFaces(per), 'CEQ').build();
    document.addEventListener('rack-across', (e) => {
      if (!(e.target as Element).contains(this.el)) return;
      const p = banksPerRow(+((e as CustomEvent).detail?.n ?? 10));
      if (p !== per) { per = p; rack.setFaces(consoleEqFaces(per)); }
    });
    // ROUTER / FADER on a channel EQ: that rack takes the place of this one, at the bank of the channel.
    this.el.addEventListener('click', (e) => {
      if (channelsClick(e, 'consoleeq')) return; // CHANNELS: the console banks, or this rack turns.
      const k = (e.target as HTMLElement).closest<HTMLElement>('[data-ceq-to]');
      if (!k) return;
      e.stopPropagation();
      const bank = Math.floor((+k.dataset.ceqCh! - 1) / 8);
      window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: 'consoleeq', to: k.dataset.ceqTo, page: bank, bank } }));
    }, true);
    return this;
  }
}

/** The SUMMING FX view. Why: the XTM mounts one view for each rack. */
export class SummingFxView {
  constructor(private el: HTMLElement) {}
  /** Builds the rack. */
  build(): this {
    new InsertRack(this.el, SUMMING_FX_FACES, 'SFX').build();
    return this;
  }
}
