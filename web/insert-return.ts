/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The INSERT points on a module: the INSERT keys, and the INSERT RETURNs in the bottom screw with their selectors. A
 * channel has three (before the equaliser, before the fader, after the fader); a sub-group has one, before its level.
 *
 * Why a separate file: the M470R and the M473 have the same INSERT point, and its return is a ROUTER destination with
 * its own listener for the page. M470F.ts re-exports `insKey` and `insRx`. Used by: M470F.ts, summing.ts.
 */

import { lostSource } from './lost-source';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { receiverScrew, receiverSlotOpen, receiverScrewClick } from '../../src/modules/insert-rack';
import { faders, type FaderCh, type InsertKind } from './faders';
import { winkKey } from './strip-keys';
import { escapeMarkup } from '../../src/core/escape-markup';

/**
 * Gives the INSERT key (user, 2026-12-10: "each M470A needs this patchable thing as well"): lit when in.
 *
 * Why: the INPUTS router patches the return (its `INS CH n` / `INS SG n` destination: "whatever you route there comes back
 * in"). Thus the module needs only the key. Its title gives the send and the destination.
 */
export function insertKey(owner: { ins?: boolean; ins_send?: string; ins_ret?: string; ins_label?: string }, destination = ''): string {
  const back = owner.ins_label ? `back: ${owner.ins_label}` : `nothing routed to ${destination || 'its INS destination'}: dry`;
  const title = `INSERT (after EQ and COMPRESSOR, before the level): sends ${owner.ins_send ?? ''} · returns from the INPUTS router's ${destination}${owner.ins ? ` · ${back}` : ''}`;
  return `<div class="mf-sens mf-xdcr mf-ins">
      ${winkKey('data-mf-key="ins"', !!owner.ins, 'red', 'INS', title)}
      <span class="mf-lbl">INSERT</span>
    </div>`;
}

/**
 * Gives the INSERT RETURN in the bottom screw of the module (user, 2026-12-10: "they should be shown on the screen in
 * the bottom screw inputs"), as the receivers of the insert racks (src/modules/insert-rack.ts receiverScrew).
 *
 * - A click on the screw opens it above the foot of the module.
 * - Its red selector is the ROUTER destination `INS CH n` / `INS SG n` (what the INPUTS router can route there; "—" for
 *   none). A selected flow is routed there and comes back in.
 * - Below it: the send, and what comes back.
 * - The screw is lit while a return is routed and runs. It is red while INSERT is in and nothing comes back.
 */
export function insertReturnSelect(kind: InsertKind, returnNumber: number, owner: { ins?: boolean; ins_send?: string; ins_label?: string }): { className: string; html: string } {
  const id = `faders.${kind}.${returnNumber}`, destination = `INS ${kind === 'ch' ? 'CH' : 'SG'} ${returnNumber}`;
  const insertReturn = faders.insReturn(kind, returnNumber);
  const send = owner.ins_send || `wbs-faders-${kind === 'ch' ? '' : 'g'}ins-${returnNumber}`;
  const current = insertReturn?.inputs[0] ?? '';
  const live = !!insertReturn && insertReturn.inputs.length > 0 && insertReturn.channels > 0;
  const fault = !!owner.ins && !live;
  // Each flow that the router can take (never its own outputs, wbs-router-*).
  const { attribute: attribute, options: options } = flowOptions('faders-insret', (flow) => flow.id.startsWith('wbs-router-'), current);
  const lost = lostSource(current, '', 8);
  const ok = faders.online && !!insertReturn;
  const back = !owner.ins ? 'INS out' : owner.ins_label && live ? `◀ ${owner.ins_label}` : 'dry: nothing comes back';
  const said = !faders.online ? 'needs the Ward-Beck Audio Tap' : !insertReturn ? 'this TAP\'s router has no insert returns' : current ? `${destination} ◀ ${current}` : `${destination}: nothing routed`;
  const screw = receiverScrew(id, `INSERT RETURN ${said}`, fault).replace('class="ir-rx-screw', `class="ir-rx-screw${live ? ' ir-rx-live' : ''}`);
  return {
    className: ` ir-slot${receiverSlotOpen(id)}`,
    html: `<div class="wbs-mod-grp ir-rx mf-ins-rx" data-title="INSERT RETURN">
      <select class="ir-rx-pick mf-pick"${ok ? attribute : ''} data-mf-insret="${kind}:${returnNumber}" data-dm-cols="8" data-dm-rows="2" aria-label="${escapeMarkup(`${destination}: the INSERT return`)}" title="${escapeMarkup(lost.title || `${destination}: routed here, it comes back into the INSERT`)}"${ok ? '' : ' disabled'}><option value="">${ok ? `${destination} —` : faders.online ? 'no RETURNS' : 'no TAP'}</option>${lost.option}${ok ? options : ''}</select>
      <div class="ir-tx" title="${escapeMarkup(`sends ${send}`)}">▶ ${escapeMarkup(send)}</div>
      <div class="ir-tx${fault ? ' ir-tx-err' : ''}">${escapeMarkup(back)}</div>
    </div>${screw}`,
  };
}

