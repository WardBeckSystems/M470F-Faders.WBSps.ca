/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The second input of a strip on its faces (XTM (Ward-Beck XTM console) #429): the key IN 1 / IN 2, what the source
 * window and SENS show, and the linked trims.
 *
 * - The key names the input that is heard. A press picks the other one: the TAP fades between them in 10 milliseconds,
 *   and the equaliser, the dynamics, the fader and the routes stay.
 * - The source window and SENS of the strip show the input that the key names, and change that input.
 * - With no second source the key is dim, and a press opens the circuit board of the strip, where INPUT 2 is set
 *   (second-input-board.ts).
 * - Fallen back (FALL BACK on, input 1 silent): the key reads IN 2 with the watch sign.
 * - An Audio Tap from before the second input has no `second` in its reply: then no key shows.
 *
 * Why a separate file: M470F.ts and index.ts are the faces of every strip; this is one feature of them.
 * Used by: M470F.ts, index.ts, second-input-board.ts.
 */

import { announce } from '../../src/app/announce';
import { faders, SENSITIVITY_MINIMUM, SENSITIVITY_MAXIMUM, type FaderCh } from './faders';
import { linkedTrims, onPlayback } from './input-in-use';

/** Tells if the TAP of this channel has the second input. Why: an older TAP has no `second` in its reply. */
export const hasSecondInput = (channel: FaderCh): boolean => (channel as Partial<FaderCh>).second !== undefined;
/** Gives the input that is heard, which the key names: 2 when it is picked, or when the strip fell back to it. */
export const shownInput = (channel: FaderCh): 1 | 2 => (hasSecondInput(channel) && channel.input_in_use === 2 ? 2 : 1);
export { onPlayback };
/** Gives the flow that the source window stands for: the playback flow of a strip on playback, else the flow of the input that the key names. */
export const shownFlow = (channel: FaderCh): string => (onPlayback(channel) ? channel.replay_flow : shownInput(channel) === 2 ? channel.second.flow : channel.flow);
/** Gives the last known name and the SENSITIVITY of the input that the key names. */
export const shownLabel = (channel: FaderCh): string => (shownInput(channel) === 2 ? channel.second.label : channel.label);
export const shownSensitivity = (channel: FaderCh): number => (shownInput(channel) === 2 ? channel.second.sens_db : channel.sens_db) ?? 0;
/** Tells if the strip fell back to input 2: input 1 is picked, and input 2 is heard. */
export const fellBack = (channel: FaderCh): boolean => hasSecondInput(channel) && channel.input === 1 && channel.input_in_use === 2;

/**
 * Gives the key IN 1 / IN 2 of a strip ('' with a TAP from before the second input, and '' with no TAP: the key is
 * made when the TAP first answers, so the launch of the console builds no control that nobody can use yet).
 *
 * `data-input`: the input that is heard. `data-second`: "none" with no second source (dim). `data-state="watch"`: fallen back.
 */
export function inputKey(channel: FaderCh): string {
  if (!faders.online || !hasSecondInput(channel)) return '';
  const shown = shownInput(channel), none = !channel.second.flow, watch = fellBack(channel);
  const title = !faders.online ? 'Start the Ward-Beck Audio Tap: it does the mixing'
    : none ? 'INPUT 2 has no source: push to open the board of this strip and give it one'
    : watch ? 'FALL BACK: input 1 is silent, input 2 is heard. Push: stay on input 2'
    : `Input ${shown} is heard. Push: fade to input ${3 - shown} (EQ, dynamics, fader and routes stay)`;
  return `<button type="button" class="mf-input-key" data-mf-key="input" data-input="${shown}"${none ? ' data-second="none"' : ''}${watch ? ' data-state="watch"' : ''} aria-label="Input ${shown} of 2, channel ${channel.ch}" title="${title}"${faders.online ? '' : ' aria-disabled="true"'}>IN ${shown}</button>`;
}

/**
 * Handles a press of the key of channel `channelNumber`: picks the other input, or opens the board when input 2 has no
 * source (`openBoard`).
 */
export function pressInputKey(channelNumber: number, openBoard: () => void): void {
  const channel = faders.ch(channelNumber);
  if (!hasSecondInput(channel)) return;
  if (!channel.second.flow) { openBoard(); return; }
  if (!faders.online) return;
  // Fallen back: the press keeps input 2 by hand. Else it picks the other input.
  const pick = fellBack(channel) ? 2 : 3 - shownInput(channel);
  faders.set({ ch: channelNumber, input: pick });
  announce(`Channel ${channelNumber}: input ${pick}`);
}

/** Sets the source of the input that the key of the channel names. Why: the source window shows that input. */
export function setShownSource(channelNumber: number, flow: string): void {
  const channel = faders.ch(channelNumber);
  if (shownInput(channel) === 2) faders.set({ ch: channelNumber, second: { flow } });
  else faders.set({ ch: channelNumber, flow });
}

/** Sets the SENSITIVITY of input `input` of a channel (the input that its key names when none is given), with LINK. */
export function setSensitivity(channelNumber: number, value: number, input?: 1 | 2): void {
  const channel = faders.ch(channelNumber);
  if (!hasSecondInput(channel)) { faders.set({ ch: channelNumber, sens_db: value }); return; }
  const moved = input ?? shownInput(channel);
  const [first, second] = linkedTrims([channel.sens_db ?? 0, channel.second.sens_db], moved, value, channel.trims_linked && !!channel.second.flow, { minimum: SENSITIVITY_MINIMUM, maximum: SENSITIVITY_MAXIMUM });
  if (first !== (channel.sens_db ?? 0) && second !== channel.second.sens_db) faders.set({ ch: channelNumber, sens_db: first, second: { sens_db: second } });
  else if (moved === 2) faders.set({ ch: channelNumber, second: { sens_db: second } });
  else faders.set({ ch: channelNumber, sens_db: first });
}
