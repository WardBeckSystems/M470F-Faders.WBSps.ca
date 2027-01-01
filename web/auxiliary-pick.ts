/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The auxiliary bus that the auxiliary sends bucket of this window shows, and the event that opens that bucket.
 *
 * Why: each window has its own picked auxiliary bus, as it has its own bank: one operator rides the sends of
 * auxiliary 3 while another window stays on auxiliary 1 (XTM (Ward-Beck XTM console) #431). It is a view, not a
 * setting of the console: it is kept in sessionStorage and stays out of the console files (the `xtm.window.` keys,
 * src/config/config-whole.ts). This file imports nothing, so the switcher of the console reads the pick without
 * loading the strips.
 *
 * Used by: auxiliary-sends.ts (the bucket), src/app/switcher/auxiliary-sends.ts (the switcher), M470F.ts and summing.ts
 * (the printed numbers that open the bucket).
 */

/** The sessionStorage key of the pick: {"auxiliary": 3}. */
export const AUXILIARY_PICK_KEY = 'xtm.window.auxiliarysends.v1';
/** The window event after the pick changed. */
export const AUXILIARY_PICKED_EVENT = 'xtm-auxiliary-picked';
/** The window event that asks the switcher for the auxiliary sends bucket: { from?, bank?, auxiliary?, anchor? }. */
export const AUXILIARY_SENDS_EVENT = 'xtm-auxiliary-sends';
/** The auxiliary buses of the console. An older Audio Tap has four; the bucket asks the strips how many there are. */
export const AUXILIARY_BUSES = 8;

/** Gives a whole auxiliary number 1 … `count` from a stored value, else 1. Why: a stored 5-8 falls back to 1 on a Tap with four sends. */
export function auxiliaryOf(stored: unknown, count = AUXILIARY_BUSES): number {
  const auxiliary = Number(stored);
  return Number.isInteger(auxiliary) && auxiliary >= 1 && auxiliary <= count ? auxiliary : 1;
}

/** Gives the auxiliary bus this window shows on its send faders: 1 at the start, and 1 where `count` sends do not reach the kept one. */
export function pickedAuxiliary(count = AUXILIARY_BUSES): number {
  try { return auxiliaryOf((JSON.parse(sessionStorage.getItem(AUXILIARY_PICK_KEY) ?? 'null') as { auxiliary?: unknown } | null)?.auxiliary, count); } catch { return 1; }
}

/** Picks the auxiliary bus of this window, keeps it for a reload, and tells the bucket. */
export function pickAuxiliary(auxiliary: number): void {
  const picked = auxiliaryOf(auxiliary);
  try { sessionStorage.setItem(AUXILIARY_PICK_KEY, JSON.stringify({ auxiliary: picked })); } catch { /* a private window: the pick lasts until the reload */ }
  window.dispatchEvent(new CustomEvent(AUXILIARY_PICKED_EVENT, { detail: { auxiliary: picked } }));
}

/** True once the printed numbers are wired. */
let wired = false;
/**
 * Wires the printed auxiliary numbers (`data-auxiliary-open`: the `A3` of an M470R, the `auxiliary 3` of an M479): a touch, or
 * Enter on it, asks the switcher for the auxiliary sends bucket on that auxiliary. Once for the page.
 */
export function wireAuxiliaryOpen(): void {
  if (wired || typeof document === 'undefined') return;
  wired = true;
  const open = (pageEvent: Event) => {
    const label = (pageEvent.target as Element | null)?.closest?.<HTMLElement>('[data-auxiliary-open]');
    if (!label || (pageEvent.type === 'keydown' && (pageEvent as KeyboardEvent).key !== 'Enter')) return;
    pageEvent.stopPropagation();
    const channel = +(label.closest<HTMLElement>('[data-mf-mod]')?.dataset.mfMod ?? 0);
    window.dispatchEvent(new CustomEvent(AUXILIARY_SENDS_EVENT, { detail: { anchor: label, auxiliary: +label.dataset.auxiliaryOpen!, ...(channel ? { bank: Math.floor((channel - 1) / 8) } : {}) } }));
  };
  document.addEventListener('click', open);
  document.addEventListener('keydown', open);
}
