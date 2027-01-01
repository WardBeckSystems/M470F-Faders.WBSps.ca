/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The racks of the inserts of the console: the modules that the TAP wires to the channels and the sub-groups
 * (SUB MODULE - Faders.WBSps.ca/rust insert_module and the inserts of the sub-groups).
 *
 * Why a separate file: these racks show the faces of the FILTERS and COMPRESSOR racks, at the copies of the console.
 * src/app.ts mounts ConsoleEqualiserView and SummingEffectsView.
 *
 * - CONSOLE equaliser (user, 2026-12-10: "a rack of M462B for channels 1-8, M462A for 9-16, then … M462 for 17-24", "the EQs
 *   are inserted between the router and the fader"): sixteen racks of eight, the equaliser insert of channel n. Module k of bank b
 *   is <model>.<11 + k>: M462B.11 … M462B.18, M462A.11 … .18, M462.11 … .18. Channel 25-48 (2026-12-12, not placed) use
 *   the same three models at .51 … .58. Channel 49-128 (2026-12-13: "Make the console 128 channels wide") use copy 100 + n,
 *   the model going round M462B, M462A, M462 by bank (faders.ts filtId).
 * - SUMMING effects (user, 2026-12-10: `"in the summing section, I would like a compressor and EQ for each summing"`, "M466M
 *   with those compressors"): the equaliser M462B.<30 + n> of sub-group n, its compressor M466.<30 + n>, and the M466M meter
 *   of that compressor. Rack 1 has the eight EQs. Racks 2 and 3 have four M466 + M466M pairs each.
 *
 * The faces come through the XTM (Ward-Beck XTM console) shell (src/modules/insert-faces.ts, src/modules/channels-bank.ts), not from the
 * Filters, Compressor or Channels repositories.
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { M462B, M462A, M462, M466, makeCompressorMeterFace, inRowHeight } from '../../src/modules/insert-faces';
import { equaliserId as equaliserId, faders, CHANNELS } from './faders';
import { names as channelTapes, chName } from './M470F';
import { SummingView, m473Html } from './summing';
import { maskingTape, tapeStore, type TapeStore } from '../../src/modules/masking-tape';
import { channelsHtml, channelsClick, consoleViews, bankOf, banksPerRow } from '../../src/modules/channels-bank';
import { bankInUse, SHOWS_EVENT } from '../../src/core/shows';
import './pin-menu';

/** The names of the sub-groups: the tapes on the M473s (summing.ts uses the same store, xtm.summing). */
const subGroupTapes = tapeStore('xtm.summing');
/** Gives the name of sub-group `g`: its flow label, or GROUP g. Why: the tape shows it until the user writes a name. */
const subGroupName = (groupNumber: number) => { const label = faders.group(groupNumber).label; return label ? label.toUpperCase().slice(0, 12) : `GROUP ${groupNumber}`; };

/**
 * Gives an equaliser face with a piece of masking tape in the gap above its equaliser IN row. On a channel equaliser (`ch` > 0), it also
 * gives the ROUTER and FADER keys.
 *
 * Why: the user asked for it (user, 2026-12-10: `"the EQ need masking tape as well that follows the channel"`, "and sub
 * group names"). The tape is the same as the tape of its channel (or sub-group), so a name written on one shows on both.
 */
const taped = (face: InsertFace, store: TapeStore, id: string, fallback: () => string, channel = 0): InsertFace => {
  const panel = face.panel!;
  // A channel equaliser: the ROUTER and FADER keys left of the LF gain, the other two corners of the triangle (user, 2026-12-10:
  // `"router and fader on the EQ"`, "it is a triangle now").
  const navigation = channel ? [{ kind: 'html' as const, key: 'nav', at: [+(panel.width * 0.24).toFixed(2), inRowHeight(panel) + 20] as [number, number], width: +(panel.width * 0.36).toFixed(2) }] : [];
  return {
    ...face, tapes: store, tapeMaximum: 16,
    panel: { ...panel, items: [...panel.items, { kind: 'html', key: 'tape', at: [panel.width / 2, inRowHeight(panel) + 9], width: panel.width - 8 }, ...navigation] },
    html: (state) => ({
      ...(face.html?.(state) ?? {}), tape: maskingTape(store, id, fallback(), { className: 'ir-tape' }),
      ...(channel ? { nav: `<div class="ceq-nav"><button type="button" class="mf-turn" data-ceq-to="fadersroute" data-ceq-ch="${channel}" title="ROUTER: this channel's routing (M470R)">ROUTER</button><button type="button" class="mf-turn" data-ceq-to="faders" data-ceq-ch="${channel}" title="FADER: this channel's fader (M470F)">FADER</button></div>` } : {}),
    }),
  };
};

/** The banks of eight of the console, each with its equaliser face and first channel: 1-24 the placement's, 25-128 the
 *  user's own (filtId: copies .51 …, then 100 + n). The model goes round M462B, M462A, M462 by bank, as filtId. */
const BANKS: [InsertFace, number][] = Array.from({ length: CHANNELS / 8 }, (_, bank): [InsertFace, number] => [[M462B, M462A, M462][bank % 3], 1 + 8 * bank]);
/** Gives the equaliser id of sub-group `groupNumber`. Why: the same copy as group_insert_module of the TAP. */
export const groupEqualiserId = (groupNumber: number) => `M462B.${30 + groupNumber}`;
/** Gives the compressor id of sub-group `g`. */
export const groupCompressorId = (groupNumber: number) => `M466.${30 + groupNumber}`;

/** The places 1 … 8 in a bank. */
const BANK_CHANNELS = [1, 2, 3, 4, 5, 6, 7, 8];
/**
 * Gives the faces of the CONSOLE equaliser racks: sixteen banks of eight EQs, `per` banks a row (a wide rack: user,
 * 2026-12-14, "fill it with the others"), each row's EQs then its CHANNELS module beside the last one (user, 2026-12-30), as in
 * the FADER ROUTE rack (user, 2026-12-12: `"the channel and EQ selectors with the EQ as well"`): its banks, then ROUTE · equaliser (lit) · FADER.
 */
export const consoleEqualiserFaces = (per = 1): InsertFace[] => BANKS.flatMap(([face, from], bank) =>
  BANK_CHANNELS.map((bankChannel) => {
    const last = bankChannel === BANK_CHANNELS.length && ((bank + 1) % per === 0 || bank === BANKS.length - 1), lead = bank - (bank % per);
    return {
      ...taped({ ...face, id: equaliserId(from + bankChannel - 1), rackBreak: bank > 0 && bank % per === 0 && bankChannel === 1 }, channelTapes, String(from + bankChannel - 1), () => chName(from + bankChannel - 1), from + bankChannel - 1),
      ...(last ? { after: () => channelsHtml(lead, consoleViews('consoleeq'), per) } : {}),
    };
  }));
/** The faces of the CONSOLE equaliser racks at one bank a row (a strip turned to its equaliser takes its face from here). */
export const CONSOLE_EQUALISER_FACES: InsertFace[] = consoleEqualiserFaces(1);

/**
 * The faces of the SUMMING effects rack: for each sub-group, four modules in signal order: M462B equaliser, M466
 * compressor, M466M meter, then its M473 bus. Two sub-groups fill a rack row (user, 2026-12-24: "the EQ-then [compressor] then
 * bus should be the rack for the sub groups, 4 modules per sub group in a bucket").
 */
export const SUMMING_EFFECTS_FACES: InsertFace[] = BANK_CHANNELS.flatMap((groupNumber): InsertFace[] => [
  { ...taped({ ...M462B, id: groupEqualiserId(groupNumber) }, subGroupTapes, String(groupNumber), () => subGroupName(groupNumber)), rackBreak: groupNumber % 2 === 1 && groupNumber > 1 },
  { ...M466, id: groupCompressorId(groupNumber) },
  { ...makeCompressorMeterFace(groupCompressorId(groupNumber), { store: subGroupTapes, id: String(groupNumber), fallback: () => subGroupName(groupNumber) }), after: () => m473Html(groupNumber) },
]);

/** The channel of each equaliser module of the console. */
const channelOfEqualiser = new Map(Array.from({ length: CHANNELS }, (_, channelIndex): [string, number] => [equaliserId(channelIndex + 1), channelIndex + 1]));

/** The CONSOLE equaliser view. Why: the XTM mounts one view for each rack. */
export class ConsoleEqualiserView {
  constructor(private element: HTMLElement) {}
  /** Builds the rack and handles the CHANNELS keys and the ROUTER / FADER keys. Why: the XTM calls it once. */
  build(): this {
    // the rack's width in modules (rack-ratio.ts): as many banks a row as it holds
    const was = this.element.closest<HTMLElement>('[data-rack-across]')?.dataset.rackAcross;
    let per = was ? banksPerRow(+was) : 1;
    const rack = new InsertRack(this.element, consoleEqualiserFaces(per), 'CEQ').build();
    document.addEventListener('rack-across', (acrossEvent) => {
      if (!(acrossEvent.target as Element).contains(this.element)) return;
      const perRow = banksPerRow(+((acrossEvent as CustomEvent).detail?.n ?? 10));
      if (perRow !== per) { per = perRow; rack.setFaces(consoleEqualiserFaces(per)); }
    });
    // The equaliser of an AVAILABLE channel (no show on the air uses its bank and nothing is routed to it) is dimmed
    // and waits; it wakes, with its settings as they were, when something is routed to the channel.
    const markAvailable = () => this.element.querySelectorAll<HTMLElement>('[data-ir-face]').forEach((moduleElement) => {
      const channelNumber = channelOfEqualiser.get(moduleElement.dataset.irFace ?? '');
      if (channelNumber !== undefined) moduleElement.classList.toggle('mf-available', !bankInUse(bankOf(channelNumber)) && !faders.ch(channelNumber).flow);
    });
    new MutationObserver(markAvailable).observe(this.element, { childList: true, subtree: true });
    faders.onChange(markAvailable);
    faders.watch(this.element);
    window.addEventListener(SHOWS_EVENT, markAvailable);
    markAvailable();
    // ROUTER / FADER on a channel equaliser: that rack takes the place of this one, at the bank of the channel.
    this.element.addEventListener('click', (clickEvent) => {
      if (channelsClick(clickEvent, 'consoleeq')) return; // CHANNELS: the console banks, or this rack turns.
      const target = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-ceq-to]');
      if (!target) return;
      clickEvent.stopPropagation();
      const bank = Math.floor((+target.dataset.ceqCh! - 1) / 8);
      window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: 'consoleeq', to: target.dataset.ceqTo, page: bank, bank } }));
    }, true);
    return this;
  }
}

/** The SUMMING effects view. Why: the XTM mounts one view for each rack. */
export class SummingEffectsView {
  constructor(private element: HTMLElement) {}
  /** Builds the rack. */
  build(): this {
    const rack = new InsertRack(this.element, SUMMING_EFFECTS_FACES, 'SFX').build();
    new SummingView(this.element, () => rack.setFaces(SUMMING_EFFECTS_FACES)).build();
    return this;
  }
}
