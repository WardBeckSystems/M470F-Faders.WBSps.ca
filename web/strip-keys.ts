/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The keys and the text helpers of the fader modules: the lamp key, the wink keys, the HTML (HyperText Markup Language) escape and the decibels text.
 *
 * Why a separate file: the M470F, the M470R, the M473 and the INSERT key use the same keys. M470F.ts re-exports them.
 * Used by: M470F.ts, insert-return.ts, tape-stack.ts, summing.ts (through M470F.ts).
 */

import { faders } from './faders';

/** Escapes text for HTML. Why: flow labels and names go into the HTML. */
export const escapeHtml = (value: unknown): string => String(value ?? '').replace(/[&<>"]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[character]!));
/** Gives a level as text: OFF at or below `off`, else ±n.n decibels. Why: the titles of the controls. */
export const decibelsText = (value: number, off: number) => (value <= off ? 'OFF' : `${value > 0 ? '+' : ''}${value.toFixed(1)} dB`);

/** Gives a square lamp key. Why: SOLO uses it. */
export const key = (attributes: string, lit: boolean, colour: string, label: string, title: string) =>
  `<button type="button" class="mf-key ir-led ir-led-sq ir-led-${colour}${lit ? ' lit' : ''}" ${attributes} aria-pressed="${lit}" title="${escapeHtml(title)}"${faders.online ? '' : ' disabled'}><b>${label}</b></button>`;

/** Gives a wink key with its name on the lens, in place of a lamp key (user, 2026-12-10: "all these switches need to
 *  be winky"): Insert, microphone, ON and PRE / PST of each auxiliary. The name is printed on the shutter, and is bright when it opens. */
export const winkKey = (attributes: string, lit: boolean, colour: 'red' | 'green' | 'amber', label: string, title: string) =>
  wink(attributes, lit, title, colour === 'red' ? true : colour === 'green' ? 'green' : false)
    .replace('class="mf-wink', `class="mf-wink mf-wink-key${colour === 'amber' ? ' mf-wink-amber' : ''}`)
    .replace('<span class="mf-lens"></span>', `<span class="mf-lens"><b>${label}</b></span>`);

/**
 * Gives a wink key (as the INPUT SELECTOR keys of the XTM-4): dark behind its shutter, open and green with its name
 * when on.
 *
 * As on the M470A (user, 2026-12-06: "look again at the M470A", "rectangle buttons", "M1 M2 are silk screen outside",
 * "S1 2 3 4 5 are yellow tall and they wink left to right"): tall keys with their names printed beside them, odd on the
 * left, even on the right. The two halves of the shutter open to the left and the right, with yellow below them.
 */
export const wink = (attributes: string, lit: boolean, title: string, red: boolean | 'green' = false) =>
  `<button type="button" class="mf-wink${red === 'green' ? ' mf-wink-green' : red ? ' mf-wink-red' : ''}${lit ? ' lit' : ''}" ${attributes} aria-pressed="${lit}" title="${escapeHtml(title)}"${faders.online ? '' : ' disabled'}><span class="mf-lens"></span></button>`;
/** Gives a row of two wink keys with their printed names on the left and the right. */
export const winkRow = (leftSilk: string, firstKey: string, secondKey: string, rightSilk: string) => `<span class="mf-silk">${leftSilk}</span>${firstKey}${secondKey}<span class="mf-silk">${rightSilk}</span>`;
