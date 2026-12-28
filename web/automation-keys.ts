/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The automation keys of a channel or sub group strip: OFF, READ, TOUCH, LATCH, WRITE and SAFE (user, 2026-12-25: "there
 * should be safe touch latch off button enable here"). The browser's storage carries the choice to the automation editor
 * and back, and the channels that the editor writes, so that their strips are marked WRITING.
 */

/** The same key as AudioAutomation.WBSps.ca/web/strips.ts. */
const STORAGE = 'xtm.automation.channels.v1';
const WRITING = 'xtm.automation.writing.v1';
/** The editor says it again about four times a second; after this long without it, it has gone away. */
const WRITING_HOLD_MILLISECONDS = 2000;
const KEYS: readonly (readonly [string, string, string])[] = [
  ['off', 'OFF', 'OFF: this channel is neither recorded nor played back'],
  ['read', 'READ', 'READ: this channel follows the take and nothing is recorded'],
  ['touch', 'TOUCH', 'TOUCH: automation writes while the fader is held, then goes back to the take'],
  ['latch', 'LATCH', 'LATCH: automation writes from the first move until stop'],
  ['write', 'WRITE', 'WRITE: replaces the take from where it runs, touched or not; falls back at stop'],
  ['safe', 'SAFE', 'SAFE: playback never moves this channel']
];

function chosen(): Record<string, string> {
  try { return JSON.parse(localStorage.getItem(STORAGE) ?? '{}') as Record<string, string>; } catch { return {}; }
}

let stale: ReturnType<typeof setTimeout> | undefined;

/** The channels the editor is writing now. While there are any, a repaint is due when the hold runs out: also for strips
 * first drawn from what an editor that has since gone away left behind, which no storage event follows. */
function written(): ReadonlySet<string> {
  try {
    const { at, channels } = JSON.parse(localStorage.getItem(WRITING) ?? '{}') as { at?: number; channels?: string[] };
    const remaining = (at ?? 0) + WRITING_HOLD_MILLISECONDS - Date.now();
    if (!(remaining > 0) || !channels?.length) return new Set();
    clearTimeout(stale);
    stale = setTimeout(paint, Math.min(remaining, WRITING_HOLD_MILLISECONDS));
    return new Set(channels);
  } catch { return new Set(); }
}

/** The identifiers of the editor's tracks (AudioAutomation.WBSps.ca/web/sources/console.ts). */
export const channelIdentifier = (channelNumber: number): string => `CH${String(channelNumber).padStart(3, '0')}`;
export const groupIdentifier = (groupNumber: number): string => `GRP${groupNumber}`;

export function automationKeys(identifier: string): string {
  const mode = chosen()[identifier] ?? 'touch';
  return `<div class="mf-automation" data-automation="${identifier}" data-writing="${written().has(identifier)}">${KEYS.map(([value, lettering, title]) =>
    `<button type="button" class="wbs-key mf-automation-key" data-mf-automation="${value}" aria-pressed="${value === mode}" title="${title}">${lettering}</button>`).join('')}</div>`;
}

function paint(): void {
  const modes = chosen();
  const writing = written();
  for (const group of document.querySelectorAll<HTMLElement>('.mf-automation')) {
    const mode = modes[group.dataset.automation!] ?? 'touch';
    group.dataset.writing = String(writing.has(group.dataset.automation!));
    for (const button of group.querySelectorAll<HTMLElement>('button')) button.setAttribute('aria-pressed', String(button.dataset.mfAutomation === mode));
  }
}

/** A press of one of the keys. */
export function chooseAutomation(button: HTMLElement): void {
  const identifier = button.closest<HTMLElement>('.mf-automation')!.dataset.automation!;
  localStorage.setItem(STORAGE, JSON.stringify({ ...chosen(), [identifier]: button.dataset.mfAutomation! }));
  paint();
}

window.addEventListener('storage', (event) => { if (event.key === STORAGE || event.key === WRITING) paint(); });