/**
 * The three INSERT points of a channel, in the order of the signal (user, 2026-12-31: "an insert before and after the EQUALISER
 * on the channel", and one after the fader). `key` is the switch in GET /api/faders; `${key}_send` is there only in a
 * TAP that has the point.
 */
export const CHANNEL_POINTS = [
  { key: 'ins_pre_eq', kind: 'pre_eq', short: 'PRE EQ', name: 'PRE EQ INSERT', place: 'after SENS, before the EQ', destination: 'PRE EQ INS CH' },
  { key: 'ins', kind: 'ch', short: 'PRE FDR', name: 'PRE FADER INSERT', place: 'after the EQ and COMPRESSOR, before the fader', destination: 'INS CH' },
  { key: 'ins_post', kind: 'post', short: 'POST FDR', name: 'POST FADER INSERT', place: 'after the fader, before PAN and the assigns', destination: 'POST INS CH' },
] as const;
type ChannelPoint = (typeof CHANNEL_POINTS)[number];

/** Why a point that the TAP does not have says so (never a key that seems to work). */
const NOT_IN_TAP = 'not available: this Ward-Beck Audio Tap does not have this insert point; update the Tap';

/** Gives the state of one point of a channel: what the TAP has, its switch, its return and what comes back. */
function pointState(channel: FaderCh, point: ChannelPoint) {
  const send = channel[`${point.key}_send`] || '';
  const insertReturn = faders.insReturn(point.kind, channel.ch);
  const known = !faders.online || !!send;
  const into = !!channel[point.key];
  const live = !!insertReturn && insertReturn.inputs.length > 0 && insertReturn.channels > 0;
  const back = channel[`${point.key}_label`] || '';
  return { send, insertReturn, known, into, live, back, destination: `${point.destination} ${channel.ch}`, fault: known && into && !live };
}

