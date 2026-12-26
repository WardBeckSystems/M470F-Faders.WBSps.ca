/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * What a source selector shows when its flow is not in the list of the TAP: the last known name and GONE.
 *
 * Why: the selector showed the first digits of the flow id, which nobody can read (XTM (Ward-Beck XTM console)#161). The id is in the tooltip,
 * for the engineer. Used by: M470F.ts, summing.ts, insert-return.ts,
 * tape-stack.ts.
 */

import { racks } from '../../src/audio/engine/racks';
import { escapeMarkup } from '../../src/core/escape-markup';

/** Gives the name of flow `flow`: `label` (the last one that the TAP knew), else its name in the list, else ''. Never an id. */
export function sourceName(flow: string, label: string): string {
  const knownLabel = label || racks.flows.find((candidate) => candidate.id === flow)?.label || '';
  return knownLabel === flow ? '' : knownLabel;
}

/** Tells if the list of flows is here and `flow` is not in it. Why: before the list comes, no source is gone. A flow
 *  without a ring yet (unborn) is in the list. */
export const sourceGone = (flow: string): boolean => racks.online && racks.flows.length > 0 && !racks.flows.some((candidate) => candidate.id === flow);

/**
 * Gives the option of a picked flow that the list does not have, and the tooltip of the selector ('' and '' when the list has it).
 *
 * Why: the screen has two lines of `cols` letters. The name takes the first and GONE the second, so GONE always shows.
 * The full name and the id are in the tooltip. Before the list comes, the name alone shows (… without a name).
 */
export function lostSource(flow: string, label: string, columns: number): { option: string; title: string } {
  if (!flow || racks.flows.some((candidate) => candidate.id === flow)) return { option: '', title: '' };
  const name = sourceName(flow, label), gone = sourceGone(flow);
  const text = gone ? `${name.slice(0, columns).trim()} GONE`.trim() : name || '…';
  return { option: `<option value="${escapeMarkup(flow)}" selected>${escapeMarkup(text)}</option>`, title: [name, flow].filter(Boolean).join(' · ') };
}
