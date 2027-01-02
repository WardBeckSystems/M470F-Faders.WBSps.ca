/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The auxiliary sends bucket: eight strips a bank (M470S) whose only fader is the send of the channel to one picked auxiliary
 * bus, the CHANNELS module (M470B), and the M479S that picks the auxiliary bus and has its master.
 *
 * Why: a foldback mix is ridden on faders, not on small knobs. The channel faders never change their job: this is a
 * bucket of its own, so a send is never taken for a channel level (XTM (Ward-Beck XTM console) #431). Its slider is
 * `data-mf-send`, never `data-mf="lvl"`; it writes only `{ch, aux, …}` to the Audio Tap, and it never moves the map.
 * The face says what it is from across the room: a band and the caps in the auxiliary colour, `A3` on every cap, a
 * screen `auxiliary 3`, and a scale of true decibels (+10 at the top, 0 three quarters up) that every look shows.
 *
 * Used by: src/app.ts (AuxiliarySendsView on the auxiliarySendsStage).
 */
import { patchRack } from '../../src/modules/rack-patch';
import { shownFrames, isShown, onShown } from '../../src/modules/visible-loop';
import { PG_CAP, installPgDefinitions } from '../../src/modules/pg-fader';
import { maskingTape, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { moveDial, SQVU_DEFINITIONS } from '../../src/modules/square-vu';
import { escapeMarkup } from '../../src/core/escape-markup';
import { announce } from '../../src/app/announce';
import { onState } from '../../src/state/statebase';
import { channelsHtml, channelsClick, consoleViews, bankOf, BANK, banksPerRow } from '../../src/modules/channels-bank';
import { bankInUse, SHOWS_EVENT } from '../../src/core/shows';
import { PINNED_STRIPS_EVENT } from '../../src/core/pinned-strips';
import { faders, CHANNELS, FADER_OFF, type FaderCh } from './faders';
import { NO_TAP_WHY, names, auxiliaryRotation } from './M470F';
import { channelName } from './placed';
import { winkKey } from './strip-keys';
import { openAuxiliaryPan } from './aux-pan';
import { auxiliaryMasterRow } from './summing';
import { auxiliaryNames } from './bus-names';
import { shellOf, banksNowShown } from './lazy-banks';
import { nameSendControls } from './parameter-names';
import { SEND_MARKS, SEND_OFF, sendCapPosition, sendFaderPosition, sendFeeds, sendMark, sendOfCap } from './send-taper';
import { AUXILIARY_BUSES, AUXILIARY_PICKED_EVENT, pickAuxiliary, pickedAuxiliary, wireAuxiliaryOpen } from './auxiliary-pick';

export { pickAuxiliary, pickedAuxiliary } from './auxiliary-pick';

/** Gives how many auxiliary sends the strips of this Audio Tap have: eight, or four on an older one. */
export const sendCount = (): number => Math.min(AUXILIARY_BUSES, (faders.online && faders.s.channels[0]?.aux.length) || AUXILIARY_BUSES);

/** Gives the auxiliary bus that the bucket shows now: the pick of this window, or 1 where this Audio Tap does not have it. */
export const shownAuxiliary = (): number => pickedAuxiliary(sendCount());

/** Gives the name on the tape of an auxiliary bus, or '' with no tape. */
const auxiliaryName = (auxiliary: number): string => auxiliaryNames.text[String(auxiliary)] ?? '';

/** The scale of a send fader, of its own class: the looks that hide the numbers of a channel fader show these. */
const scale = (side: string): string =>
  `<span class="send-scale${side}" aria-hidden="true">${SEND_MARKS.map(([decibels, text]) => `<b style="--at:${sendFaderPosition(decibels)}"${text === '∞' ? ' class="send-scale-off"' : ''}>${text}</b>`).join('')}</span>`;
const SEND_SCALES = scale('') + scale(' send-scale-right');

/**
 * Gives why a send that is on does not reach its bus, or '': the channel is off, or the send is after the fader and
 * the fader is shut. Why: the cap stays where it is, so the strip must say why the bus is silent.
 */
export function sendBlocked(channel: FaderCh, auxiliary: number): '' | 'CH OFF' | 'FADER OFF' {
  const send = channel.aux[auxiliary - 1];
  if (!send || !sendFeeds(send)) return '';
  if (!channel.on) return 'CH OFF';
  return !send.pre && channel.level_db <= FADER_OFF ? 'FADER OFF' : '';
}

/** Gives the words of a send for its title and for a screen reader. */
function sendWords(channel: FaderCh, auxiliary: number): string {
  const send = channel.aux[auxiliary - 1], tap = send.pre ? 'PRE' : 'POST';
  const level = send.on === false ? `off (kept: ${tap} ${sendMark(send.level_db)})` : `${tap} ${sendMark(send.level_db)}`;
  const blocked = sendBlocked(channel, auxiliary);
  return `CH ${channel.ch} to AUX ${auxiliary}: ${level}${blocked ? `. ${blocked}` : ''}`;
}

/** Gives the fader of a send: its two scales, the mark of a kept level, the cap with `A3` on it, and the slider. */
function sendFader(channel: FaderCh, auxiliary: number): string {
  const send = channel.aux[auxiliary - 1], position = sendCapPosition(send);
  const kept = send.on === false && send.level_db > SEND_OFF ? `<i class="sends-kept" style="--kept:${sendFaderPosition(send.level_db).toFixed(3)}" aria-hidden="true"></i>` : '';
  return `<div class="pgf mf-pg sends-pg" style="--pos:${position.toFixed(3)}">${SEND_SCALES}<i class="pgf-slot" aria-hidden="true"></i>${kept}${PG_CAP}<b class="sends-cap-mark" aria-hidden="true">A${auxiliary}</b>
        <input type="range" class="pgf-range" data-mf-send="${auxiliary}" data-detents="${sendFaderPosition(0).toFixed(3)}" min="0" max="1" step="0.001" value="${position.toFixed(3)}" aria-label="${escapeMarkup(`CH ${channel.ch} send to AUX ${auxiliary}`)}" aria-valuetext="${escapeMarkup(sendWords(channel, auxiliary))}" title="${escapeMarkup(`${sendWords(channel, auxiliary)} (bottom = off; Ctrl + click or double-click: 0 dB; right click: PAN and REAR)`)}"${faders.online ? '' : ' disabled'}></div>`;
}

/**
 * Gives the HTML (HyperText Markup Language) of the M470S of a channel: the screen of the auxiliary bus, SEND and PRE,
 * the send fader, and the channel's tape. It has no channel ON, PAN, SOLO, source picker or channel meter.
 */
export function sendStripHtml(channelNumber: number, auxiliary: number): string {
  const channel = faders.ch(channelNumber), send = channel.aux[auxiliary - 1] ?? { level_db: SEND_OFF, pre: false, on: true };
  const name = channel.stereo ? `ST ${channelNumber}` : channelName(channelNumber), on = send.on !== false, blocked = sendBlocked(channel, auxiliary);
  return nameSendControls(`<section class="wbs-mod mf-mod sends-mod${faders.online ? '' : ' ir-idle'}" data-mf-mod="${channelNumber}" data-sends-auxiliary="${auxiliary}"${channelNumber > 1 && channelNumber % BANK === 1 ? ' data-rack-break="rack"' : ''} aria-label="${escapeMarkup(`M470S send of ${name} to AUX ${auxiliary}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M470S</span></div>
    <div class="mf-page sends-page">
      <div class="sends-screen"><b>AUX ${auxiliary}</b><span>${escapeMarkup(auxiliaryName(auxiliary))}</span></div>
      <div class="sends-keys">
        ${winkKey('data-mf-key="send"', on, 'green', 'SEND', `SEND: CH ${channelNumber} to AUX ${auxiliary} is ${on ? 'on' : 'off'}; push to switch it ${on ? 'off' : 'on'}`)}
        ${winkKey('data-mf-key="pre"', !!send.pre, 'amber', 'PRE', send.pre ? 'PRE: the send is taken before the fader; push for after the fader' : 'PRE: the send is taken after the fader; push for before the fader')}
      </div>
      <div class="sends-why" data-sends-why="${blocked}">${blocked}</div>
      <div class="mf-fm sends-fm">${sendFader({ ...channel, aux: channel.aux.length >= auxiliary ? channel.aux : [...channel.aux, ...Array.from({ length: auxiliary - channel.aux.length }, () => send)] }, auxiliary)}</div>
    </div>
    ${maskingTape(names, String(channelNumber), name, { className: 'mf-name', attributes: ` data-mf-name="${channelNumber}"` })}
    <div class="wbs-mod-does">SEND</div>
    <div class="mod-id" aria-hidden="true">SND${auxiliary}·${channelNumber}</div>
  </section>`, channelNumber, auxiliary);
}

/** Gives one auxiliary key of the M479S: its number and the name on its tape; disabled where this Audio Tap has no such send. */
function auxiliaryKey(auxiliary: number, picked: number, count: number): string {
  const name = auxiliaryName(auxiliary), missing = auxiliary > count;
  const title = missing ? `AUX ${auxiliary}: this Audio Tap has ${count} sends` : `AUX ${auxiliary}${name ? ` ${name}` : ''}: its sends on the faders of this bucket`;
  return `<button type="button" class="wbs-key sends-pick${auxiliary === picked ? ' lit' : ''}" data-sends-pick="${auxiliary}" aria-pressed="${auxiliary === picked}" title="${escapeMarkup(title)}"${missing ? ' disabled' : ''}><b>AUX ${auxiliary}</b><span>${escapeMarkup(name)}</span></button>`;
}

/**
 * Gives the HTML of the M479S of the row that starts at bank `bank`: the keys auxiliary 1-8 with their tape names, then ON,
 * the level and the meter of the master of the picked auxiliary bus (one row of the M479).
 */
export function sendBusModuleHtml(bank: number, auxiliary: number): string {
  const count = sendCount();
  const keys = Array.from({ length: AUXILIARY_BUSES }, (_, keyIndex) => auxiliaryKey(keyIndex + 1, auxiliary, count)).join('');
  return `<section class="wbs-mod mf-mod sg-mod sends-m479s${faders.online ? '' : ' ir-idle'}" data-sends-master="${auxiliary}" data-mf-bank="${bank}" aria-label="M479S: the auxiliary bus of the send faders, AUX ${auxiliary}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M479S</span></div>
    <div class="mf-page sends-master-page">
      <div class="sends-picks" role="group" aria-label="The auxiliary bus of the send faders">${keys}</div>
      <div class="sg-auxms sends-master">${auxiliaryMasterRow(auxiliary)}</div>
    </div>
    <div class="wbs-mod-does">AUX SENDS</div>
  </section>`;
}

/** The auxiliary sends bucket. Why: the XTM mounts one view for each stage, and calls build() once. */
export class AuxiliarySendsView {
  /** The slider in the hand, or null. The bucket is not drawn over it, and another auxiliary picked waits for its release. */
  private held: HTMLInputElement | null = null;
  /** A build was held back (a cap in the hand, a tape being written, or the bucket out of sight). */
  private owed = false;
  /** The rack as it was last built. */
  private built = '';
  /** The stamp of the Audio Tap's state at the last paint. */
  private stamp = -1;
  /** The banks a row holds (the width of the rack, in modules). */
  private per = 1;
  /** The banks whose strips are built; the others are empty panels (lazy-banks.ts). */
  private drawn = new Set<number>([bankOf(1)]);
  /** The empty panels of the rack. */
  private shells: HTMLElement[] = [];
  /** The time of the last POST of each control, milliseconds. */
  private last = new Map<string, number>();
  /** The frame request of the next build (0: none). */
  private soon = 0;

  constructor(private element: HTMLElement) {}

  /** Connects the bucket to the Audio Tap and sets its handlers. */
  build(): this {
    wireAuxiliaryOpen();
    document.addEventListener('rack-across', (acrossEvent) => { if ((acrossEvent.target as Element).contains(this.element)) this.across(+((acrossEvent as CustomEvent).detail?.n ?? 10)); });
    const was = this.element.closest<HTMLElement>('[data-rack-across]')?.dataset.rackAcross;
    if (was) this.per = banksPerRow(+was);
    faders.onChange(() => this.renderSoon());
    faders.watch(this.element);
    for (const eventName of [AUXILIARY_PICKED_EVENT, SHOWS_EVENT, PINNED_STRIPS_EVENT]) window.addEventListener(eventName, () => this.renderSoon());
    onState((storageKey) => /^xtm\.(faders|summing|placement)|names/.test(storageKey), () => this.renderSoon());
    this.element.addEventListener('input', (inputEvent) => this.moved(inputEvent, false));
    this.element.addEventListener('change', (changeEvent) => this.moved(changeEvent, true));
    this.element.addEventListener('pointerdown', (pointerEvent) => { this.held = (pointerEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf-send], input[data-mf]'); });
    for (const eventName of ['pointerup', 'pointercancel'] as const) window.addEventListener(eventName, () => { if (this.held) { this.held = null; if (this.owed) this.render(); } });
    this.element.addEventListener('dblclick', (doubleClick) => this.unity(doubleClick));
    this.element.addEventListener('contextmenu', (menuEvent) => this.panOf(menuEvent));
    this.element.addEventListener('click', (clickEvent) => this.clicked(clickEvent));
    onShown(this.element, (on) => { if (on && this.owed) this.render(); });
    this.render();
    shownFrames(this.element, () => this.paint());
    return this;
  }

  /** Takes the width of the rack in modules: as many banks a row as it holds. */
  private across(moduleCount: number): void {
    const per = banksPerRow(moduleCount);
    if (per !== this.per) { this.per = per; this.render(); }
  }

  /** Builds once in the next frame, for all the changes of this frame. */
  private renderSoon(): void { if (!this.soon) this.soon = requestAnimationFrame(() => { this.soon = 0; this.render(); }); }

  /** Gives the send slider under an event, with its channel and its auxiliary bus, or null. */
  private sendAt(pageEvent: Event): { slider: HTMLInputElement; channelNumber: number; auxiliary: number } | null {
    const slider = (pageEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf-send]');
    const channelNumber = +(slider?.closest<HTMLElement>('[data-mf-mod]')?.dataset.mfMod ?? 0);
    return slider && channelNumber ? { slider, channelNumber, auxiliary: +slider.dataset.mfSend! } : null;
  }

  /**
   * A cap or the master's knob moved: the drawing moves at once, and the value goes about 15 times a second and on
   * release. A send goes as `{ch, aux, level_db}`; a cap moved up from an off send carries `on: true` in the same POST.
   */
  private moved(pageEvent: Event, now: boolean): void {
    const master = (pageEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf^="am"]');
    if (master) return this.masterMoved(master, now);
    const at = this.sendAt(pageEvent);
    if (!at || !faders.online) return;
    at.slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', at.slider.value);
    const controlKey = `${at.channelNumber}:${at.auxiliary}`, time = performance.now();
    if (!now && time - (this.last.get(controlKey) ?? 0) < 66) return;
    this.last.set(controlKey, time);
    faders.set({ ch: at.channelNumber, aux: at.auxiliary, ...sendOfCap(+at.slider.value, faders.ch(at.channelNumber).aux[at.auxiliary - 1]) });
  }

  /** The level knob of the auxiliary master moved. */
  private masterMoved(slider: HTMLInputElement, now: boolean): void {
    const masterNumber = +slider.dataset.mf!.slice(2), time = performance.now();
    slider.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxiliaryRotation(+slider.value)}deg`);
    if (!now && time - (this.last.get(`master:${masterNumber}`) ?? 0) < 66) return;
    this.last.set(`master:${masterNumber}`, time);
    faders.set({ aux_master: masterNumber, level_db: +slider.value });
  }

  /** A double-click, or Control + click (src/modules/ctrl-reset.ts): the send, or the master, to 0 decibels. */
  private unity(doubleClick: Event): void {
    const slider = (doubleClick.target as HTMLElement).closest<HTMLInputElement>('input[data-mf-send], input[data-mf^="am"]');
    if (!slider) return;
    slider.value = slider.dataset.mfSend ? String(sendFaderPosition(0)) : '0';
    this.moved(doubleClick, true);
    this.render();
  }

  /** A right click on a send fader: where that send sits, its PAN and REAR (aux-pan.ts). */
  private panOf(menuEvent: Event): void {
    const at = this.sendAt(menuEvent);
    if (!at || !faders.online) return;
    menuEvent.preventDefault();
    menuEvent.stopPropagation();
    openAuxiliaryPan(at.channelNumber, at.auxiliary);
  }

  /** A click in the bucket: the CHANNELS module, a tape, an auxiliary key, the master's ON, SEND or PRE of a strip. */
  private clicked(clickEvent: Event): void {
    if (channelsClick(clickEvent, 'auxiliarysends')) return;
    const target = clickEvent.target as HTMLElement;
    const nameTape = target.closest<HTMLElement>('.mf-name[data-mtape]');
    if (nameTape) { clickEvent.stopPropagation(); editTape(nameTape, nameTape.dataset.amName ? auxiliaryNames : names, () => this.render(), 16); return; }
    const pick = target.closest<HTMLElement>('[data-sends-pick]');
    if (pick) { pickAuxiliary(+pick.dataset.sendsPick!); announce(`AUX ${pick.dataset.sendsPick} sends on the faders`); return; }
    const key = target.closest<HTMLElement>('[data-mf-key]');
    if (!key) return;
    if (!faders.online) { announce(`No change. ${NO_TAP_WHY}`); return; }
    this.keyPushed(key);
    this.render();
  }

  /** The ON of the auxiliary master, or SEND or PRE of a strip. */
  private keyPushed(key: HTMLElement): void {
    const keyName = key.dataset.mfKey!, master = /^am(\d)$/.exec(keyName);
    if (master) { faders.set({ aux_master: +master[1], on: !(faders.s.aux_masters[+master[1] - 1]?.on ?? true) }); return; }
    const strip = key.closest<HTMLElement>('[data-mf-mod][data-sends-auxiliary]');
    if (!strip) return;
    const channelNumber = +strip.dataset.mfMod!, auxiliary = +strip.dataset.sendsAuxiliary!, send = faders.ch(channelNumber).aux[auxiliary - 1];
    if (!send) return;
    if (keyName === 'send') { const on = send.on === false; faders.set({ ch: channelNumber, aux: auxiliary, on }); announce(`Channel ${channelNumber} send to AUX ${auxiliary} ${on ? 'on' : 'off'}`); }
    else if (keyName === 'pre') faders.set({ ch: channelNumber, aux: auxiliary, pre: !send.pre });
  }

  /** Gives the modules of the bucket: each row its strips, then its CHANNELS module and its M479S. */
  private modules(auxiliary: number): string {
    const per = this.per, row = BANK * per;
    const available = (channelNumber: number) => !bankInUse(bankOf(channelNumber)) && !faders.ch(channelNumber).flow;
    return Array.from({ length: CHANNELS }, (_, channelIndex) => {
      const channelNumber = channelIndex + 1, first = channelNumber - ((channelNumber - 1) % row), lead = bankOf(first);
      let moduleHtml = sendStripHtml(channelNumber, auxiliary).replace(' data-rack-break="rack"', '');
      if (available(channelNumber)) moduleHtml = moduleHtml.replace('class="', 'class="mf-available ');
      if (channelNumber > 1 && channelNumber === first) moduleHtml = moduleHtml.replace(/^<(\w+) /, '<$1 data-rack-break="rack" ');
      const strip = this.drawn.has(bankOf(channelNumber)) ? moduleHtml : shellOf(moduleHtml);
      if (channelNumber % row !== 0 && channelNumber !== CHANNELS) return strip;
      const end = channelsHtml(lead, consoleViews('auxiliarysends'), per, true) + sendBusModuleHtml(lead, auxiliary);
      return strip + (this.drawn.has(lead) ? end : shellOf(channelsHtml(lead, consoleViews('auxiliarysends'), per, true)) + shellOf(sendBusModuleHtml(lead, auxiliary)));
    }).join('');
  }

  /** Draws the bucket again, except while a cap is in the hand, a tape is written, or the bucket is out of sight. */
  private render(): void {
    installPgDefinitions();
    if (!document.getElementById('sqvu-defs')) document.body.insertAdjacentHTML('beforeend', SQVU_DEFINITIONS);
    if (this.held || tapeBusy(this.element) || (this.built && !isShown(this.element))) { this.owed = true; return; }
    this.owed = false;
    const auxiliary = shownAuxiliary();
    const html = `<div class="wbs-bay mf-bay sends-bay" data-sends-auxiliary="${auxiliary}">${this.modules(auxiliary)}</div>`;
    if (html === this.built && this.element.querySelector('.mf-bay')) return;
    this.built = html;
    patchRack(this.element, html);
    this.shells = Array.from(this.element.querySelectorAll<HTMLElement>('[data-mf-shell]'));
    this.stamp = -1;
  }

  /**
   * In each frame: builds a bank that came on screen, and after a change at the Audio Tap (automation, LOGIC, another
   * window) moves the caps, or builds again with no cap in the hand. The cap in the hand is never moved.
   */
  private paint(): void {
    if (banksNowShown(this.element, this.shells, this.drawn, this.owed)) this.render();
    this.paintMaster();
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
    if (!this.held) { this.render(); return; }
    this.element.querySelectorAll<HTMLInputElement>('input[data-mf-send]').forEach((slider) => {
      if (slider === this.held) return;
      const send = faders.ch(+slider.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!).aux[+slider.dataset.mfSend! - 1];
      if (!send) return;
      const position = sendCapPosition(send).toFixed(3);
      if (slider.value !== position) { slider.value = position; slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', position); }
    });
  }

  /** Moves the square meter of the picked auxiliary master, from the auxiliary bus of the Audio Tap (−20 dBFS reads 0 on the meter). */
  private paintMaster(): void {
    this.element.querySelectorAll<HTMLElement>('[data-am-vu]').forEach((meter) => {
      const level = faders.online ? faders.s.buses.aux.dbfs[+meter.dataset.amVu!] ?? -120 : -120, needle = meter.querySelector('.ir-vusq-needle');
      if (needle) moveDial(needle, level + 20);
    });
  }
}
