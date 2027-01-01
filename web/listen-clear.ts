/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * SOLO CLEAR, the one action behind every clear key of the console (XTM (Ward-Beck XTM console) issue 404): which
 * listen keys are lit, the words that name them, and the call that puts them all out.
 *
 * The keys are SOLO, PFL (pre-fader listen) and AFL (after-fader listen) of each channel. The Audio Tap clears them
 * with one POST, `{"listen_clear": true}`, under one lock. An older Tap refuses that body: the keys then go out one
 * by one, as before. SOLO SAFE and the mode of SOLO never change.
 *
 * Why a separate file: nothing here needs a page, so the check (tools/check-listen-clear.mjs) runs it alone.
 * Used by: faders.ts (the client), and through it the M524A, the M460 in the console and the monitor modules.
 */

import type { FaderCh } from './api-types';

/** The channels whose listen keys are lit, by their numbers. */
export interface ListenKeysLit {
  /** Some SOLO, PFL or AFL key is lit. */
  any: boolean;
  solo: number[];
  /** The channels with PFL lit. */
  beforeFader: number[];
  /** The channels with AFL lit. */
  afterFader: number[];
}

/** The listen keys of a channel, by their names in GET /api/faders. */
type ListenKeyName = 'solo' | 'pfl' | 'afl';
/** What this file reads of one channel of GET /api/faders: its number, and each listen key that the Tap has. */
type ListenChannel = Pick<FaderCh, 'ch'> & Partial<Pick<FaderCh, ListenKeyName>>;
/** What this file reads of GET /api/faders. `listen_clear`: the Tap's own lamp (an older Tap has none). */
export interface ListenState { channels: ListenChannel[]; listen_clear?: boolean }

/** Gives the channels whose listen keys are lit in `state`. */
export function listenKeysLit(state: ListenState): ListenKeysLit {
  const lit = (key: ListenKeyName) => state.channels.filter((channel) => channel[key]).map((channel) => channel.ch);
  const solo = lit('solo'), beforeFader = lit('pfl'), afterFader = lit('afl');
  return { any: state.listen_clear ?? (solo.length + beforeFader.length + afterFader.length > 0), solo, beforeFader, afterFader };
}

/**
 * Gives the words that name what is lit, in the order PFL, AFL, SOLO: `PFL 3, 7; SOLO 12`. '' when nothing is lit.
 * `inPlace`: the console is in the solo in place mode, so a SOLO reads SIP.
 */
export function listenWords(lit: ListenKeysLit, inPlace: boolean): string {
  const part = (name: string, channels: number[]) => (channels.length ? `${name} ${channels.join(', ')}` : '');
  return [part('PFL', lit.beforeFader), part('AFL', lit.afterFader), part(inPlace ? 'SIP' : 'SOLO', lit.solo)].filter(Boolean).join('; ');
}

/** Gives the name of a clear key for a tooltip and a screen reader: `SOLO CLEAR: PFL 3, 7; SOLO 12`. */
export function clearKeyName(keyName: string, lit: ListenKeysLit, inPlace: boolean): string {
  const words = listenWords(lit, inPlace);
  return words ? `${keyName}: ${words}` : `${keyName}: no SOLO, PFL or AFL is on`;
}

/** The call that this file sends with: `fetch` of the page, or the stand-in of a test. */
type Send = (address: string, request: { method: string; headers: Record<string, string>; body: string }) => Promise<{ ok: boolean }>;

/**
 * Puts every SOLO, PFL and AFL key out: one POST `{"listen_clear": true}` to `address` (…/api/faders). When the Tap
 * refuses that body (an older Tap), each lit key of `lit` goes out with its own POST. Gives true when the Tap took the
 * clear, false when it did not answer or refused a key.
 *
 * Why: one press always clears, whatever the age of the Tap; and the lamp follows the Tap, never the press.
 */
export async function clearListenKeys(address: string, lit: ListenKeysLit, send: Send): Promise<boolean> {
  const post = (body: Record<string, unknown>) => send(address, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
  let answer: { ok: boolean };
  try {
    answer = await post({ listen_clear: true });
  } catch {
    return false;
  }
  if (answer.ok) return true;
  const litBy: [ListenKeyName, number[]][] = [['solo', lit.solo], ['pfl', lit.beforeFader], ['afl', lit.afterFader]];
  const keys = litBy.flatMap(([key, channels]) => channels.map((channelNumber) => ({ ch: channelNumber, [key]: false })));
  try {
    const answers = await Promise.all(keys.map(post));
    return answers.every((each) => each.ok);
  } catch {
    return false;
  }
}
