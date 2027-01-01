/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The rule of one auxiliary master (M479) for its sends before the fader, printed PRE on the faces (XTM (Ward-Beck XTM
 * console) #433): a click or a right click on the printed name of the master opens this small panel. It says when the
 * PRE-FADER sends into the bus are cut: by CHANNEL ON only (the rule at the start), also while the fader is closed, or
 * also while the fader is open.
 *
 * Why a panel: the M479 has no room for a window for each of its four masters. The TAP applies the rule in the mix
 * (rust/src/before_fader_rule.rs), so it holds with no page open and is the same in two windows.
 *
 * The panel also has SENDS ON FADERS: the auxiliary sends bucket on this bus (XTM #431), because the printed name, which
 * opens that bucket on an older TAP, is the key of this panel here.
 *
 * Used by: summing.ts. Style: faders.css (.mf-auxpan, the panel of aux-pan.ts).
 */
import { faders, type AuxMaster } from './faders';
import { BEFORE_FADER_RULES } from './M470F';
import { announce } from '../../src/app/announce';
import { AUXILIARY_SENDS_EVENT } from './auxiliary-pick';

/** The open panel (one at a time). */
let panel: HTMLDialogElement | null = null;

/** Opens the panel of auxiliary master `masterNumber` (1 … 8). `changed` runs after a new rule was sent. */
export function openBeforeFaderRule(masterNumber: number, changed: () => void): void {
  panel?.remove();
  const master = faders.s.aux_masters[masterNumber - 1];
  if (!master?.pre_rule) return; // An older TAP has no rule.
  const dialog = panel = document.createElement('dialog');
  dialog.className = 'mf-auxpan mf-prerule';
  const words = Object.keys(BEFORE_FADER_RULES) as AuxMaster['pre_rule'][];
  dialog.innerHTML = `<b>AUX ${Number(masterNumber)} · PRE SENDS</b>
    ${words.map((word) => `<button type="button" data-rule="${word}" aria-pressed="${word === master.pre_rule}" title="PRE sends ${BEFORE_FADER_RULES[word].says}">${BEFORE_FADER_RULES[word].window}</button>`).join('')}
    <button type="button" data-sends title="Put the sends into AUX ${Number(masterNumber)} on the faders (the AUX SENDS bucket)">SENDS ON FADERS</button>
    <button type="button" data-close>CLOSE</button>`;
  dialog.addEventListener('keydown', (keyEvent) => keyEvent.stopPropagation());
  dialog.addEventListener('click', (clickEvent) => {
    const key = (clickEvent.target as Element).closest<HTMLElement>('[data-rule]');
    if (key) {
      const rule = key.dataset.rule as AuxMaster['pre_rule'];
      faders.set({ aux_master: masterNumber, pre_rule: rule });
      announce(`AUX ${masterNumber}, PRE sends: ${BEFORE_FADER_RULES[rule].says}`);
      changed();
      dialog.close();
    } else if ((clickEvent.target as Element).closest('[data-sends]')) {
      // the auxiliary sends bucket on this bus (XTM #431): the switcher of the console opens it
      dialog.close();
      window.dispatchEvent(new CustomEvent(AUXILIARY_SENDS_EVENT, { detail: { auxiliary: masterNumber, anchor: document.querySelector(`[data-am-rule="${Number(masterNumber)}"]`) } }));
    } else if (clickEvent.target === dialog || (clickEvent.target as Element).closest('[data-close]')) dialog.close();
  });
  dialog.addEventListener('close', () => { dialog.remove(); if (panel === dialog) panel = null; });
  document.body.appendChild(dialog);
  dialog.showModal();
}
