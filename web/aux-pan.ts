/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Where one auxiliary send sits: a right click on its knob opens this small panel with the send's PAN (it follows the
 * channel PAN until it is moved; FOLLOW releases it), REAR (front to surrounds, in a 5.1 auxiliary) and the channel's
 * STEREO key.
 *
 * Why: user, 2026-12-29: "the auxes should leave as stereo auxiliaries", "and even 5.1", "it should follow the channel
 * pan and then be an override". A strip has no room for eight more knobs.
 *
 * Used by: index.ts. Style: faders.css (.mf-auxpan).
 */
import { faders } from './faders';

/** The open panel (one at a time). */
let panel: HTMLDialogElement | null = null;

/** Opens the panel of send `auxiliary` (1 … 8) of channel `channel`. */
export function openAuxiliaryPan(channel: number, auxiliary: number): void {
  panel?.remove();
  const strip = faders.ch(channel), send = strip.aux[auxiliary - 1];
  if (!send) return;
  const own = typeof send.pan === 'number';
  const dialog = panel = document.createElement('dialog');
  dialog.className = 'mf-auxpan';
  dialog.innerHTML = `<b>CH ${Number(channel)} · AUX ${Number(auxiliary)}</b>
    <label>PAN <input type="range" data-pan min="-1" max="1" step="0.01" value="${Number(own ? send.pan : strip.pan)}"><output data-pan-says>${own ? 'OWN' : 'FOLLOWS CHANNEL'}</output></label>
    <button type="button" data-follow aria-pressed="${!own}">FOLLOW CHANNEL</button>
    <label>REAR (5.1) <input type="range" data-rear min="0" max="1" step="0.01" value="${Number(send.rear ?? 0)}"></label>
    <button type="button" data-stereo aria-pressed="${strip.stereo}">CH STEREO</button>
    <button type="button" data-close>CLOSE</button>`;
  const find = <Element extends HTMLElement>(selector: string) => dialog.querySelector<Element>(selector)!;
  const pan = find<HTMLInputElement>('[data-pan]'), says = find('[data-pan-says]'), follow = find('[data-follow]'), stereo = find('[data-stereo]');
  const tell = (following: boolean) => { says.textContent = following ? 'FOLLOWS CHANNEL' : 'OWN'; follow.setAttribute('aria-pressed', String(following)); };
  pan.addEventListener('input', () => { faders.set({ ch: channel, aux: auxiliary, pan: +pan.value }); tell(false); });
  find<HTMLInputElement>('[data-rear]').addEventListener('input', (inputEvent) => faders.set({ ch: channel, aux: auxiliary, rear: +(inputEvent.target as HTMLInputElement).value }));
  follow.addEventListener('click', () => { faders.set({ ch: channel, aux: auxiliary, follow: true }); pan.value = String(faders.ch(channel).pan); tell(true); });
  stereo.addEventListener('click', () => {
    const on = stereo.getAttribute('aria-pressed') !== 'true';
    faders.set({ ch: channel, stereo: on });
    stereo.setAttribute('aria-pressed', String(on));
  });
  dialog.addEventListener('keydown', (keyEvent) => keyEvent.stopPropagation());
  dialog.addEventListener('click', (clickEvent) => { if (clickEvent.target === dialog || (clickEvent.target as Element).closest('[data-close]')) dialog.close(); });
  dialog.addEventListener('close', () => { dialog.remove(); if (panel === dialog) panel = null; });
  document.body.appendChild(dialog);
  dialog.showModal();
}
