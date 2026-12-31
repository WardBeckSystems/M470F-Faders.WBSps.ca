/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * What a GCA (Group Control Amplifier) master does to a strip on it: the strip is held while the group is shut, and its
 * GCA key carries a sign while the sum of its fader and the master is past an end of the range.
 *
 * Why: a member raised while its group is off is a surprise when the group returns (XTM (Ward-Beck XTM console) #440).
 * The mix of the Audio Tap multiplies the two gains: each fader stops at +15 decibels, but the sum does not. This file is
 * pure (no page, no Tap), so that test/group-state.test.mjs runs it without a browser. The pages refuse the move; the
 * Tap refuses nothing (surfaces, protocols, recall and automation still move a held channel).
 *
 * Used by: faders.ts (the redraw test), M470F.ts and gca.ts (the signs), index.ts (the hold), placed.ts (the level shown).
 */

import type { FaderCh, Gca } from './api-types';

/** At or below this level a group is shut: the last printed mark of the fader, 70 (−55 decibels of gain). */
export const GROUP_SHUT_DECIBELS = -55;
/** The top of a fader, decibels: the same as FADER_MAXIMUM of faders.ts (kept here so that this file imports no page code). */
export const GROUP_TOP_DECIBELS = 15;
/** The bottom of a fader, decibels: off, the same as FADER_OFF of faders.ts. */
export const GROUP_OFF_DECIBELS = -80;
/** The sign of a strip on a GCA: none, held (the group is shut), or its sum is above the top or below the bottom. */
export type GroupMark = 'none' | 'held' | 'above' | 'below';

/** Says whether a group is shut: its ON is off, or its level is at or below GROUP_SHUT_DECIBELS. */
export function groupIsShut(master: Pick<Gca, 'on' | 'level_db'>): boolean {
  return !master.on || master.level_db <= GROUP_SHUT_DECIBELS;
}

/** Gives the sum of the strip's fader and its master, decibels, as the Tap has them (not the level of the map). */
export function groupSum(channel: Pick<FaderCh, 'level_db'>, master: Pick<Gca, 'level_db'>): number {
  return channel.level_db + master.level_db;
}

/**
 * Gives the sign of a strip. `held` comes first. `above`: the sum is over the top. `below`: the sum is at the bottom or
 * under it while the fader itself is not off. No master (the strip is on no GCA): none.
 */
export function groupMark(channel: Pick<FaderCh, 'level_db'>, master: Pick<Gca, 'on' | 'level_db'> | null): GroupMark {
  if (!master) return 'none';
  if (groupIsShut(master)) return 'held';
  const sum = groupSum(channel, master);
  if (sum > GROUP_TOP_DECIBELS) return 'above';
  if (sum <= GROUP_OFF_DECIBELS && channel.level_db > GROUP_OFF_DECIBELS) return 'below';
  return 'none';
}

/** Gives decibels with their sign, one decimal only where there is one: +27, −81.5. */
const signed = (decibels: number): string => `${decibels > 0 ? '+' : decibels < 0 ? '−' : ''}${String(Math.abs(Math.round(decibels * 10) / 10))}`;

/**
 * Gives the words of a sign, with the numbers, for the title of the key that carries it: "On GCA 1 GUESTS: +27 decibels, 12 decibels
 * above the top" (the face writes the unit in short). `groupName` is the name of the master (its tape, or GCA n). No sign: an empty text.
 */
export function groupMarkWords(channel: Pick<FaderCh, 'level_db'>, master: Pick<Gca, 'on' | 'level_db'> | null, groupName: string): string {
  const mark = groupMark(channel, master);
  if (!master || mark === 'none') return '';
  if (mark === 'held') return `${groupName} is off. This fader is held until the group opens`;
  const sum = groupSum(channel, master);
  return mark === 'above'
    ? `On ${groupName}: ${signed(sum)} dB, ${signed(sum - GROUP_TOP_DECIBELS).replace('+', '')} dB above the top`
    : `On ${groupName}: ${signed(sum)} dB, at or below the bottom of the range (off)`;
}
