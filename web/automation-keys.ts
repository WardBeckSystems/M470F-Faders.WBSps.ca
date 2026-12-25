/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The automation keys of a channel or sub group strip: TOUCH, LATCH, OFF and SAFE (user, 2026-12-25: "there should be safe touch
 * latch off button enable here"). The browser's storage carries the choice to the automation editor and back.
 */

/** The same key as AudioAutomation.WBSps.ca/web/strips.ts. */
const STORAGE = 'xtm.automation.channels.v1';
const KEYS: readonly (readonly [string, string, string])[] = [
  ['touch', 'TOUCH', 'TOUCH: automation writes while the fader is held, then goes back to the take'],
  ['latch', 'LATCH', 'LATCH: automation writes from the first move until stop'],
  ['off', 'OFF', 'OFF: this channel is neither recorded nor played back'],
  ['safe', 'SAFE', 'SAFE: playback never moves this channel']
];

function chosen(): Record<string, string> {
  try { return JSON.parse(localStorage.getItem(STORAGE) ?? '{}') as Record<string, string>; } catch { return {}; }
}

/** The identifiers of the editor's tracks (AudioAutomation.WBSps.ca/web/sources/console.ts). */
export const channelIdentifier = (channelNumber: number): string => `CH${String(channelNumber).padStart(3, '0')}`;
export const groupIdentifier = (groupNumber: number): string => `GRP${groupNumber}`;

export function automationKeys(identifier: string): string {
  const mode = chosen()[identifier] ?? 'touch';
  return `<div class="mf-automation" data-automation="${identifier}">${KEYS.map(([value, lettering, title]) =>
    `<button type="button" class="wbs-key mf-automation-key" data-mf-automation="${value}" aria-pressed="${value === mode}" title="${title}">${lettering}</button>`).join('')}</div>`;
}

function paint(): void {
  const modes = chosen();
  for (const group of document.querySelectorAll<HTMLElement>('.mf-automation')) {
    const mode = modes[group.dataset.automation!] ?? 'touch';
    for (const button of group.querySelectorAll<HTMLElement>('button')) button.setAttribute('aria-pressed', String(button.dataset.mfAutomation === mode));
  }
}

/** A press of one of the keys. */
export function chooseAutomation(button: HTMLElement): void {
  const identifier = button.closest<HTMLElement>('.mf-automation')!.dataset.automation!;
  localStorage.setItem(STORAGE, JSON.stringify({ ...chosen(), [identifier]: button.dataset.mfAutomation! }));
  paint();
}

window.addEventListener('storage', (event) => { if (event.key === STORAGE) paint(); });
