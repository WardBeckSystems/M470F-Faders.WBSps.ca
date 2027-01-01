/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * INPUT 2 on the circuit board of a strip (hold the model number, or push a dim IN 1 key; XTM (Ward-Beck XTM console) #429).
 *
 * It stands at the top of SETTINGS:
 * - SOURCE: the flow of input 2 (any flow, as the source window of the strip).
 * - SENS: the trim of input 2. With LINK it moves the trim of input 1 by the same step.
 * - LEVEL: the level of each input after its trim, as the Audio Tap meters it.
 * - IN 1 / IN 2: the pick. LINK: the two trims move together. FALL BACK: input 2 is heard while input 1 is silent.
 *
 * The microphone of input 2 is on the MICROPHONE side of the board while the strip hears input 2 (mic-panel.ts).
 *
 * Why a separate file: second-input.ts is what the faces of every strip load; the board loads when one opens.
 * Used by: index.ts.
 */

import { boardChanged, type Extra, type Part } from '../../src/modules/board-parts';
import { flowOptions } from '../../src/modules/flow-options';
import { escapeMarkup } from '../../src/core/escape-markup';
import { faders, SENSITIVITY_MINIMUM, SENSITIVITY_MAXIMUM } from './faders';
import { lostSource } from './lost-source';
import { fellBack, hasSecondInput, pressInputKey, setSensitivity, shownInput } from './second-input';

/** Gives a level of the TAP as text: the loudest channel, or a dash for silence and for no level. */
const levelText = (levels: number[] | undefined): string => {
  const loudest = levels?.length ? Math.max(...levels) : -120;
  return loudest > -119 ? `${loudest.toFixed(1)} dBFS` : '—';
};

/** Gives a key of the INPUT 2 part: lit while `on`. */
const boardKey = (action: string, text: string, on: boolean, title: string): string =>
  `<button type="button" class="wbs-key si-key${on ? ' lit' : ''}" data-si="${action}" aria-pressed="${on}" title="${escapeMarkup(title)}"${faders.online ? '' : ' disabled'}>${text}</button>`;

/** Gives the INPUT 2 part of the board of channel `channelNumber` ('' with an Audio Tap from before the second input). */
function secondInputHtml(channelNumber: number): string {
  const channel = faders.ch(channelNumber);
  if (!hasSecondInput(channel)) return '';
  const second = channel.second, shown = shownInput(channel);
  const { attribute, options } = flowOptions('faders-ch', () => false, second.flow, { title: (flow) => `${flow.domain} · ${flow.channels} ch · ${flow.id}` });
  const lost = lostSource(second.flow, second.label, 16);
  const sensitivity = second.sens_db ?? 0;
  return `<section class="si-board" data-si-board="${channelNumber}" aria-label="Input 2 of channel ${channelNumber}">
    <h4 class="si-title">INPUT 2</h4>
    <label class="si-row"><span>SOURCE</span>
      <select class="si-source"${attribute} data-si="flow" aria-label="Channel ${channelNumber} input 2 source"${faders.online ? '' : ' disabled'}><option value="">— none —</option>${lost.option}${options}</select></label>
    <label class="si-row"><span>SENS</span>
      <input type="range" class="si-sens" data-si="sens" min="${SENSITIVITY_MINIMUM}" max="${SENSITIVITY_MAXIMUM}" step="0.5" value="${sensitivity}" aria-label="Channel ${channelNumber} input 2 sensitivity"${faders.online ? '' : ' disabled'}>
      <output data-si-sens>${sensitivity > 0 ? '+' : ''}${sensitivity.toFixed(1)} dB</output></label>
    <!-- The levels are painted each frame (paint): markup that changed at each poll would be drawn again at each poll. -->
    <div class="si-row"><span>LEVEL</span><output data-si-level="0"></output><output data-si-level="1"></output></div>
    <div class="si-row si-keys">
      ${boardKey('pick', `IN ${shown}`, shown === 2, !second.flow ? 'Give input 2 a source first' : fellBack(channel) ? 'FALL BACK: input 2 is heard. Push: stay on input 2' : `Input ${shown} is heard. Push: fade to input ${3 - shown}`)}
      ${boardKey('link', 'LINK', channel.trims_linked, 'LINK: the two SENS trims move by the same step, and stop when either reaches its end')}
      ${boardKey('fall_back', 'FALL BACK', channel.fall_back, 'FALL BACK: input 2 is heard while input 1 is silent (under −60 dBFS for 3 s); back after 1 s of sound on input 1')}
    </div>
  </section>`;
}

/** Gives what the second input of channel `channelNumber` adds to the board of its strip: INPUT 2 on SETTINGS. */
export function secondInputExtra(channelNumber: number): Extra {
  return {
    parts: () => ({ settings: secondInputHtml(channelNumber) }),
    wire(root) {
      root.addEventListener('change', (changeEvent) => {
        const control = (changeEvent.target as HTMLElement).closest<HTMLSelectElement | HTMLInputElement>('[data-si-board] [data-si]');
        if (!control) return;
        if (control.dataset.si === 'flow') faders.set({ ch: channelNumber, second: { flow: control.value } });
        else if (control.dataset.si === 'sens') setSensitivity(channelNumber, +control.value, 2);
        boardChanged();
      });
      root.addEventListener('input', (inputEvent) => {
        const slider = (inputEvent.target as HTMLElement).closest<HTMLInputElement>('[data-si-board] input[data-si="sens"]');
        const shown = slider?.closest('[data-si-board]')?.querySelector<HTMLElement>('[data-si-sens]');
        if (slider && shown) shown.textContent = `${+slider.value > 0 ? '+' : ''}${(+slider.value).toFixed(1)} dB`;
      });
      root.addEventListener('click', (clickEvent) => {
        const key = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-si-board] button[data-si]');
        if (!key || !faders.online) return;
        const channel = faders.ch(channelNumber);
        if (key.dataset.si === 'pick') pressInputKey(channelNumber, () => {});
        else if (key.dataset.si === 'link') faders.set({ ch: channelNumber, trims_linked: !channel.trims_linked });
        else if (key.dataset.si === 'fall_back') faders.set({ ch: channelNumber, fall_back: !channel.fall_back });
        boardChanged();
      });
    },
    // The levels of the two inputs, as the TAP meters them.
    paint(root) {
      const channel = faders.ch(channelNumber);
      root.querySelectorAll<HTMLElement>('[data-si-board] [data-si-level]').forEach((shown) => {
        const input = +shown.dataset.siLevel!, text = `IN ${input + 1} ${levelText(channel.input_dbfs?.[input])}`;
        if (shown.textContent !== text) shown.textContent = text;
      });
    },
  };
}

/** Gives the board of a strip with the parts of `more` before its own: both draw, both listen, both paint. */
export function withParts(base: Extra, more: Extra): Extra {
  return {
    ...base,
    parts() {
      const own = base.parts(), added = more.parts();
      const joined: Partial<Record<Part, string>> = { ...own };
      for (const part of Object.keys(added) as Part[]) joined[part] = `${added[part] ?? ''}${own[part] ?? ''}`;
      return joined;
    },
    wire(root) { base.wire?.(root); more.wire?.(root); },
    drawn(root) { base.drawn?.(root); more.drawn?.(root); },
    paint(root) { base.paint?.(root); more.paint?.(root); },
  };
}
