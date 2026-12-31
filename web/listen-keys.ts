/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The listen keys of a fader strip under the one rule of the console: a tap latches, a hold is momentary (XTM (Ward-Beck
 * XTM console) issue 405, src/core/tap-or-hold.ts). The keys are SOLO, PFL (pre-fader listen) and AFL (after-fader
 * listen). SOLO SAFE is a setting, so it stays a click.
 *
 * Why a separate file: the strip (index.ts) and the M524A of the Status Computer both hold these keys.
 * Used by: index.ts, SUB MODULE - Status.WBSps.ca/web/m524a.ts.
 */

import { faders, type ListenKeyName } from './faders';
import type { HeldKey } from '../../src/core/tap-or-hold';

const LISTEN_KEYS: readonly string[] = ['solo', 'pfl', 'afl'];

/**
 * Gives the held key of listen key `keyName` on channel `channelNumber`, or null when the key can do nothing: no TAP, or
 * a TAP without the bus of that key. `redraw` runs after each change, so that the lamp follows at once.
 */
export function listenKey(channelNumber: number, keyName: string, redraw: () => void): HeldKey | null {
  if (!LISTEN_KEYS.includes(keyName) || !faders.online) return null;
  const name = keyName as ListenKeyName;
  if (name !== 'solo' && !faders.s.buses[name]) return null;
  return {
    name: `faders/${channelNumber}/${name}`,
    manner: 'tap_or_hold',
    lit: !!faders.ch(channelNumber)[name],
    turn: (on) => {
      const request = faders.setListenKey(channelNumber, name, on);
      redraw();
      return request;
    },
  };
}

/** Gives the held key of the strip key under `target` (`data-mf-key` inside `data-mf-mod`), or null. */
export function listenKeyAt(target: Element, redraw: () => void): HeldKey | null {
  const key = target.closest<HTMLButtonElement>('[data-mf-key]');
  const module = key?.closest<HTMLElement>('[data-mf-mod]');
  if (!key || !module || key.disabled) return null;
  return listenKey(+module.dataset.mfMod!, key.dataset.mfKey!, redraw);
}
