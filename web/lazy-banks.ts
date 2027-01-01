/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The lazy banks of a console rack: a bank that has not shown yet is its modules' empty panels, and its strips are built
 * when its tab first shows.
 *
 * Why: one bank of eight strips shows at a time, and each strip is about 210 elements: the strips of the other banks
 * were 8,400 of the 16,500 elements at launch (XTM (Ward-Beck XTM console) #39). The FADERS racks and the auxiliary sends
 * bucket (XTM #431) share this.
 *
 * Used by: index.ts (FadersView), auxiliary-sends.ts (AuxiliarySendsView).
 */
import { bankOf } from '../../src/modules/channels-bank';

/**
 * Gives the empty panel of a module: its own opening tag (classes, data-mf-mod, the rack break, the label), no inside.
 *
 * Why: the rack places and sizes a module by its tag (src/app/rack-ratio.ts reads its classes and --rack-units), so
 * the panel takes the same place and the same tab as the module that will replace it (XTM.WBSps.ca#39).
 */
export function shellOf(model: string): string {
  const open = model.slice(0, model.indexOf('>') + 1);
  return `${open.replace(/^<section /, '<section data-mf-shell ')}</section>`;
}

/**
 * Adds to `drawn` the banks whose empty panels are now on the shown tab, and says whether the rack must be built again.
 * `owed`: a build was held back, so a bank on screen is asked for again.
 *
 * Why: the rack (src/app/rack-ratio.ts) puts .rack-spill on the modules of the tabs that do not show. An empty panel
 * that a fit has had (data-rack-seen) and that is without it is on screen, so its bank is built now (the panel has the
 * module's place and width, so nothing moves).
 */
export function banksNowShown(element: HTMLElement, shells: readonly HTMLElement[], drawn: Set<number>, owed: boolean): boolean {
  if (!element.classList.contains('rack-fitted')) return false; // before the first fit no tab is known
  let more = false;
  for (const shell of shells) {
    if (!shell.hasAttribute('data-rack-seen') || shell.classList.contains('rack-spill')) continue;
    // a strip's panel, or a row's CHANNELS module (data-mf-bank: its first bank)
    const bank = shell.dataset.mfMod ? bankOf(+shell.dataset.mfMod) : +(shell.dataset.mfBank ?? 0);
    // A bank asked for while a control was in the hand is still an empty panel here: the build was held back, so ask again.
    if (!drawn.has(bank) || owed) { drawn.add(bank); more = true; }
  }
  return more;
}
