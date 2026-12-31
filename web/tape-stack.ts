/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The name tapes of the channels, and the stack of old tapes below the top tape.
 *
 * Why a separate file: the tapes are kept in this browser, apart from the state of the TAP, and a new source changes
 * them. M470F.ts re-exports the public items. Used by: M470F.ts, index.ts, console-inserts.ts, src/modules/venue/set.ts.
 */

import { maskingTape, tapeStore } from '../../src/modules/masking-tape';
import { microphoneTape } from './mic-panel';
import { sourceName } from './lost-source';
import { racks } from '../../src/audio/engine/racks';
import { type FaderCh } from './faders';
import { escapeMarkup } from '../../src/core/escape-markup';

/** The names of the channels on their tapes, kept in this browser (both FADERS racks share them). The names from
 *  before the tapes (xtm.faders.names) carry over. */
export const names = (() => {
  const tapes = tapeStore('xtm.faders');
  if (!Object.keys(tapes.text).length) {
    try { Object.assign(tapes.text, JSON.parse(localStorage.getItem('xtm.faders.names') || '{}')); } catch { /* none */ }
  }
  return tapes;
})();

/**
 * One tape in the stack of a channel (user, 2026-12-10: "i changed the router name so the masking tape should go to a
 * new tape", "another piece of masking tape goes OVER the old one", "with a little bit of the old one there so the user
 * can go backward to the last source", "then on the right side is the new source", "so a user can stack inputs").
 *
 * A new source puts a new tape on top of the old one. Each old tape shows a strip on the left. A click on a strip goes
 * back to its source. UNSTACK in the label maker removes them. The newest is last. This browser keeps them
 * (xtm.faders.tapestack).
 */
export interface StackedTape { flow: string; label: string; text?: string; col?: string; ink?: string }
/** The storage keys: the stacks, and the last source seen on each channel. */
const STACK_KEY = 'xtm.faders.tapestack', FLOW_KEY = 'xtm.faders.tapeflow';
/** The maximum number of tapes kept below the top tape. */
export const STACK_MAXIMUM = 4;
/** Reads a JSON (JavaScript Object Notation) record from localStorage ({} on an error). */
const readJson = <Value,>(storageKey: string): Record<string, Value> => { try { return JSON.parse(localStorage.getItem(storageKey) || '{}') ?? {}; } catch { return {}; } };
/** Writes a JSON record to localStorage (nothing in a private window). */
const writeJson = (storageKey: string, value: unknown) => { try { localStorage.setItem(storageKey, JSON.stringify(value)); } catch { /* private window */ } };
/** Gives the stack of old tapes of channel n. */
export const tapeStack = (channelNumber: number): StackedTape[] => readJson<StackedTape[]>(STACK_KEY)[String(channelNumber)] ?? [];
/** Sets the stack of old tapes of channel n (at most `STACK_MAXIMUM`; empty removes it). */
export function setTapeStack(channelNumber: number, stack: StackedTape[]): void {
  const all = readJson<StackedTape[]>(STACK_KEY);
  if (stack.length) all[String(channelNumber)] = stack.slice(-STACK_MAXIMUM); else delete all[String(channelNumber)];
  writeJson(STACK_KEY, all);
}
/** Tells if a tape holds the start of its flow's id (98662B79-7725-43): the tapes of before XTM (Ward-Beck XTM console)#161 wrote it. */
const idTape = (text: string | undefined, flow: string): boolean => !!text && /^[0-9a-f]{8}-/i.test(flow) && text === flow.toUpperCase().slice(0, 16);
/**
 * Records the source of channel `c` now. A new source puts a new tape on top of the old one (with the name of the
 * source). A source that is already in the stack comes back to the top. Returns true when the tapes changed.
 *
 * Why: index.ts calls it before each render, so that the tapes follow the sources.
 */
export function stackSource(channel: FaderCh): boolean {
  const channelKey = String(channel.ch), flows = readJson<{ flow: string; label: string }>(FLOW_KEY), was = flows[channelKey];
  const name = sourceName(channel.flow, channel.label);
  if (was && was.flow === channel.flow) {
    if (!idTape(names.text[channelKey], channel.flow)) return false;
    if (name) names.text[channelKey] = name.toUpperCase().slice(0, 16); else delete names.text[channelKey];
    names.save();
    return true;
  }
  if (channel.flow && !name && !racks.flows.length) return false; // The list gives the name: wait for it.
  flows[channelKey] = { flow: channel.flow, label: channel.label };
  writeJson(FLOW_KEY, flows);
  if (!was) return false; // The first source seen: no tape to put a new tape on.
  const stack = tapeStack(channel.ch);
  stack.push({ flow: was.flow, label: was.label, text: names.text[channelKey], col: names.colours[channelKey], ink: names.ink[channelKey] });
  const back = stack.findIndex((tape) => tape.flow === channel.flow && tape !== stack[stack.length - 1]);
  if (back >= 0) {
    const [moved] = stack.splice(back, 1);
    if (moved.text) names.text[channelKey] = moved.text; else delete names.text[channelKey];
    if (moved.col) names.colours[channelKey] = moved.col; else delete names.colours[channelKey];
    if (moved.ink) names.ink[channelKey] = moved.ink; else delete names.ink[channelKey];
  } else {
    // The new tape shows the name of the new source (the item upstream that feeds it), never its id. With no name
    // known, it shows the name of the channel.
    const say = name.toUpperCase().slice(0, 16);
    if (say) names.text[channelKey] = say; else delete names.text[channelKey];
    delete names.colours[channelKey];
    delete names.ink[channelKey];
  }
  names.save();
  setTapeStack(channel.ch, stack);
  return true;
}
/** Gives the strips of the old tapes on the left (the oldest at the far left), then the top tape and the microphone sketch. */
export function stackedTapes(channelNumber: number, name: string): string {
  const under = tapeStack(channelNumber).slice(-STACK_MAXIMUM), tapeCount = under.length;
  const strips = under.map((tape, stripIndex) => {
    const one = { text: { u: idTape(tape.text, tape.flow) ? tape.label : tape.text || tape.label || '' }, colours: { u: tape.col ?? '' }, ink: { u: tape.ink ?? '' }, save() {} };
    return `<button type="button" class="mf-back" data-mf-back="${channelNumber}" data-mf-back-flow="${escapeMarkup(tape.flow)}" style="left:${stripIndex * 12}px" title="${escapeMarkup(`BACK: ${tape.label || tape.flow || 'nothing'}`)}">${
      maskingTape(one, 'u', '', { className: 'mf-name mf-under', seed: `${channelNumber}.${tape.flow}` }).replace(/ data-mtape="[^"]*"| role="button"| tabindex="0"| title="[^"]*"/g, '')}</button>`;
  }).join('');
  return `<div class="mf-tapes" style="--under:${tapeCount}">${strips}${maskingTape(names, String(channelNumber), name, { className: 'mf-name', attributes: ` data-mf-name="${channelNumber}"` })}${microphoneTape(channelNumber)}</div>`;
}
