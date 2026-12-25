/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The values that a placed channel takes from the placement: its name, its level, PAN, PUSH and PICK.
 *
 * Why a separate file: channel n is position n of the placement (user, 2026-12-09: "these channels should reflect the
 * placement names", "and the levels"). This job is apart from the drawing of the module. M470F.ts re-exports it.
 * Used by: M470F.ts, index.ts and console-inserts.ts (through M470F.ts).
 */

import { placement, placementLive } from '../../src/modules/venue/current';
import { PLACED, FADER_OFF, FADER_MAXIMUM, type FaderCh } from './faders';

/** Gives the live placement if channel n is one of its channels (25 … 48 are the user's own, never placed: user,
 *  2026-12-12). Why: a placed channel follows its position on the map. */
export const placedLive = (channelNumber: number) => (channelNumber <= PLACED ? placementLive() : null);
/** Gives the placement if channel n is one of its channels. Why: a change on the fader moves the position too. */
export const placed = (channelNumber: number) => (channelNumber <= PLACED ? placement() : null);
/** What the Tap had for each mapped channel at the last look. */
const atTap = new Map<number, { level: number; pan: number; push: number; pull: number }>();

/**
 * Moves the map with a channel when the Tap's fader, PAN, PUSH or PICK changes. Why: a mapped channel is drawn from the
 * map, so a change made at the Tap (automation playback, a snapshot recall, a control protocol, another window) left the
 * console standing still (user, 2026-12-25: "even when safe off it did not adjust the console"). The first look only
 * learns the values: opening a console moves nothing.
 */
export function followTap(channel: FaderCh): void {
  const now = { level: channel.level_db, pan: channel.pan, push: channel.push ?? 0, pull: channel.pull ?? 0 };
  const before = atTap.get(channel.ch);
  atTap.set(channel.ch, now);
  const place = placedLive(channel.ch);
  if (!place || !before) return;
  if (now.level !== before.level) place.setLevel(channel.ch, now.level <= FADER_OFF ? -60 : now.level);
  if (now.pan !== before.pan || now.push !== before.push) {
    const [across, depth] = place.xy(channel.ch), [far, near] = place.depth;
    place.setXY(channel.ch, now.pan !== before.pan ? now.pan : across, now.push !== before.push ? far + ((1 - now.push) * (near - far)) / 2 : depth);
  }
  if (now.pull !== before.pull) place.setZ?.(channel.ch, -now.pull);
}

/** Gives the level of the channel as the fader shows it: the level of position n of the placement (−60 off … +10, the
 *  top of the fader is +15), else the level of the channel (user, 2026-12-09: "these channels should reflect the
 *  placement names", "and the levels"). */
export function levelOf(channel: FaderCh): number {
  const placement = placedLive(channel.ch);
  if (!placement) return channel.level_db;
  const level = placement.level(channel.ch);
  return level <= -60 ? FADER_OFF : Math.min(FADER_MAXIMUM, level);
}
/** Gives PAN from position n of the placement (its x), else the PAN of the channel. Why: PAN follows the map. */
export function panOf(channel: FaderCh): number {
  const placement = placedLive(channel.ch);
  return placement ? Math.max(-1, Math.min(1, placement.xy(channel.ch)[0])) : channel.pan;
}
/** Gives PICK from position n of the placement (its height, the 3D STAGE), else the PICK of the channel. */
export function pullOf(channel: FaderCh): number {
  const placement = placedLive(channel.ch);
  // Past half way, the knob brings it down (user, 2026-12-09: "when past 50 % pull it should then start coming
  // downwards instead of upwards"). The knob is the height turned over: left of centre up, right of centre down.
  return placement?.z ? -placement.z(channel.ch) : channel.pull ?? 0;
}

/** Gives PUSH from position n of the placement (its depth, closer … away as −1 … +1), else the PUSH of the channel. */
export function pushOf(channel: FaderCh): number {
  const placement = placedLive(channel.ch);
  if (!placement) return channel.push ?? 0;
  const [far, near] = placement.depth, depthPosition = placement.xy(channel.ch)[1];
  return Math.max(-1, Math.min(1, 1 - (2 * (depthPosition - far)) / (near - far)));
}
/** Gives the depth on the placement for a PUSH (−1 closer … +1 away; user, 2026-12-09: "push away", "closer and
 *  away"). Why: PUSH moves the position on the map. */
export const depthOf = (push: number): number | null => {
  const placementNow = placement();
  return placementNow ? placementNow.depth[0] + ((1 - push) / 2) * (placementNow.depth[1] - placementNow.depth[0]) : null;
};
/** Gives the name of channel n: the name of position n of the placement, else channel n. */
export const channelName = (channelNumber: number): string => placed(channelNumber)?.name(channelNumber) || `CH ${channelNumber}`;
