/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The automation keys of a channel or sub group strip: OFF, READ, TOUCH, LATCH, WRITE and SAFE (user, 2026-12-25: "there
 * should be safe touch latch off button enable here"). The browser's storage carries the choice to the automation editor
 * and back, and the channels that the editor writes, so that their strips are marked WRITING.
 *
 * Each kind of control can be set on its own (XTM (Ward-Beck XTM console) issue 348): the kind key steps through them,
 * and the mode keys then set that kind alone. TRIM turns a mode into its trim mode.
 *
 * Until the user chooses ALLOW MEMORY, the console keeps everything in the storage of the session (the XTM's
 * html/boot/storage-guard.js), and each window has a session of its own. The choice and the WRITING mark then go between
 * the windows on a channel, so that an editor in a window of its own and the strips still follow each other (tools issue 112).
 */

/** The same key as AudioAutomation.WBSps.ca/web/strips.ts. */
const STORAGE = 'xtm.automation.channels.v1';
const WRITING = 'xtm.automation.writing.v1';
/** The editor says it again about four times a second; after this long without it, it has gone away. */
const WRITING_HOLD_MILLISECONDS = 2000;
/** The channel to the other windows of this console: the same name as in SUB MODULE - AudioAutomation.WBSps.ca/web/across-windows.ts. */
const otherWindows = typeof BroadcastChannel === 'function' ? new BroadcastChannel('xtm.automation') : null;
/** True while each window keeps a storage of its own: the guard runs and the user has not chosen ALLOW MEMORY. */
const windowsApart = (): boolean =>
  typeof (window as { wbsSessionOnly?: unknown }).wbsSessionOnly === 'function' && localStorage.getItem('wbs_storage_consent') !== 'allowed';
const KEYS: readonly (readonly [string, string, string])[] = [
  ['off', 'OFF', 'OFF: this channel is neither recorded nor played back'],
  ['read', 'READ', 'READ: this channel follows the take and nothing is recorded'],
  ['touch', 'TOUCH', 'TOUCH: automation writes while the fader is held, then goes back to the take'],
  ['latch', 'LATCH', 'LATCH: automation writes from the first move until stop'],
  ['write', 'WRITE', 'WRITE: replaces the take from where it runs, touched or not; falls back at stop'],
  ['safe', 'SAFE', 'SAFE: playback never moves this channel']
];

/** The kinds of control as the editor names them (web/model.ts ModeGroup; '' is every kind), with the modes each has. */
const EVERY_MODE = ['off', 'read', 'touch', 'latch', 'write', 'safe', 'trim'];
const KINDS: readonly (readonly [string, string, readonly string[]])[] = [
  ['', 'ALL', EVERY_MODE],
  ['fader', 'FADER', EVERY_MODE],
  ['cut', 'CUT', ['off', 'read', 'touch', 'latch', 'write', 'safe']],
  ['small-fader', 'SEND', ['off', 'read', 'latch', 'write', 'safe', 'trim']],
  ['small-cut', 'S.CUT', ['off', 'read', 'touch', 'latch', 'write', 'safe']],
  ['soft-switch', 'SOFT', ['off', 'read', 'latch', 'write', 'safe']]
];
/** A sub group has no sends. */
const kindsOf = (identifier: string) => (identifier.startsWith('GRP') ? KINDS.filter(([kind]) => !kind.startsWith('small')) : KINDS);
/** The kind that each strip's mode keys set; a view, so it starts at ALL after a reload. */
const picked = new Map<string, string>();
const TRIM = 'trim-';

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

/** What the keys of a strip show: the kind picked on it, and the stored choice that stands for that kind. */
function shownFor(identifier: string, modes: Record<string, string>) {
  const [kind, lettering, allowed] = kindsOf(identifier).find(([value]) => value === picked.get(identifier)) ?? KINDS[0]!;
  const choice = (kind && modes[`${identifier}:${kind}`]) || (modes[identifier] ?? 'touch');
  const trim = choice.startsWith(TRIM) && allowed.includes('trim');
  const bare = choice.startsWith(TRIM) ? choice.slice(TRIM.length) : choice;
  // A kind with no TOUCH takes LATCH for it, as the editor does.
  return { kind, lettering, allowed, trim, mode: bare === 'touch' && !allowed.includes('touch') ? 'latch' : bare };
}

export function automationKeys(identifier: string): string {
  const keys = KEYS.map(([value, lettering, title]) =>
    `<button type="button" class="wbs-key mf-automation-key" data-mf-automation="${value}" title="${title}">${lettering}</button>`).join('');
  const html = `<div class="mf-automation" data-automation="${identifier}">${keys}`
    + `<button type="button" class="wbs-key mf-automation-key" data-mf-automation="trim" title="TRIM: the mode keys write and play the trim offset in place of the moves">TRIM</button>`
    + `<button type="button" class="wbs-key mf-automation-key" data-mf-automation="kind" title="The kind of control that these keys set: ALL, or one kind alone"></button></div>`;
  const holder = document.createElement('div');
  holder.innerHTML = html;
  paintStrip(holder.firstElementChild as HTMLElement, chosen(), written());
  return holder.innerHTML;
}

function paintStrip(group: HTMLElement, modes: Record<string, string>, writing: ReadonlySet<string>): void {
  const identifier = group.dataset.automation!;
  const { kind, lettering, allowed, trim, mode } = shownFor(identifier, modes);
  group.dataset.writing = String(writing.has(identifier));
  for (const button of group.querySelectorAll<HTMLButtonElement>('button')) {
    const value = button.dataset.mfAutomation!;
    if (value === 'kind') {
      button.textContent = lettering;
      button.setAttribute('aria-pressed', String(kind !== ''));
      continue;
    }
    button.setAttribute('aria-pressed', String(value === 'trim' ? trim : value === mode));
    button.toggleAttribute('disabled', !allowed.includes(value));
  }
}

function paint(): void {
  const modes = chosen();
  const writing = written();
  for (const group of document.querySelectorAll<HTMLElement>('.mf-automation')) paintStrip(group, modes, writing);
}

/** A press of one of the keys. */
export function chooseAutomation(button: HTMLElement): void {
  const identifier = button.closest<HTMLElement>('.mf-automation')!.dataset.automation!;
  const pressed = button.dataset.mfAutomation!;
  const modes = chosen();
  const { kind, allowed, trim, mode } = shownFor(identifier, modes);
  if (pressed === 'kind') {
    const kinds = kindsOf(identifier);
    picked.set(identifier, kinds[(kinds.findIndex(([value]) => value === kind) + 1) % kinds.length]![0]);
    paint();
    return;
  }
  if (!allowed.includes(pressed)) return;
  const trimmable = (value: string) => value !== 'off' && value !== 'safe';
  const choice = pressed === 'trim'
    ? (trim ? mode : `${TRIM}${trimmable(mode) ? mode : 'read'}`)
    : (trim && trimmable(pressed) ? `${TRIM}${pressed}` : pressed);
  // SAFE is of the whole channel; a press on ALL ends every choice by kind.
  const whole = kind === '' || pressed === 'safe';
  if (whole) for (const slot of Object.keys(modes)) if (slot.startsWith(`${identifier}:`)) delete modes[slot];
  modes[whole ? identifier : `${identifier}:${kind}`] = choice;
  const stored = JSON.stringify(modes);
  localStorage.setItem(STORAGE, stored);
  if (windowsApart()) otherWindows?.postMessage({ name: STORAGE, value: stored });
  paint();
}

window.addEventListener('storage', (event) => { if (event.key === STORAGE || event.key === WRITING) paint(); });
/* What another window wrote while the windows share no storage: into the storage of this window, then onto the strips. */
otherWindows?.addEventListener('message', (event: MessageEvent) => {
  const { name, value } = (event.data ?? {}) as { name?: unknown; value?: unknown };
  if (!windowsApart() || (name !== STORAGE && name !== WRITING) || typeof value !== 'string' || localStorage.getItem(name) === value) return;
  localStorage.setItem(name, value);
  paint();
});
