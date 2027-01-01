/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The values that a placed channel takes from the placement: its name, its level, PAN, PUSH and PICK.
 *
 * Why a separate file: channel n is position n of the placement (user, 2026-12-09: "these channels should reflect the
 * placement names", "and the levels"). This job is apart from the drawing of the module. M470F.ts re-exports it.
 * Used by: M470F.ts, index.ts and console-inserts.ts (through M470F.ts).
 */

import { placement, placementLive } from '../../src/modules/venue/current';
import { channelOffset } from '../../src/core/shows';
import { faders, PLACED, FADER_OFF, FADER_MAXIMUM, type FaderCh } from './faders';

/** Gives the live placement if channel n is one of its channels (25 … 48 are the user's own, never placed: user,
 *  2026-12-12). Why: a placed channel follows its position on the map. */
export const placedLive = (channelNumber: number) => (positionOf(channelNumber) ? placementLive() : null);
/** Gives the placement if channel n is one of its channels. Why: a change on the fader moves the position too. */
export const placed = (channelNumber: number) => (positionOf(channelNumber) ? placement() : null);
/**
 * The position of the placement that channel n is, or 0 for none. The 24 positions start at channel 1, or at the block
 * of the show on the air that is shown (src/core/shows.ts), so that a second show's placement does not reach the
 * channels of the first.
 */
export function positionOf(channelNumber: number): number {
  const position = channelNumber - channelOffset();
  return position >= 1 && position <= PLACED ? position : 0;
}
/** What the Tap had for each channel at the last look, when it last changed, and the wait for it to rest. */
const atTap = new Map<number, { level: number; pan: number; push: number; pull: number }>();
const changedAt = new Map<number, number>();
const resting = new Map<number, ReturnType<typeof setTimeout>>();
/** A channel that is still this long has come to rest, and the map takes its values. */
const REST_MILLISECONDS = 600;
/** For this long after a change the face shows the Tap, past any old answer of the map that is still on its way. */
const MOVING_MILLISECONDS = 1500;

/** True while the channel is being moved at the Tap. */
export const movingAtTap = (channelNumber: number): boolean => performance.now() - (changedAt.get(channelNumber) ?? -Infinity) < MOVING_MILLISECONDS;

/**
 * Follows a channel's fader, PAN, PUSH and PICK at the Tap (automation playback, a snapshot recall, a control protocol,
 * another window). While they move, the face shows the Tap's values; when they rest, the map takes them, one time.
 * Why: a mapped channel is drawn from the map, which stood still under playback, and writing the map at every step made
 * the fader jerk (user, 2026-12-25: "the animation of the fader is jery is there something overiding it"). The first
 * look only learns the values: opening a console moves nothing.
 */
export function followTap(channel: FaderCh): void {
  const now = { level: channel.level_db, pan: channel.pan, push: channel.push ?? 0, pull: channel.pull ?? 0 };
  const before = atTap.get(channel.ch);
  atTap.set(channel.ch, now);
  if (!before || (now.level === before.level && now.pan === before.pan && now.push === before.push && now.pull === before.pull)) return;
  changedAt.set(channel.ch, performance.now());
  clearTimeout(resting.get(channel.ch));
  resting.set(channel.ch, setTimeout(() => {
    const place = placedLive(channel.ch), last = atTap.get(channel.ch);
    if (!place || !last) return;
    place.setLevel(positionOf(channel.ch), last.level <= FADER_OFF ? -60 : last.level);
    const [across, depth] = place.position(positionOf(channel.ch)), [far, near] = place.depth;
    place.setPosition(positionOf(channel.ch), last.pan, last.push ? far + ((1 - last.push) * (near - far)) / 2 : depth);
    if (last.pull) place.setHeight?.(positionOf(channel.ch), -last.pull);
  }, REST_MILLISECONDS));
}

/** Gives the level of the channel as the fader shows it: the level of position n of the placement (−60 off … +10, the
 *  top of the fader is +15), else the level of the channel (user, 2026-12-09: "these channels should reflect the
 *  placement names", "and the levels"). */
export function levelOf(channel: FaderCh): number {
  // a held strip (its GCA (Group Control Amplifier) master is shut, XTM (Ward-Beck XTM console) #440) shows the Tap's level: the map cannot move it either
  const placement = (movingAtTap(channel.ch) || faders.held(channel) ? null : placedLive(channel.ch));
  if (!placement) return channel.level_db;
  const level = placement.level(positionOf(channel.ch));
  return level <= -60 ? FADER_OFF : Math.min(FADER_MAXIMUM, level);
}
/** Gives PAN from position n of the placement (its x), else the PAN of the channel. Why: PAN follows the map. */
export function panOf(channel: FaderCh): number {
  const placement = (movingAtTap(channel.ch) ? null : placedLive(channel.ch));
  return placement ? Math.max(-1, Math.min(1, placement.position(positionOf(channel.ch))[0])) : channel.pan;
}
/** Gives PICK from position n of the placement (its height, the 3D STAGE), else the PICK of the channel. */
export function pullOf(channel: FaderCh): number {
  const placement = (movingAtTap(channel.ch) ? null : placedLive(channel.ch));
  // Past half way, the knob brings it down (user, 2026-12-09: "when past 50 % pull it should then start coming
  // downwards instead of upwards"). The knob is the height turned over: left of centre up, right of centre down.
  return placement?.height ? -placement.height(positionOf(channel.ch)) : channel.pull ?? 0;
}

/** Gives PUSH from position n of the placement (its depth, closer … away as −1 … +1), else the PUSH of the channel. */
export function pushOf(channel: FaderCh): number {
  const placement = (movingAtTap(channel.ch) ? null : placedLive(channel.ch));
  if (!placement) return channel.push ?? 0;
  const [far, near] = placement.depth, depthPosition = placement.position(positionOf(channel.ch))[1];
  return Math.max(-1, Math.min(1, 1 - (2 * (depthPosition - far)) / (near - far)));
}
/** Gives the depth on the placement for a PUSH (−1 closer … +1 away; user, 2026-12-09: "push away", "closer and
 *  away"). Why: PUSH moves the position on the map. */
export const depthOf = (push: number): number | null => {
  const placementNow = placement();
  return placementNow ? placementNow.depth[0] + ((1 - push) / 2) * (placementNow.depth[1] - placementNow.depth[0]) : null;
};
/** Gives the name of channel n: the name of position n of the placement, else channel n. */
export const channelName = (channelNumber: number): string => placed(channelNumber)?.name(positionOf(channelNumber)) || `CH ${channelNumber}`;
