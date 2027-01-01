/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The input of a strip that is heard now, for the readers outside the faces (XTM (Ward-Beck XTM console) #429).
 *
 * A strip has two inputs. What a reader wants of a strip (its source, the name of it, its microphone) is that of the
 * input in use: input 2 while it is picked, or while the strip fell back to it. A reply of an Audio Tap from before
 * the second input has no `input_in_use`: then it is input 1.
 *
 * A strip on playback (REPLAY, XTM #430: `replay` true) hears no input: its source is the playback flow of the
 * recorder, its name is PLAYBACK, and no microphone of it is live.
 *
 * Why a separate file: it has no import and reads no state, so a view, a tool and a test can all use it.
 * Used by: src/views/onair/onair-state.ts, src/views/onair/onair-feed.ts, src/views/xtm/lib/pool-manager.ts,
 * src/core/placement-console.ts, second-input.ts, test/second-input.test.mjs.
 */

/** The parts of a strip of GET /api/faders that say what it hears. */
export interface StripInputs {
  flow?: string;
  label?: string;
  input_in_use?: number;
  second?: { flow?: string; label?: string };
  /** On playback now, and the playback flow (an older Audio Tap has neither). */
  replay?: boolean;
  replay_flow?: string;
}

/** The storage key of the microphones picked on each input, by the number of the strip (mic-panel.ts). */
export const MICROPHONE_KEYS: Record<1 | 2, string> = { 1: 'xtm.faders.mics', 2: 'xtm.faders.microphones.second' };

/** Gives the input that the strip hears now. */
export const inputInUse = (strip: StripInputs): 1 | 2 => (strip.input_in_use === 2 && strip.second ? 2 : 1);
/** Tells if the strip is on playback: it plays the recording, not an input. */
export const onPlayback = (strip: StripInputs): boolean => strip.replay === true;
/** Gives the flow that the strip hears now ('' for none): the playback flow, else the flow of the input in use. */
export const flowInUse = (strip: StripInputs): string => (onPlayback(strip) ? strip.replay_flow : inputInUse(strip) === 2 ? strip.second!.flow : strip.flow) ?? '';
/** Gives the name of the flow that the strip hears now ('' for none): PLAYBACK for a strip on playback. */
export const labelInUse = (strip: StripInputs): string => (onPlayback(strip) ? 'PLAYBACK' : inputInUse(strip) === 2 ? strip.second!.label : strip.label) ?? '';

/** The numbers of the strips with a microphone picked, for each input. */
export interface MicrophoneStrips { first: readonly number[]; second: readonly number[] }

/** Gives the strips with a microphone picked on each input, from the two stored texts (null: nothing stored). */
export function microphoneStrips(first: string | null, second: string | null): MicrophoneStrips {
  const numbers = (stored: string | null): number[] => {
    try { return Object.keys(JSON.parse(stored || '{}')).map(Number); } catch { return []; }
  };
  return { first: numbers(first), second: numbers(second) };
}

/** Tells if the input that the strip hears now has a microphone picked. A strip on playback hears no microphone. */
export const hearsMicrophone = (strip: StripInputs & { 'ch': number }, microphones: MicrophoneStrips): boolean =>
  !onPlayback(strip) && (inputInUse(strip) === 2 ? microphones.second : microphones.first).includes(strip.ch);

/**
 * Gives the two trims after input `input` moves to `value`: with LINK, the other trim moves by the same step, and both
 * stop when either reaches an end of `limits`, so the offset between them stays.
 *
 * Why in the page: the TAP does not link the trims (a recall of both would shift them); the face sends both in one POST.
 */
export function linkedTrims(trims: [number, number], input: 1 | 2, value: number, linked: boolean, limits: { minimum: number; maximum: number }): [number, number] {
  const moved = input - 1, other = 1 - moved, after: [number, number] = [trims[0], trims[1]];
  if (!linked) { after[moved] = value; return after; }
  const step = Math.max(limits.minimum - Math.min(...trims), Math.min(limits.maximum - Math.max(...trims), value - trims[moved]!));
  after[moved] = trims[moved]! + step;
  after[other] = trims[other]! + step;
  return after;
}
