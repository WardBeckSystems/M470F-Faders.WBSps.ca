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
import { rxScrew, rxSlotOpen, rxScrewClick } from '../../src/modules/insert-rack';
import { faders, type InsertKind } from './faders';
import { escapeHtml, winkKey } from './strip-keys';

/**
 * Gives the INSERT key (user, 2026-12-10: "each M470A needs this patchable thing as well"): lit when in.
 *
 * Why: the INPUTS router patches the return (its INS CH n / INS SG n destination: "whatever you route there comes back
 * in"). Thus the module needs only the key. Its title gives the send and the destination.
 */
export function insKey(c: { ins?: boolean; ins_send?: string; ins_ret?: string; ins_label?: string }, dest = ''): string {
  const back = c.ins_label ? `back: ${c.ins_label}` : `nothing routed to ${dest || 'its INS destination'}: dry`;
  const title = `INSERT (after EQ and COMPRESSOR, before the fader): sends ${c.ins_send ?? ''} · returns from the INPUTS router's ${dest}${c.ins ? ` · ${back}` : ''}`;
  return `<div class="mf-sens mf-xdcr mf-ins">
      ${winkKey('data-mf-key="ins"', !!c.ins, 'red', 'INS', title)}
      <span class="mf-lbl">INSERT</span>
    </div>`;
}

/**
 * Gives the INSERT RETURN in the bottom screw of the module (user, 2026-12-10: "they should be shown on the screen in
 * the bottom screw inputs"), as the receivers of the insert racks (src/modules/insert-rack.ts rxScrew).
 *
 * - A click on the screw opens it above the foot of the module.
 * - Its red selector is the ROUTER destination INS CH n / INS SG n (what the INPUTS router can route there; "—" for
 *   none). A selected flow is routed there and comes back in.
 * - Below it: the send, and what comes back.
 * - The screw is lit while a return is routed and runs. It is red while INS is in and nothing comes back.
 */
export function insRx(kind: InsertKind, n: number, c: { ins?: boolean; ins_send?: string; ins_label?: string }): { cls: string; html: string } {
  const id = `faders.${kind}.${n}`, dest = `INS ${kind === 'ch' ? 'CH' : 'SG'} ${n}`;
  const r = faders.insReturn(kind, n);
  const send = c.ins_send || `wbs-faders-${kind === 'ch' ? '' : 'g'}ins-${n}`;
  const cur = r?.inputs[0] ?? '';
  const live = !!r && r.inputs.length > 0 && r.channels > 0;
  const err = !!c.ins && !live;
  // Each flow that the router can take (never its own outputs, wbs-router-*).
  const { attr, opts } = flowOptions('faders-insret', (f) => f.id.startsWith('wbs-router-'), cur);
  const lost = lostSource(cur, '', 8);
  const ok = faders.online && !!r;
  const back = !c.ins ? 'INS out' : c.ins_label && live ? `◀ ${c.ins_label}` : 'dry: nothing comes back';
  const said = !faders.online ? 'needs the Ward-Beck Audio Tap' : !r ? 'this TAP\'s router has no insert returns' : cur ? `${dest} ◀ ${cur}` : `${dest}: nothing routed`;
  const screw = rxScrew(id, `INSERT RETURN ${said}`, err).replace('class="ir-rx-screw', `class="ir-rx-screw${live ? ' ir-rx-live' : ''}`);
  return {
    cls: ` ir-slot${rxSlotOpen(id)}`,
    html: `<div class="wbs-mod-grp ir-rx mf-ins-rx" data-title="INSERT RETURN">
      <select class="ir-rx-pick mf-pick"${ok ? attr : ''} data-mf-insret="${kind}:${n}" data-dm-cols="8" data-dm-rows="2" aria-label="${escapeHtml(`${dest}: the INSERT return`)}" title="${escapeHtml(lost.title || `${dest}: routed here, it comes back into the INSERT`)}"${ok ? '' : ' disabled'}><option value="">${ok ? `${dest} —` : faders.online ? 'no RETURNS' : 'no TAP'}</option>${lost.option}${ok ? opts : ''}</select>
      <div class="ir-tx" title="${escapeHtml(`sends ${send}`)}">▶ ${escapeHtml(send)}</div>
      <div class="ir-tx${err ? ' ir-tx-err' : ''}">${escapeHtml(back)}</div>
    </div>${screw}`,
  };
}

// The screws and their selectors, on each M470F / M470R / M473 (one listener for the page).
if (typeof document !== 'undefined') {
  document.addEventListener('click', (e) => {
    if ((e.target as HTMLElement).closest?.('.mf-mod [data-ir-rx-screw]')) rxScrewClick(e);
  });
  document.addEventListener('change', (e) => {
    const t = (e.target as HTMLElement).closest?.<HTMLSelectElement>('select[data-mf-insret]');
    if (!t) return;
    const [kind, n] = t.dataset.mfInsret!.split(':');
    faders.setReturn(kind as InsertKind, +n, t.value);
  });
}
