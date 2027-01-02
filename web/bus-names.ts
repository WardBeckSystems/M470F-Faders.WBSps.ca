/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The masking tapes of the sub-groups and of the auxiliary buses: the names that the user writes on them.
 *
 * Why a separate file: the faces of SUMMING, the insert racks of the sub-groups and the small meters under the main bar
 * meter (src/app/bus-meters.ts) show the same tapes, so they use one store.
 */
import { tapeStore } from '../../src/modules/masking-tape';
import type { Faders } from './faders';

/** The names of the sub-groups on their tapes, kept in this browser. */
export const subGroupNames = tapeStore('xtm.summing');
/** The auxiliary tapes of the M479 (user, 2026-12-10: `"masking tape below the aux silk"`). */
export const auxiliaryNames = tapeStore('xtm.summing.aux');
/** What the tape of a sub-group shows while nothing is written on it. */
export const subGroupFallback = (group: Pick<Faders['groups'][number], 'group' | 'label'>): string => (group.label ? group.label.toUpperCase().slice(0, 12) : `GROUP ${group.group}`);