/** Gives the three INSERT keys of a channel, one under the other in the order of the signal, each lit when in. */
export function channelInsertKeys(channel: FaderCh): string {
  return `<div class="mf-sens mf-points" role="group" aria-label="${escapeMarkup(`Channel ${channel.ch} inserts`)}"><span class="mf-lbl">INSERT</span>${CHANNEL_POINTS.map((point) => {
    const state = pointState(channel, point);
    const comes = state.back && state.live ? `back: ${state.back}` : `nothing routed to ${state.destination}: passes unchanged`;
    const title = state.known ? `${point.name} (${point.place}): ${state.into ? `in · ${comes}` : 'out'} · sends ${state.send} · returns from the INPUTS router's ${state.destination}` : `${point.name}: ${NOT_IN_TAP}`;
    let button = winkKey(`data-mf-key="${escapeMarkup(point.key)}"`, state.known && state.into, 'red', 'IN', title);
    if (!state.known) button = button.replace(' title=', ' disabled title=');
    return `<div class="mf-point${state.known ? '' : ' mf-point-none'}">${button}<span class="mf-lbl" title="${escapeMarkup(title)}">${escapeMarkup(point.short)}</span></div>`;
  }).join('')}</div>`;
}

/** Gives the return of one point of a channel in the bottom screw: its selector, its send and what comes back. */
function channelReturnHtml(channel: FaderCh, point: ChannelPoint, attribute: (current: string) => ReturnType<typeof flowOptions>): string {
  const state = pointState(channel, point);
  const current = state.insertReturn?.inputs[0] ?? '';
  const ok = faders.online && state.known && !!state.insertReturn;
  const { attribute: flowAttribute, options } = attribute(current);
  const lost = lostSource(current, '', 8);
  const none = !faders.online ? 'no TAP' : ok ? `${state.destination} —` : 'not in this TAP';
  const back = !state.known ? 'not available' : !state.into ? 'out' : state.back && state.live ? `◀ ${state.back}` : 'passes: nothing back';
  return `<div class="mf-ins-point"><b title="${escapeMarkup(point.place)}">${escapeMarkup(point.short)}</b>
      <select class="ir-rx-pick mf-pick"${ok ? flowAttribute : ''} data-mf-insret="${escapeMarkup(point.kind)}:${escapeMarkup(channel.ch)}" data-dm-cols="8" data-dm-rows="1" aria-label="${escapeMarkup(`${state.destination}: the ${point.name} return`)}" title="${escapeMarkup(lost.title || (ok ? `${state.destination}: routed here, it comes back into the ${point.name}` : `${point.name}: ${state.known ? none : NOT_IN_TAP}`))}"${ok ? '' : ' disabled'}><option value="">${escapeMarkup(none)}</option>${lost.option}${ok ? options : ''}</select>
      <div class="ir-tx${state.fault ? ' ir-tx-err' : ''}" title="${escapeMarkup(state.send ? `sends ${state.send}` : NOT_IN_TAP)}">${escapeMarkup(back)}</div></div>`;
}

/** Gives the selectors of the three INSERT returns of a channel: what the bottom screw shows while it is open. */
function channelReturnsHtml(channel: FaderCh): string {
  const options = (current: string) => flowOptions('faders-insret', (flow) => flow.id.startsWith('wbs-router-'), current);
  return CHANNEL_POINTS.map((point) => channelReturnHtml(channel, point, options)).join('');
}

/** Gives the key of the bottom screw of channel `channelNumber`. */
const channelScrewId = (channelNumber: number): string => `faders.ch.${channelNumber}`;

/**
 * Gives the three INSERT returns of a channel in the bottom screw of its module, in the order of the signal. The screw
 * is lit while a return runs, and red while a point is in and nothing comes back into it.
 *
 * The selectors are built only while the screw is open (`openChannelReturns` builds them at the press): a closed screw
 * shows nothing, and the page at launch does not carry three hidden selectors for each strip.
 */
export function channelInsertReturns(channel: FaderCh): { className: string; html: string } {
  const id = channelScrewId(channel.ch);
  const states = CHANNEL_POINTS.map((point) => pointState(channel, point));
  const said = !faders.online ? 'needs the Ward-Beck Audio Tap' : states.map((state, index) => `${CHANNEL_POINTS[index]!.short} ${state.back || (state.into ? 'nothing back' : 'out')}`).join(', ');
  const live = states.some((state) => state.live);
  const screw = receiverScrew(id, `INSERT RETURNS ${said}`, states.some((state) => state.fault)).replace('class="ir-rx-screw', `class="ir-rx-screw${live ? ' ir-rx-live' : ''}`);
  const open = receiverSlotOpen(id);
  return {
    className: ` ir-slot${open}`,
    html: `<div class="wbs-mod-grp ir-rx mf-ins-rx" data-title="INSERT RETURNS" data-mf-returns="${escapeMarkup(channel.ch)}">${open ? channelReturnsHtml(channel) : ''}</div>${screw}`,
  };
}

/**
 * Builds the selectors of a channel's INSERT returns when its screw was opened and they are not there yet.
 *
 * Why here: the screw is opened on each page that shows the module (FADERS, FADER ROUTE, the channel path), and not each of
 * them draws its modules again after a click.
 */
function openChannelReturns(screw: HTMLElement): void {
  const returns = screw.closest('.ir-slot')?.querySelector<HTMLElement>('[data-mf-returns]');
  if (!returns || returns.childElementCount > 0 || screw.getAttribute('aria-expanded') !== 'true') return;
  const channelNumber = +returns.dataset.mfReturns!;
  if (screw.dataset.irRxScrew === channelScrewId(channelNumber)) returns.innerHTML = channelReturnsHtml(faders.ch(channelNumber));
}

// The screws and their selectors, on each M470F / M470R / M473 (one listener for the page).
if (typeof document !== 'undefined') {
  document.addEventListener('click', (clickEvent) => {
    const screw = (clickEvent.target as HTMLElement).closest?.<HTMLElement>('.mf-mod [data-ir-rx-screw]');
    if (!screw) return;
    receiverScrewClick(clickEvent);
    openChannelReturns(screw);
  });
  document.addEventListener('change', (changeEvent) => {
    const select = (changeEvent.target as HTMLElement).closest?.<HTMLSelectElement>('select[data-mf-insret]');
    if (!select) return;
    const [kind, returnNumber] = select.dataset.mfInsret!.split(':');
    faders.setReturn(kind as InsertKind, +returnNumber, select.value);
  });
}
