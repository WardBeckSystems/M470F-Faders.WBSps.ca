/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The INSERT point on a module: the INSERT key, and the INSERT RETURN in the bottom screw with its selector.
 *
 * Why a separate file: the M470R and the M473 have the same INSERT point, and its return is a ROUTER destination with
 * its own listener for the page. M470F.ts re-exports `insKey` and `insRx`. Used by: M470F.ts, summing.ts.
 */

import { lostSource } from './lost-source';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { receiverScrew, receiverSlotOpen, receiverScrewClick } from '../../src/modules/insert-rack';
import { faders, type InsertKind } from './faders';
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
  const title = `INSERT (after EQ and COMPRESSOR, before the fader): sends ${owner.ins_send ?? ''} · returns from the INPUTS router's ${destination}${owner.ins ? ` · ${back}` : ''}`;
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

// The screws and their selectors, on each M470F / M470R / M473 (one listener for the page).
if (typeof document !== 'undefined') {
  document.addEventListener('click', (clickEvent) => {
    if ((clickEvent.target as HTMLElement).closest?.('.mf-mod [data-ir-rx-screw]')) receiverScrewClick(clickEvent);
  });
  document.addEventListener('change', (changeEvent) => {
    const select = (changeEvent.target as HTMLElement).closest?.<HTMLSelectElement>('select[data-mf-insret]');
    if (!select) return;
    const [kind, returnNumber] = select.dataset.mfInsret!.split(':');
    faders.setReturn(kind as InsertKind, +returnNumber, select.value);
  });
}
