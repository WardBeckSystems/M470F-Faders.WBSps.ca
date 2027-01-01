/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The meter of a fader strip, by theme.
 *
 * Why: the user asked for it (user, 2026-12-09: "in the Ward Beck.ca mode and the Mccurdy.ca mode these Vertical vu
 * meters should be the vertical vu needle meter... and into the other views .com and mxl it should be a bar graph
 * from ams81"). Used by M470F.ts, summing.ts and index.ts.
 *
 * - Ward-Beck.ca, McCurdy.ca: one vertical VU (Volume Unit) (the movement of the M466M / M467, in its one size: 22 × 80 millimetres on a
 *   55.49 millimetres panel). It shows the loudest channel of the strip (0 VU = −18 dBFS).
 * - The other themes: the bars of the AMS-81, one micro POD-22 bar for each channel (Pod22Rack8 in `[data-meter-ch]`
 *   slots).
 *
 * The strip draws both. The CSS (Cascading Style Sheets) of the theme shows one (css/themes/wbs-ca.css and mccurdy-ca.css set
 * `--strip-meter: vu` and show `.strip-vu`). Only the meter that shows moves, in each frame.
 */

import { Pod22Rack8 } from '../../src/meters/pod22';
import { installKnobDefs, moveVane, vuMeterSvg } from '../../src/modules/insert-rack';

/**
 * The scale of a channel's bars: each mark, the number of its segment from the top (of the sixteen, pod22-micro.ts) and
 * its colour. HTML (HyperText Markup Language) beside the bars, not in their drawing: the bars stretch, the numbers must not.
 */
const SCALE: [string, number, string][] = [['PK', 0, 'red'], ['+6', 3, 'amber'], ['0', 6, 'red'], ['-6', 9, 'amber'], ['-12', 12, 'green'], ['-36', 15, 'green']];
/** A segment's middle, percent of the bar's height: 6 + 8 × its number, of 134 units. */
const scaleHtml = `<span class="mf-bar-scale" aria-hidden="true">${SCALE.map(([mark, segment, colour]) => `<b class="mf-mark-${colour}" style="top:${(((6 + 8 * segment) / 134) * 100).toFixed(2)}%">${mark}</b>`).join('')}</span>`;

/** Gives the slots of the bars, one for each channel (`cls`: the classes of the host). Why: Pod22Rack8 fills them. */
export const stripBars = (channels: number, className: string, title = ''): string =>
  `<div class="${className} strip-bars"${title ? ` title="${title}"` : ''}>${Array.from({ length: Math.max(1, channels) }, (_, barIndex) => `<div class="wr-mix-meter" data-meter-ch="${barIndex}"></div>`).join('')}${/\bmf-bars\b/.test(className) && !/\bsg-bars\b/.test(className) ? scaleHtml : ''}</div>`;

/** Gives the vertical VU. Why: the .ca themes show it in place of the bars. */
export const stripVu = (): string => `<div class="strip-vu ir-vu" aria-hidden="true">${vuMeterSvg()}</div>`;

/** True when the theme shows the VU. The CSS tells it. The value is read again when the classes of the body change. */
let vu: boolean | null = null;
/** Tells if the theme shows the VU. Why: only the meter that shows moves. */
const vuTheme = (): boolean => {
  if (vu === null) {
    vu = getComputedStyle(document.body).getPropertyValue('--strip-meter').trim() === 'vu';
    new MutationObserver(() => { vu = null; }).observe(document.body, { attributes: true, attributeFilter: ['class'] });
  }
  return vu;
};

/** What a strip says of line-up tone (XTM (Ward-Beck XTM console) issue 403): the generator, and whether the strip is on. */
export interface StripTone { from: string; on: boolean }

/** Gives the tone of a channel or a sub-group of the TAP's answer, null for none. An older TAP has no `tone`. */
export const toneOf = (strip: { tone?: boolean; tone_from?: string; on: boolean } | null | undefined): StripTone | null =>
  strip?.tone ? { from: strip.tone_from || 'a generator', on: strip.on } : null;

/** One strip meter: its key, its bars, the SVGs of bars that stretch (the M470R's), its needle, its VU, its module, the
 *  element that holds the meter, and the tone that its TONE mark shows now ('': no mark). */
interface Strip { key: string; rack: Pod22Rack8 | null; tall: HTMLCollectionOf<SVGSVGElement> | null; needle: Element | null; vu: HTMLElement | null; module: HTMLElement; host: HTMLElement; tone: string }

/** The meters of each strip below a root, after a render: `[data-strip-meter="<key>"]` holds `.strip-bars` and
 *  `.strip-vu`. Why: the FADERS and SUMMING views move all their meters in one paint. */
export class StripMeters {
  private strips: Strip[] = [];
  private resizeObserver: ResizeObserver | null = null;

  /** Finds the meters below `root`. Call it after each render of `root`. */
  bind(root: HTMLElement): void {
    installKnobDefs();
    this.strips = [...root.querySelectorAll<HTMLElement>('[data-strip-meter]')].map((module) => {
      const bars = module.querySelector<HTMLElement>('.strip-bars');
      const vuElement = module.querySelector<HTMLElement>('.strip-vu');
      return { key: module.dataset.stripMeter!, rack: bars ? this.rackOf(bars) : null, tall: bars?.classList.contains('mf-bars') && !bars.classList.contains('sg-bars') ? bars.getElementsByTagName('svg') : null, needle: vuElement?.querySelector('.ir-vu-needle') ?? null, vu: vuElement, module: module.closest<HTMLElement>('.wbs-mod') ?? module, host: module, tone: '' };
    });
    // The content box of each module comes from its ResizeObserver, after the layout of the page and before its paint.
    // Nothing is read from the page here (XTM (Ward-Beck XTM console)#66: the first size() of a render forced about 0.5 s of layout on a page
    // with 100k elements).
    this.resizeObserver?.disconnect();
    this.resizeObserver = new ResizeObserver((entries) => entries.forEach((entry) => this.size(entry.target as HTMLElement, entry.contentRect.width)));
    for (const st of this.strips) if (st.vu) this.resizeObserver.observe(st.module);
  }

  /** The bar meters built in each host, with its slots and whether they stretch. */
  private built = new WeakMap<HTMLElement, { rack: Pod22Rack8; slots: Element[]; stretched: boolean }>();

  /**
   * Gives the bar meter of a host: the one built before, when the host still has the same slots.
   *
   * Why: a draw of the rack keeps most modules. A new meter for each strip at each draw emptied and built all the
   * bars again, and lost their held peaks (XTM (Ward-Beck XTM console) #264).
   */
  private rackOf(bars: HTMLElement): Pod22Rack8 {
    const slots = Array.from(bars.querySelectorAll('[data-meter-ch]')), stretched = bars.classList.contains('mf-route-bars');
    const kept = this.built.get(bars);
    // All slots empty (not drawn yet: the VU theme) or all filled.
    if (kept && kept.stretched === stretched && kept.slots.length === slots.length && kept.slots.every((slot, slotIndex) => slot === slots[slotIndex])
      && slots.every((slot) => !slot.firstChild === !slots[0]!.firstChild)) return kept.rack;
    // the channel's bars are the POD-22's sixteen segments (user, 2026-12-25: "use the lower resolution pod 22 vertical
    // one for the channel LED indicators")
    const rack = new Pod22Rack8(bars, 8, false, bars.classList.contains('mf-bars'));
    this.built.set(bars, { rack, slots, stretched });
    return rack;
  }

  /** Sets the one size of the VU: 22 / 55.49 of the panel of the module (its content box) wide, 80 / 55.49 tall. */
  private size(module: HTMLElement, width: number): void {
    // Do nothing when the strip has the same width as before.
    if (width <= 0 || module.dataset.vuW === String(width)) return;
    module.dataset.vuW = String(width);
    module.style.setProperty('--strip-vu-w', `${((width * 22) / 55.49).toFixed(1)}px`);
    module.style.setProperty('--strip-vu-h', `${((width * 80) / 55.49).toFixed(1)}px`);
  }

  /**
   * Shows or takes away the TONE mark of a strip: lit while the strip is on, outlined while it is off. The mark is
   * made when a strip first carries tone, not with the strip. Its tooltip names the generator.
   *
   * Why: a strip must say that it carries line-up tone before it goes to air (XTM issue 403).
   */
  private mark(strip: Strip, tone: StripTone | null): void {
    const shown = tone ? `${tone.on ? 'on' : 'off'} ${tone.from}` : '';
    if (shown === strip.tone) return;
    strip.tone = shown;
    let mark = strip.host.querySelector<HTMLElement>(':scope > .tone-mark');
    if (!tone) { mark?.remove(); return; }
    if (!mark) {
      mark = document.createElement('span');
      mark.className = 'tone-mark';
      mark.textContent = 'TONE';
      mark.setAttribute('role', 'status');
      strip.host.classList.add('tone-host');
      strip.host.append(mark);
    }
    mark.classList.toggle('tone-mark-off', !tone.on);
    mark.title = `TONE: this strip carries line-up tone from ${tone.from}. ${tone.on ? 'TONE OFF in the footer closes it.' : 'The strip is off.'}`;
    mark.setAttribute('aria-label', `Tone from ${tone.from}${tone.on ? '' : ', strip off'}`);
  }

  /** Moves each meter for one frame. `levels(key)`: the channels of the strip in dBFS, null when there is no TAP.
   *  `tone(key)`: the line-up tone on the strip, null for none (left out: no marks). */
  paint(levels: (key: string) => number[] | null, tone?: (key: string) => StripTone | null): void {
    const needle = vuTheme();
    for (const strip of this.strips) {
      if (tone) this.mark(strip, tone(strip.key));
      const levelsNow = levels(strip.key);
      if (needle) {
        if (strip.needle) moveVane(strip.needle, levelsNow && levelsNow.length ? Math.max(...levelsNow) + 18 : -30);
      } else {
        strip.rack?.render(levelsNow ? { peak: levelsNow, rms: levelsNow } : null);
        // The bars of a channel are stretched to their place (faders.css .mf-route-bars, .mf-fm > .mf-bars): only their height. The
        // render draws the SVG (Scalable Vector Graphics), so the attribute is set after it.
        if (strip.tall) for (const graphic of strip.tall) if (!graphic.hasAttribute('preserveAspectRatio')) graphic.setAttribute('preserveAspectRatio', 'none');
      }
    }
  }
}
