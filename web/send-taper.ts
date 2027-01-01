/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The arithmetic of a fader's taper, and the taper of a send fader of the auxiliary sends bucket.
 *
 * Why: a send on a fader reads true decibels, +10 at the top, 0 three quarters up and off at the bottom, as the send
 * knobs and the M479 do (XTM (Ward-Beck XTM console) #431). Its 0 is higher than unity on a channel fader and its scale
 * has other numbers, so a send is not taken for a channel level. The channel faders (faders.ts) use the same two
 * functions with their own taper. This file is pure, so test/send-taper.test.mjs runs it without a browser.
 *
 * Used by: faders.ts (the channel taper), auxiliary-sends.ts (the send faders).
 */

/** A taper: pairs of a level in decibels and the place of the cap, 0 bottom … 1 top, from the top down. */
export type Taper = readonly (readonly [number, number])[];

/** Gives the place of the cap for a level on a taper: 0 bottom … 1 top. A level past an end stands at that end. */
export function taperPosition(taper: Taper, decibels: number): number {
  const clamped = Math.max(taper[taper.length - 1][0], Math.min(taper[0][0], decibels));
  for (let taperIndex = 1; taperIndex < taper.length; taperIndex++) {
    const [decibelsBelow, positionBelow] = taper[taperIndex - 1], [decibelsAbove, positionAbove] = taper[taperIndex];
    if (clamped >= decibelsAbove) return positionAbove + ((clamped - decibelsAbove) / (decibelsBelow - decibelsAbove)) * (positionBelow - positionAbove);
  }
  return 0;
}

/** Gives the level for a place of the cap on a taper, to 0.5 decibels. The bottom is the taper's last level (off). */
export function taperDecibels(taper: Taper, position: number): number {
  const clamped = Math.max(0, Math.min(1, position));
  for (let taperIndex = 1; taperIndex < taper.length; taperIndex++) {
    const [decibelsBelow, positionBelow] = taper[taperIndex - 1], [decibelsAbove, positionAbove] = taper[taperIndex];
    if (clamped >= positionAbove) return Math.round((decibelsAbove + ((clamped - positionAbove) / (positionBelow - positionAbove)) * (decibelsBelow - decibelsAbove)) * 2) / 2;
  }
  return taper[taper.length - 1][0];
}

/** The range of a send, decibels: the same as AUXILIARY_OFF and AUXILIARY_MAXIMUM of faders.ts (kept here so that this file imports no page code). */
export const SEND_OFF = -60, SEND_MAXIMUM = 10;
/** The taper of a send fader: +10 at the top, 0 three quarters up, then closer marks down to off at the bottom. */
export const SEND_TAPER: [number, number][] = [
  [SEND_MAXIMUM, 1], [5, 0.875], [0, 0.75], [-5, 0.645], [-10, 0.54], [-20, 0.39], [-30, 0.26], [-40, 0.15], [-50, 0.06], [SEND_OFF, 0],
];
/** The marks printed beside a send fader: true decibels, and off at the bottom. */
export const SEND_MARKS: [number, string][] = [[10, '+10'], [5, '5'], [0, '0'], [-5, '5'], [-10, '10'], [-20, '20'], [-30, '30'], [-40, '40'], [-50, '50'], [SEND_OFF, '∞']];

/** Gives the place of the cap of a send fader for a level: 0 bottom (off) … 1 top (+10). */
export function sendFaderPosition(decibels: number): number {
  return taperPosition(SEND_TAPER, decibels);
}

/** Gives the level of a send for a place of its cap, to 0.5 decibels. The bottom is off. */
export function sendFaderDecibels(position: number): number {
  return taperDecibels(SEND_TAPER, position);
}

/** The level of a send under its wire name. */
export type SendLevel = { [wireName in 'level_db']: number };
/** One auxiliary send, as far as its fader needs it. */
export type SendState = SendLevel & { on?: boolean };

/** Says whether a send feeds its bus: it is ON and above off. Why: the same rule as the mix of the Audio Tap (`send_live`). */
export const sendFeeds = (send: SendState): boolean => send.on !== false && send.level_db > SEND_OFF;

/** Gives where the cap of a send stands: at its level while it feeds, at the bottom while it is off or at off. */
export const sendCapPosition = (send: SendState): number => (sendFeeds(send) ? sendFaderPosition(send.level_db) : 0);

/**
 * Gives what a move of a send's cap writes. A cap moved up from an off send switches the send on in the same change;
 * a cap at the bottom writes off level and leaves ON as it is.
 */
export function sendOfCap(position: number, send: SendState): SendLevel & { on?: true } {
  const level = sendFaderDecibels(position);
  return send.on === false && level > SEND_OFF ? { level_db: level, on: true } : { level_db: level };
}

/** Gives a send level as its scale reads it: "+4.5 decibels", "0 decibels", "−12 decibels", "OFF". */
export const sendMark = (decibels: number): string => (decibels <= SEND_OFF ? 'OFF' : `${decibels > 0 ? '+' : decibels < 0 ? '−' : ''}${Math.abs(decibels)} dB`);
