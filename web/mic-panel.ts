/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The microphone of the M470R: its catalogue, the microphone of each channel, and its part of the circuit board.
 *
 * Why: the user asked for it (user, 2026-12-06: "on the M470R a microphone editor when the M470R is opened up",
 * `"inside I want to see the mic type"`, "and I want to see the maker and model", "all of these microphones from
 * like.audio … to be referenced and available"). Hold the model number of the M470R (or push TRANSDUCER): its circuit
 * board (src/modules/module-board.ts) has:
 *
 * - CIRCUIT: the microphone drawn in silk screen, with its polar pattern on it. The drawings come from the
 *   XTM's microphones/ folder (render.ts: body + pattern), through the XTM (Ward-Beck XTM console) shell
 *   (src/modules/mic-drawings.ts).
 * - SETTINGS: MAKER and MODEL (BACK / NEXT rings; a click on the screen lists all), its TYPE, and its PATTERN (a ring
 *   of the patterns of the microphone when it has more than one).
 *
 * The catalogue is public/microphones.json (tools/build-mics.mjs makes it from microphones/microphones.json of the XTM). The face gets it the first time a microphone panel opens. This browser keeps the microphone of each channel, as its
 * name. Used by: index.ts, tape-stack.ts, src/modules/venue/editor.ts.
 *
 * A strip has two inputs (XTM #429), and each has its own microphone: input 1 under `xtm.faders.mics` (as before the
 * second input), input 2 under `xtm.faders.microphones.second`. A function without `input` means input 1.
 */

import { stepHtml, paintStep, stepScreenClick, type StepOption } from '../../src/views/xtm/lib/dot-step';
import { boardChanged, type Extra } from '../../src/modules/board-parts';
import { renderPatterns, BODIES, PATTERNS } from '../../src/modules/mic-drawings';
import { escapeMarkup } from '../../src/core/escape-markup';

/** Gives the SVG (Scalable Vector Graphics) of `name` from a set of drawings. Why: the bodies and the patterns are found by their file names. */
const svgOf = (set: Record<string, string>, name: string) => Object.entries(set).find(([path]) => path.endsWith(`/${name}.svg`))?.[1];

/** One microphone: maker, model, type (DYNAMIC, CONDENSER …), tube, its drawing and its patterns. */
export interface Microphone { maker: string; model: string; type: string; tube: boolean; body: string; patterns: string[] }
/** The catalogue file: the makers, then each microphone as a row. */
interface Catalogue { makers: string[]; mics: [maker: number, model: string, type: string, tube: 0 | 1, body: string, patterns: string[]][] }

/** The catalogue when it is in (null before). */
let catalogue: Microphone[] | null = null;
/** The fetch of the catalogue (null before the first call). */
let loading: Promise<void> | null = null;
/** Gets the catalogue once, and calls `then` when it is in. Why: the panels and the tapes need it, but only when shown. */
export function loadMicrophones(then: () => void): void {
  if (catalogue) return;
  loading ??= fetch(`${import.meta.env.BASE_URL}microphones.json`).then((response) => response.json() as Promise<Catalogue>)
    .then((file) => { catalogue = file.mics.map(([makerIndex, model, type, tube, body, patterns]) => ({ maker: file.makers[makerIndex]!, model, type, tube: !!tube, body, patterns })); })
    .catch(() => { catalogue = []; });
  void loading.then(then);
}
/** Gives each maker in the catalogue. */
const makers = () => [...new Set((catalogue ?? []).map((microphone) => microphone.maker))];
/** Gives each microphone of `maker`. */
const modelsOf = (maker: string) => (catalogue ?? []).filter((microphone) => microphone.maker === maker);

/** The storage key of the microphone of each channel, kept in this browser (both FADERS racks share it). */
const KEY = 'xtm.faders.mics';
/** The microphone of a channel: maker, model and pattern. */
export interface Chosen { maker: string; model: string; pattern?: string }
/** The storage key of the microphone on input 2 of each channel. */
const SECOND_KEY = 'xtm.faders.microphones.second';
/** One of the two inputs of a strip. */
export type InputNumber = 1 | 2;
/** Reads the microphones of a storage key. */
const stored = (key: string): Record<string, Chosen> => { try { return JSON.parse(localStorage.getItem(key) || '{}'); } catch { return {}; } };
/** The microphone of each channel, by channel number: of input 1, and of input 2. */
const FIRST_CHOSEN: Record<string, Chosen> = stored(KEY), SECOND_CHOSEN: Record<string, Chosen> = stored(SECOND_KEY);
/** Gives the microphones of input `input`, by channel number. */
const chosenOn = (input: InputNumber): Record<string, Chosen> => (input === 2 ? SECOND_CHOSEN : FIRST_CHOSEN);
/** Writes the microphones to localStorage. */
const save = () => {
  try {
    localStorage.setItem(KEY, JSON.stringify(FIRST_CHOSEN));
    // The key of input 2 is written only once a strip has a microphone there.
    if (Object.keys(SECOND_CHOSEN).length || localStorage.getItem(SECOND_KEY) !== null) localStorage.setItem(SECOND_KEY, JSON.stringify(SECOND_CHOSEN));
  } catch {}
};
/** Sets the microphone of channel n from another place (the channel editor of the placement, src/modules/venue/editor.ts). Null clears it. */
export function setMicrophone(channelNumber: number, chosen: Chosen | null, input: InputNumber = 1): void {
  if (chosen && chosen.maker && chosen.model) chosenOn(input)[channelNumber] = chosen; else delete chosenOn(input)[channelNumber];
  save();
}
/** Gives the microphone of channel n (maker, model, pattern), also before the catalogue is in. */
export const chosenOf = (channelNumber: number, input: InputNumber = 1): Chosen | null => chosenOn(input)[channelNumber] ?? null;
/** Gives the whole catalogue after loadMicrophones ([] before). */
export const microphoneCatalogue = (): Microphone[] => catalogue ?? [];
/** Tells if a channel has a microphone. Then the catalogue loads at once, for the sketches on the scribble strips. */
export const anyMicrophone = (): boolean => Object.keys(FIRST_CHOSEN).length + Object.keys(SECOND_CHOSEN).length > 0;
/** Gives the microphone of channel n from the catalogue, with its pattern (cardioid or the first one by default), or null. */
export function microphoneOf(channelNumber: number, input: InputNumber = 1): (Microphone & { pattern: string }) | null {
  const chosen = chosenOn(input)[channelNumber];
  const microphone = chosen && (catalogue ?? []).find((candidate) => candidate.maker === chosen.maker && candidate.model === chosen.model);
  if (!microphone) return null;
  return { ...microphone, pattern: chosen.pattern && microphone.patterns.includes(chosen.pattern) ? chosen.pattern : (microphone.patterns.includes('cardioid') ? 'cardioid' : microphone.patterns[0] ?? '') };
}

/** Gives the TYPE text of a microphone (TUBE for a tube microphone). */
const TYPE = (microphone: Microphone) => (microphone.tube ? 'TUBE' : microphone.type.toUpperCase());
/** The names of the polar patterns on the screens. */
const PATTERN_NAME: Record<string, string> = {
  omni: 'OMNI', 'wide-cardioid': 'WIDE CARDIOID', cardioid: 'CARDIOID', supercardioid: 'SUPER CARDIOID',
  hypercardioid: 'HYPER CARDIOID', 'figure-8': 'FIGURE 8', hemispherical: 'HEMI SPHERE', shotgun: 'SHOTGUN',
  multi: 'MULTI PATTERN', xy: 'X/Y STEREO', blumlein: 'BLUMLEIN', ms: 'M/S STEREO', binaural: 'BINAURAL',
};
/** Gives the screen name of a polar pattern. */
export const patternName = (pattern: string) => PATTERN_NAME[pattern] ?? pattern.toUpperCase();

/** Gives the drawing of the microphone in silk screen, with its pattern on it: the chosen pattern solid, the other patterns faint behind. */
function drawing(channelNumber: number, microphone: (Microphone & { pattern: string }) | null): string {
  if (!microphone) return '<div class="mic-none">PICK A MAKER AND MODEL</div>';
  const body = svgOf(BODIES, microphone.body);
  if (!body) return '';
  const patternDrawings = [microphone.pattern, ...microphone.patterns.filter((pattern) => pattern !== microphone.pattern)].map((patternName) => svgOf(PATTERNS, patternName)).filter(Boolean);
  return (renderPatterns as (bodyDrawing: string, patternDrawings: string[], options?: object) => string)(body, patternDrawings as string[], { idPrefix: 'mic470' });
}

/** Gives a sketch of the microphone of the channel in ballpoint on its scribble strip (user, 2026-12-10: "if a transducer has
 *  been chosen it should draw it on the scribble"): its body and its pattern, small, at the right of the tape. Nothing
 *  if there is no microphone. */
export function microphoneTape(channelNumber: number, input: InputNumber = 1): string {
  const microphone = microphoneOf(channelNumber, input);
  if (!microphone) return '';
  const body = svgOf(BODIES, microphone.body), pattern = svgOf(PATTERNS, microphone.pattern);
  if (!body) return '';
  return `<span class="mf-tape-mic" aria-hidden="true" title="${escapeMarkup(`${microphone.maker} ${microphone.model} · ${patternName(microphone.pattern)}`)}">${(renderPatterns as (bodyDrawing: string, patternDrawings: string[], options?: object) => string)(body, pattern ? [pattern] : [], { idPrefix: `mtape${channelNumber}` })}</span>`;
}

/** Gives a screen as large as a ring screen, without steps: what the microphone is (TYPE, or its one PATTERN). */
const shown = (title: string, id: string) =>
  `<div class="wbs-mod-grp dm-step mic-ro" data-title="${title}" data-step="${id}"><span class="dm-step-scr"></span></div>`;

/** Gives what the M470R of channel n adds to its circuit board: the drawing of the microphone on CIRCUIT, its rings on SETTINGS.
 *  `inputShown`: the input whose microphone it is now (the input that the key IN 1 / IN 2 of the strip names). */
export function microphoneExtra(channelNumber: number, inputShown: () => InputNumber = () => 1): Extra {
  return {
    params: true,
    parts() {
      loadMicrophones(boardChanged);
      const input = inputShown(), microphone = microphoneOf(channelNumber, input);
      const name = `${channelNumber > 8 ? 'ST' : 'CH'} ${channelNumber}${input === 2 ? ' input 2' : ''}`;
      return {
        circuit: `<div class="mic-draw">${drawing(channelNumber, microphone)}</div>`,
        settings: `<div class="mic-set mic-rings">
        ${stepHtml('MAKER', 'maker', `${name} microphone maker`)}
        ${stepHtml('MODEL', 'model', `${name} microphone model`)}
        ${shown('TYPE', 'type')}
        ${(microphone?.patterns.length ?? 0) > 1 ? stepHtml('PATTERN', 'pattern', `${name} polar pattern`) : shown('PATTERN', 'pattern')}
      </div>`,
      };
    },
    drawn: (root) => paintMicrophonePanel(root, channelNumber, inputShown()),
    wire: (root) => root.addEventListener('click', (clickEvent) => microphoneClick(clickEvent, channelNumber, () => { boardChanged(); paintMicrophonePanel(root, channelNumber, inputShown()); }, inputShown())),
  };
}

/** Gives a name on the two rows of eight of a screen: whole words where they fit, a longer word with a hyphen
 *  (CONDENSER → CONDEN- / SER, SENNHEISER → SENNHEI- / SER). A word never breaks without a hyphen. */
export function rowsOfEight(text: string): [string, string] {
  const out: string[] = [];
  let line = '';
  for (let word of text.toUpperCase().split(/\s+/).filter(Boolean)) {
    while (word) {
      const room = line ? 8 - line.length - 1 : 8;
      if (word.length <= room) { line = line ? `${line} ${word}` : word; word = ''; }
      else if (line) { out.push(line); line = ''; }
      else { out.push(`${word.slice(0, 7)}-`); word = word.slice(7); }
    }
  }
  if (line) out.push(line);
  return [out[0] ?? '', out[1] ?? ''];
}
/** Gives the ring options of a list of names. */
const asOptions = (names: string[], name = (text: string) => text): StepOption[] => names.map((entry) => [entry, name(entry), undefined, rowsOfEight(name(entry))] as const);
/** Gives the options of ring `step` (maker, model, pattern) for channel n. */
const ringsOf = (channelNumber: number, step: string, input: InputNumber = 1): StepOption[] => {
  const chosen = chosenOn(input)[channelNumber], microphone = microphoneOf(channelNumber, input);
  if (step === 'maker') return asOptions(makers());
  if (step === 'model') return asOptions(modelsOf(chosen?.maker ?? makers()[0] ?? '').map((model) => model.model));
  return asOptions(microphone?.patterns ?? [], patternName);
};

/** Paints the screens with the microphone of the channel. Call it after the parts are drawn. */
export function paintMicrophonePanel(element: HTMLElement, channelNumber: number, input: InputNumber = 1): void {
  const chosen = chosenOn(input)[channelNumber], microphone = microphoneOf(channelNumber, input);
  for (const group of element.querySelectorAll<HTMLElement>('.mic-set .dm-step')) {
    const step = group.dataset.step!;
    if (group.classList.contains('mic-ro')) {
      const value = !microphone ? '-' : step === 'type' ? TYPE(microphone) : patternName(microphone.pattern);
      paintStep(group, [[value, value, undefined, rowsOfEight(value)]], value, () => ({}), !!microphone);
      continue;
    }
    const current = step === 'maker' ? chosen?.maker ?? '' : step === 'model' ? chosen?.model ?? '' : microphone?.pattern ?? '';
    const options = ringsOf(channelNumber, step, input);
    // The catalogue is not in yet (or a maker has no models): one blank state. The ring cannot step.
    paintStep(group, options.length ? options : [['', '-']], current,(value) => ({ 'mic-step': step, 'mic-val': value }), !!microphone);
  }
}


/** Handles a click on the microphone boards: a ring step or the list of a screen. True if the click was for the microphone. */
export function microphoneClick(clickEvent: Event, channelNumber: number, redraw: () => void, input: InputNumber = 1): boolean {
  const chosen = chosenOn(input);
  if ((clickEvent.target as HTMLElement).closest('.mic-ro')) return true; // What the microphone is: nothing to choose.
  if (stepScreenClick(clickEvent, (group) => ringsOf(channelNumber, group.dataset.step!, input), (screenGroup, value) => ({ 'mic-step': screenGroup.dataset.step!, 'mic-val': value }))) return true;
  const key = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mic-step]');
  if (!key || !key.closest('.mic-set')) return false;
  const value = key.dataset.micVal!, step = key.dataset.micStep!;
  if (step === 'maker') chosen[channelNumber] = { maker: value, model: modelsOf(value)[0]?.model ?? '' };
  else if (step === 'model') chosen[channelNumber] = { maker: chosen[channelNumber]?.maker ?? makers()[0] ?? '', model: value };
  else if (chosen[channelNumber]) chosen[channelNumber]!.pattern = value;
  save();
  redraw();
  return true;
}
