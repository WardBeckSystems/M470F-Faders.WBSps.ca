/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The names of the GCA (Group Control Amplifier) masters, from their tapes.
 *
 * Why a separate file: the M470G (gca.ts) draws the tapes, and the strips (M470F.ts) name the master of a held strip
 * (XTM (Ward-Beck XTM console) #440). gca.ts imports M470F.ts, so the names stand apart from both.
 * Used by: gca.ts, M470F.ts, index.ts.
 */

import { tapeStore } from '../../src/modules/masking-tape';

/** The names of the group control amplifiers on their tapes, kept in this browser (in the .WBS too). */
export const gcaNames = tapeStore('xtm.gca');
/** Gives the name of GCA `n`: its tape, or GCA n. */
export const gcaName = (amplifierNumber: number) => gcaNames.text[String(amplifierNumber)] || `GCA ${amplifierNumber}`;
/** Gives the full name of GCA `n` for a sentence: "GCA 1 GUESTS" with a tape, else "GCA 1". */
export const gcaSpoken = (amplifierNumber: number) => { const tape = gcaNames.text[String(amplifierNumber)]; return tape ? `GCA ${amplifierNumber} ${tape}` : `GCA ${amplifierNumber}`; };
