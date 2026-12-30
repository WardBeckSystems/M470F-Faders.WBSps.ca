/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The FADERS rack and the FADER ROUTE rack on screen together (one upper, one lower) work as one console: the fader
 * strips stay faders, the router strips stay routers, and a router strip can turn to its equaliser.
 *
 * Why: user, 2026-12-29: "if they are together upper and lower the fader / router modules should be sticky", "then the
 * router module can flip to the [equaliser]", "the fader stays locked".
 *
 * Used by: index.ts. Style: faders.css (.mf-paired).
 */

/** The stages (src/app/switcher/view-table.ts) that show the other half of the console. */
const PARTNERS = { faders: ['fadersRouteStage', 'consoleEqStage'], fadersroute: ['fadersStage'] };
/** The event that asks the router rack to turn one strip to its equaliser, or back. */
export const PAIR_EQUALISER_EVENT = 'xtm-pair-equaliser';

/** True when the rack of stage `element` shows together with its other half. */
export function paired(element: HTMLElement, rack: keyof typeof PARTNERS): boolean {
  // a parked stage is kept off screen and is not shown
  const shown = (stage: Element | null) => !!stage && !stage.closest('.xtm-parked') && stage.getClientRects().length > 0;
  return shown(element) && PARTNERS[rack].some((identifier) => shown(document.getElementById(identifier)));
}
