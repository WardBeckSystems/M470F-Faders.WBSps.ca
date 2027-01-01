/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The PINS bucket: the one to four pinned strips of this window, each a normal M470F of its channel.
 *
 * Why: the presenter's microphone stays under the hand while the banks change (XTM (Ward-Beck XTM console) #441). A
 * pinned strip is the same channel as the strip in its bank: both read the one client of the Audio Tap (faders.ts), so
 * both faders move. Its ROUTE key shows its home bank and turns the console there; its equaliser key is UNPIN.
 * It has no CHANNELS module, no status module, no empty panels and no circuit board: FadersView draws only these strips.
 *
 * Used by: src/app/switcher/pinned-dock.ts (the place of the bucket), index.ts (the drawing).
 */

import { pinnedChannels, onPinnedStrips } from '../../src/core/pinned-strips';
import { CHANNELS } from './faders';
import { faderModuleHtml } from './M470F';
import { FadersView } from './index';

/** Gives the pinned channels that this console has, in the order they were pinned. */
export const pinnedHere = (): readonly number[] => pinnedChannels().filter((channelNumber) => channelNumber <= CHANNELS);

/** Gives the modules of the PINS bucket: one M470F for each pinned channel, with the pinned foot keys. */
export function pinnedStripsHtml(channels: readonly number[]): string {
  return channels.map((channelNumber) => faderModuleHtml(channelNumber, false, true)).join('');
}

/** The PINS bucket view. Why: the XTM mounts one view for each stage. */
export class PinnedStripsView {
  constructor(private element: HTMLElement) {}

  /** Builds the bucket and draws it again at each change of the list. */
  build(): this {
    const view = new FadersView(this.element, false, pinnedHere).build();
    onPinnedStrips(() => view.redraw());
    return this;
  }
}
