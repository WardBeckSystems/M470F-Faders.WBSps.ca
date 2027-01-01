/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The list of the PIN key of a CHANNELS module (M470B): the pinned strips, then the channels of that module's bank or
 * banks, each with its number and name. A touch pins a channel or lets it go; with four pinned, the others read FULL.
 *
 * Why: the PINS bucket is filled from where the hand already is, the bank keys (XTM (Ward-Beck XTM console) #441). The
 * CHANNELS module only sends the event `xtm-pin-menu`; this file has the names of the channels, so it opens the list.
 *
 * Used by: index.ts and console-inserts.ts (they import it, so that the list answers wherever an M470B is drawn).
 */

import { openDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { announce } from '../../src/app/announce';
import { pinnedChannels, setPinned, PINNED_LIMIT } from '../../src/core/pinned-strips';
import { CHANNELS } from './faders';
import { chName } from './M470F';

/** The event a PIN key sends: its key, the first bank of its module and the banks the module shows. */
export const PIN_MENU_EVENT = 'xtm-pin-menu';
/** What the event carries. */
export interface PinMenuDetail { anchor: HTMLElement; bank: number; per: number }

/** Gives the number and the name of a channel for a line of the list: "3 ANNA" (a channel without a name: "3"). */
const line = (channelNumber: number): string => { const name = chName(channelNumber); return name === `CH ${channelNumber}` ? String(channelNumber) : `${channelNumber} ${name}`; };

/** Gives the lines of the list: the pinned strips first (a touch lets go), then the channels of the bank or banks. */
export function pinChoices(bank: number, per: number): DotChoice[] {
  const pinned = pinnedChannels().filter((channelNumber) => channelNumber <= CHANNELS), full = pinned.length >= PINNED_LIMIT;
  const first = bank * 8 + 1, last = Math.min((bank + Math.max(1, per)) * 8, CHANNELS);
  const here = Array.from({ length: Math.max(0, last - first + 1) }, (_, offset) => first + offset).filter((channelNumber) => !pinned.includes(channelNumber));
  return [
    ...pinned.map((channelNumber) => ({ value: `off:${channelNumber}`, label: line(channelNumber), group: 'PINNED: TOUCH TO LET GO', title: `Channel ${channelNumber} is pinned: touch to let it go` })),
    ...here.map((channelNumber) => ({ value: `on:${channelNumber}`, label: full ? `${line(channelNumber)} FULL` : line(channelNumber), group: `CHANNELS ${first}-${last}`, disabled: full, title: full ? `${PINNED_LIMIT} strips are pinned: let one go first` : `Pin channel ${channelNumber}: it stays beside the console while the banks change` })),
  ];
}

/** Opens the list at a PIN key. */
function openPinMenu(detail: PinMenuDetail): void {
  openDotMenu(detail.anchor, pinChoices(detail.bank, detail.per), '', (value) => {
    const [way, number] = value.split(':'), channelNumber = +number;
    const done = setPinned(channelNumber, way === 'on');
    announce(!done ? `${PINNED_LIMIT} strips are pinned: let one go first` : way === 'on' ? `Channel ${channelNumber} pinned` : `Channel ${channelNumber} let go`);
  }, detail.anchor, 'PIN a strip');
}

if (typeof window !== 'undefined') window.addEventListener(PIN_MENU_EVENT, (menuEvent) => openPinMenu((menuEvent as CustomEvent<PinMenuDetail>).detail));
