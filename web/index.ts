/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CONSOLE: 128 M470F fader modules (M470F.ts) in sixteen racks of eight (25-128 are not placed: the
 * user's own; a bank's strips are built only when its tab first shows, drawShown). Each module has two pages, FADER and ROUTE. Each FADERS rack ends with a CHANNELS module (Channels.WBSps.ca)
 * that banks the console.
 *
 * Why: the user asked for a rack of faders (user, 2026-12-06: "a rack of faders from the AMS81"). This file draws the
 * racks, handles the clicks and the drags, and paints the faders and meters. faders.ts is the TAP client
 * (SUB MODULE - Faders.WBSps.ca/rust → /api/faders). Without the TAP, the rack is dim.
 *
 * Used by: src/app.ts (FadersView, for the FADERS and FADER ROUTE racks).
 */

import { openAuxiliaryPan } from './aux-pan';
import { paired, PAIR_EQUALISER_EVENT } from './rack-pair';
import { patchRack } from '../../src/modules/rack-patch';
import { InsertRack } from '../../src/modules/insert-rack';
import { CONSOLE_EQUALISER_FACES } from './console-inserts';
import { StripMeters, toneOf } from './strip-meter';
import { racks } from '../../src/audio/engine/racks';
import { setSign } from '../../src/modules/module-behaviour';
import { sourceGone } from './lost-source';
import { shownFrames, isShown, onShown } from '../../src/modules/visible-loop';
import { faders, CHANNELS, SUBS, faderDecibels, faderPosition, FADER_OFF } from './faders';
import { chooseAutomation } from './automation-keys';
import { listenKeyAt } from './listen-keys';
import { tapOrHold } from '../../src/core/tap-or-hold';

import { pushRot } from '../../src/modules/elma-knob';
import { announce } from '../../src/app/announce';
import { mayAct } from '../../src/core/two-presses';
import { footLine } from '../../src/app/foot-line';
import { gcaSpoken } from './group-names';
import { positionOf, faderModuleHtml, NO_TAP_WHY, setAuxiliaryPage, auxiliaryRotation, sensitivityRotation, names, levelOf, faderCapPosition, depthOf, panOf, pushOf, pullOf, placed, placedLive, followTap, movingAtTap, tapeStack, setTapeStack, stackSource, sendOfPosition, sendPosition, paintSendKnob } from './M470F';
import { placement, placementLive, onPlacement, type PlaceLink } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { installPgDefinitions } from '../../src/modules/pg-fader';
import { editTape, tapeBusy } from '../../src/modules/masking-tape';
import { microphoneExtra, loadMicrophones, anyMicrophone } from './mic-panel';
import { boardSource, openBoardOf } from '../../src/modules/board-parts';
import { pressInputKey, setSensitivity, setShownSource, shownFlow, shownInput, shownSensitivity } from './second-input';
import { secondInputExtra, withParts } from './second-input-board';
import { routingExtra, withMicrophone } from './routing-circuit';
import { channelsHtml, channelsClick, consoleViews, bankOf, bankTo, BANK, banksPerRow, setBanksAvailable } from '../../src/modules/channels-bank';
import { setPinned, PINNED_STRIPS_EVENT } from '../../src/core/pinned-strips';
import { pinnedStripsHtml } from './pinned-strips';
import { shellOf, banksNowShown } from './lazy-banks';
import './pin-menu';
import { bankInUse, SHOWS_EVENT } from '../../src/core/shows';
import { m526Html } from '../../SUB MODULE - Status.WBSps.ca/web/m526';
import { m524aHtml, wireM524a } from '../../SUB MODULE - Status.WBSps.ca/web/m524a';

/** The localStorage key of the flipped strips: { faders: [n …], fadersroute: [n …] }. */
const FLIP_KEY = 'xtm.faders.flip';
/** Reads the flipped strips of a rack. Why: a strip turned to its other face stays turned after a reload and in a .WBS. */
function flipLoad(rack: string): Set<number> {
  try {
    const saved = (JSON.parse(localStorage.getItem(FLIP_KEY) || '{}') ?? {})[rack];
    return new Set(Array.isArray(saved) ? saved.filter((channelNumber): channelNumber is number => Number.isInteger(channelNumber) && channelNumber >= 1 && channelNumber <= CHANNELS) : []);
  } catch { return new Set(); }
}
/** Writes the flipped strips of a rack (none: the rack's entry goes). Why: flipLoad reads them back. */
function flipSave(rack: string, set: Set<number>): void {
  try {
    const all = JSON.parse(localStorage.getItem(FLIP_KEY) || '{}') ?? {};
    if (set.size) all[rack] = [...set].sort((first, second) => first - second); else delete all[rack];
    if (Object.keys(all).length) localStorage.setItem(FLIP_KEY, JSON.stringify(all)); else localStorage.removeItem(FLIP_KEY);
  } catch { /* private window */ }
}

/** The FADERS or FADER ROUTE rack view. Why: the XTM (Ward-Beck XTM console) mounts one view for each rack. */
export class FadersView {
  /** The channels turned to the other face (M470F in the ROUTE rack, M470R in the FADERS rack), kept (flipLoad). */
  private route = new Set<number>();
  private held = false;      // A fader or knob is in the hand: do not draw over it.
  /** The client stamp of the last paint. */
  private stamp = -1;
  /** True while this rack shows together with the other half of the console (rack-pair.ts). */
  private paired = false;
  private last = new Map<string, number>(); // The time of the last send of each control (about 15 a second).
  /** `routeRack`: the FADERS ROUTE rack, with each M470F on its ROUTE page (user, 2026-12-06: "When the faders are on
   *  the bottom the routing should open up top", "and visa versa"). */
  /** The channels turned to their equaliser face, in this rack only (user, 2026-12-13: `"pushing these EQ buttons should only`
   *  `flip the EQ of the module being pushed"`), kept as the flips are (flipLoad, `'<rack>eq'`). */
  private eq = new Set<number>();
  /** `only`: the PINS bucket (pinned-strips.ts, XTM #441). It gives the channels to draw: only those strips, each with the pinned foot keys, without CHANNELS and status modules, empty panels, flips, pairing or circuit boards. */
  constructor(private element: HTMLElement, private routeRack = false, private only: (() => readonly number[]) | null = null) { this.route = flipLoad(this.rackKey); this.eq = flipLoad(`${this.rackKey}eq`); }
  /** The name of this rack in the kept flips ('faders' or 'fadersroute'). */
  private get rackKey(): 'faders' | 'fadersroute' { return this.routeRack ? 'fadersroute' : 'faders'; }

  /** Connects the view to the TAP, the racks and the placement, and sets the event handlers. Why: the XTM calls it once. */
  build(): this {
    // the rack's width in modules (rack-ratio.ts): as many banks a row as it holds, built again when that changes
    const across = (bankCount: number) => { const per = banksPerRow(bankCount); if (per !== this.per) { this.per = per; this.render(); } };
    document.addEventListener('rack-across', (acrossEvent) => { if ((acrossEvent.target as Element).contains(this.element)) across(+((acrossEvent as CustomEvent).detail?.n ?? 10)); });
    const was = this.element.closest<HTMLElement>('[data-rack-across]')?.dataset.rackAcross;
    if (was) this.per = banksPerRow(+was);
    faders.onChange(() => this.renderSoon());
    faders.watch(this.element);
    window.addEventListener(PAIR_EQUALISER_EVENT, (pairEvent) => {
      if (!this.routeRack) return;
      const channelNumber = (pairEvent as CustomEvent<{ channel: number }>).detail.channel;
      if (!this.eq.delete(channelNumber)) this.eq.add(channelNumber);
      flipSave(`${this.rackKey}eq`, this.eq);
      this.render();
    });
    racks.onChange(() => this.renderSoon());
    racks.watch(this.element);
    // Channel n is position n of the placement: its name and level. The placement is polled while the faders show.
    this.follow();
    onPlacement(() => this.follow());
    // a show on or off the air, or another one shown: the blocks of channels in use change with it
    window.addEventListener(SHOWS_EVENT, () => this.renderSoon());
    // a strip pinned or let go: the PIN key of the CHANNELS modules lights while any strip is pinned
    window.addEventListener(PINNED_STRIPS_EVENT, () => this.renderSoon());
    // A name or a tape changed in another window (the statebase). Only the keys of the faders, of the placement and the
    // names (user, 2026-12-10: "when i let go of a fader things get slow": each statebase change built all the strips again).
    onState((storageKey) => /^xtm\.(faders|placement)|names/.test(storageKey), () => this.renderSoon());
    this.render();
    // The circuit board of a strip (hold its model number; src/modules/module-board.ts): its channel is its copy, and the
    // M470R has its microphone on it. #mix/mxl/m470r.3 opens it again.
    if (!this.only) boardSource({
      root: this.element,
      of: (module) => {
        const channelNumber = +(module.dataset.mfMod ?? 0), route = module.classList.contains('mf-route');
        return channelNumber ? { id: `${route ? 'm470r' : 'm470f'}${channelNumber > 1 ? `.${channelNumber}` : ''}`, model: route ? 'M470R' : 'M470F', copy: channelNumber, open: async () => ({ ...withParts(route ? withMicrophone(routingExtra(channelNumber), microphoneExtra(channelNumber, () => shownInput(faders.ch(channelNumber))), () => this.microphoneAsked === channelNumber, () => { this.microphoneAsked = 0; }) : routingExtra(channelNumber), secondInputExtra(channelNumber)), stages: ['SENS', 'EQ', 'COMP', 'INSERT', '*'], levels: () => this.boardLevels(channelNumber) }) } : null;
      },
      find: (id) => {
        const match = /^m470([rf])(?:\.(\d+))?$/.exec(id);
        return match ? this.element.querySelector<HTMLElement>(`${match[1] === 'r' ? '.mf-route' : '.mf-mod:not(.mf-route)'}[data-mf-mod="${match[2] ?? 1}"]`) : null;
      },
    });
    this.element.addEventListener('change', (changeEvent) => {
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-mf-ch]');
      if (select) setShownSource(+select.dataset.mfCh!, select.value);
      const slider = (changeEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (slider) this.send(slider, true);
    });
    this.element.addEventListener('input', (inputEvent) => {
      const slider = (inputEvent.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (slider) this.send(slider, false);
    });
    this.element.addEventListener('pointerdown', (pointerEvent) => { if ((pointerEvent.target as HTMLElement).closest('input[data-mf]')) { this.held = true; this.refused.clear(); } });
    // On release: build again only if a build was held back while the fader moved (render() returned early).
    for (const eventName of ['pointerup', 'pointercancel'] as const) window.addEventListener(eventName, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } });
    // A rack that is not on the screen is drawn again once when it shows, not at each change while it is hidden.
    onShown(this.element, (on) => { if (on && this.owed) this.render(); });
    // a right click on an auxiliary knob: where that send sits (aux-pan.ts)
    this.element.addEventListener('contextmenu', (menuEvent) => {
      const knob = (menuEvent.target as HTMLElement).closest<HTMLElement>('.mf-send');
      const auxiliary = knob?.querySelector<HTMLElement>('[data-mf^="aux"]')?.dataset.mf?.slice(3);
      const channel = +(knob?.closest<HTMLElement>('[data-mf-mod]')?.dataset.mfMod ?? 0);
      if (!auxiliary || !channel || !faders.online) return;
      menuEvent.preventDefault();
      menuEvent.stopPropagation();
      openAuxiliaryPan(channel, +auxiliary);
    });
    this.element.addEventListener('dblclick', (doubleClick) => {
      const slider = (doubleClick.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!slider) return;
      // The fader to unity, its −15 mark; PAN, PUSH, PICK to the centre. An auxiliary send: off, or unity (0 decibels) on control + click (src/modules/ctrl-reset.ts).
      const unity = (doubleClick as MouseEvent & { unity?: boolean }).unity;
      // a send: the other tap at the same level, or 0 decibels on Control + click
      slider.value = slider.dataset.mf!.startsWith('aux') ? String(unity ? (Math.sign(+slider.value) || 1) * sendPosition({ level_db: 0, pre: false }) : -+slider.value) : slider.dataset.mf === 'lvl' ? String(faderPosition(0)) : '0';
      this.send(slider, true);
    });
    // ROUTER / FADER on a strip turned to its equaliser: back to that face, this strip only (before the equaliser face's own handler).
    this.element.addEventListener('click', (clickEvent) => {
      const target = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-eq] [data-ceq-to]');
      if (!target) return;
      clickEvent.stopPropagation();
      const channelNumber = +target.dataset.ceqCh!, route = target.dataset.ceqTo === 'fadersroute';
      this.eq.delete(channelNumber);
      flipSave(`${this.rackKey}eq`, this.eq);
      // paired: the router strip goes back to its router face; no strip turns over to the other half's face
      if (!this.paired && route !== (this.routeRack !== this.route.has(channelNumber))) { if (!this.route.delete(channelNumber)) this.route.add(channelNumber); flipSave(this.rackKey, this.route); }
      this.render();
    }, true);
    this.element.addEventListener('click', (clickEvent) => {
      // CHANNELS: the console to another bank. On the FADER ROUTE rack, ROUTE / equaliser / FADER turn the rack.
      // paired: the fader rack stays. Its equaliser bank key turns the router rack, and its ROUTE key has nothing to do.
      const turn = this.paired ? (clickEvent.target as HTMLElement).closest<HTMLElement>('.mf-banks [data-rack-to]') : null;
      if (turn && (this.routeRack ? turn.dataset.rackTo === 'faders' : true)) {
        clickEvent.stopPropagation();
        if (!this.routeRack && turn.dataset.rackTo === 'consoleeq') {
          window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: 'fadersroute', to: 'consoleeq', page: +(turn.closest<HTMLElement>('.mf-banks')?.dataset.mfBank ?? 0) } }));
        }
        return;
      }
      if (channelsClick(clickEvent, this.routeRack ? 'fadersroute' : 'faders')) return;
      const nameTape = (clickEvent.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nameTape) {
        clickEvent.stopPropagation();
        const channelNumber = +(nameTape.dataset.mfName ?? 0);
        editTape(nameTape, names, () => this.render(), 16, channelNumber && tapeStack(channelNumber).length ? () => { setTapeStack(channelNumber, []); } : undefined);
        return;
      }
      // A strip of an old tape: back to that source (its tape comes back to the top: stackSource).
      const back = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-back]');
      if (back) { clickEvent.stopPropagation(); if (faders.online) faders.set({ ch: +back.dataset.mfBack!, flow: back.dataset.mfBackFlow ?? '' }); return; }
      const automation = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-automation]');
      if (automation) { clickEvent.stopPropagation(); chooseAutomation(automation); return; }
      // Auxiliary 1-4 / 5-8 on every strip
      const ap = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-auxpage]');
      if (ap) { clickEvent.stopPropagation(); setAuxiliaryPage(+ap.dataset.mfAuxpage!); this.render(); return; }
      const key = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const module = key?.closest<HTMLElement>('[data-mf-mod]');
      if (!key || !module) return;
      const channelNumber = +module.dataset.mfMod!, keyName = key.dataset.mfKey!, channel = faders.ch(channelNumber);
      if (keyName === 'mic') { this.microphoneAsked = channelNumber; openBoardOf(module); return; } // TRANSDUCER: the microphone, on the circuit board.
      if (keyName === 'input') { pressInputKey(channelNumber, () => openBoardOf(module)); this.render(); return; } // IN 1 / IN 2 (second-input.ts)
      // a pinned strip (XTM #441): its home bank turns the console there, UNPIN lets it go; the strip in its bank stays
      if (keyName === 'home') { bankTo(bankOf(channelNumber)); return; }
      if (keyName === 'unpin') { setPinned(channelNumber, false); return; }
      if (keyName === 'gcas') { window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.rackKey, to: 'gca', page: 0 } })); return; }
      if (keyName === 'gca') { if (faders.online) faders.set({ ch: channelNumber, gca: ((channel.gca ?? 0) + 1) % 9 }); this.render(); return; }
      if (keyName === 'eq' && this.paired && !this.routeRack && CONSOLE_EQUALISER_FACES[channelNumber - 1]) {
        window.dispatchEvent(new CustomEvent(PAIR_EQUALISER_EVENT, { detail: { channel: channelNumber } }));
        return;
      }
      if (keyName === 'eq' && CONSOLE_EQUALISER_FACES[channelNumber - 1]) {
        // Only this strip turns to its equaliser (its CONSOLE equaliser module, the same copy as the CONSOLE equaliser rack); its ROUTER /
        // FADER keys turn it back (below).
        this.eq.add(channelNumber);
        flipSave(`${this.rackKey}eq`, this.eq);
        this.render();
        return;
      }
      if (keyName === 'eq') {
        window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.routeRack || this.paired ? 'fadersroute' : 'faders', to: 'consoleeq', page: Math.floor((channelNumber - 1) / 8) } }));
        return;
      }
      if (keyName === 'page' && this.paired) return; // the fader stays a fader, the router stays a router
      if (keyName === 'page') {
        // Only that channel turns over (user, 2026-12-09: "when a fader or router is push only that channel should show
        // up as a router the whole pannel should not change"). This is in each rack; the other rack does not open or close.
        // Kept per channel and per rack (user, 2026-12-13: a toggle that swaps one module between its router face and
        // its fader face, in either direction): localStorage, so it is in the whole-console .WBS too (config-whole.ts
        // takes every key). Only the face turns: no audio state changes.
        if (!this.route.delete(channelNumber)) this.route.add(channelNumber);
        flipSave(this.rackKey, this.route);
        this.render();
        return;
      }
      if (!faders.online) { if (keyName === 'on') announce(`Channel ${channelNumber}: no change. ${NO_TAP_WHY}`); return; }
      // The ON key of a channel that brings line-up tone back to a main while a show is ON AIR takes two presses (XTM
      // issue 400, the row tone_to_main; the TAP marks the strip, issue 403). Off always takes one press.
      const toneToMain = keyName === 'on' && !channel.on && channel.tone === true && (channel.m1 || channel.m2 || channel.subs.some(Boolean));
      if (toneToMain && !mayAct({ row: 'tone_to_main', target: `faders/${channelNumber}/on`, root: this.element, selector: `[data-mf-mod="${channelNumber}"] [data-mf-key="on"]`, words: `CH ${channelNumber} ON WITH TONE`, event: clickEvent })) return;
      // A wink key winks when it is pushed, through the draws that follow (render).
      if (key.classList.contains('mf-wink')) this.winked = { channelNumber: channelNumber, keyName: keyName, at: performance.now() };
      const sub = /^sub(\d)$/.exec(keyName), auxiliaryOn = /^aon(\d)$/.exec(keyName);
      if (keyName === 'on' || keyName === 'm1' || keyName === 'm2') {
        const now = !channel[keyName]; // set() changes c at once
        faders.set({ ch: channelNumber, [keyName]: now });
        if (keyName === 'on') announce(`Channel ${channelNumber} ${now ? 'on' : 'off'}`); // XTM#176: heard, not only seen
      } else if (keyName === 'solo_safe') faders.set({ ch: channelNumber, solo_safe: !channel.solo_safe }); // a setting: a click. SOLO, PFL and AFL: listenKeyAt
      else if (keyName === 'ins' || keyName === 'ins_pre_eq' || keyName === 'ins_post') faders.set({ ch: channelNumber, [keyName]: !channel[keyName] });
      else if (sub) { const subs = Array.from({ length: SUBS }, (_, subIndex) => !!channel.subs[subIndex]); subs[+sub[1] - 1] = !subs[+sub[1] - 1]; faders.set({ ch: channelNumber, subs }); }
      else if (auxiliaryOn) faders.set({ ch: channelNumber, aux: +auxiliaryOn[1], on: channel.aux[+auxiliaryOn[1] - 1].on === false });
      this.render();
    });
    // SOLO, PFL and AFL: a tap latches, a hold is momentary (XTM issue 405). The lamp follows at once, both ways.
    tapOrHold(this.element, (target) => listenKeyAt(target, () => this.render()));
    shownFrames(this.element, () => this.paint());
    return this;
  }

  /**
   * Moves the drawing of a fader or a knob at once, and sends the value about 15 times a second (and on release). A
   * placed channel also moves its position on the placement.
   *
   * Why: the control must move without delay, but the TAP must not get a POST for each pixel.
   */
  private send(slider: HTMLInputElement, now: boolean): void {
    // The range of the fader is the position of the cap (0 … 1). The level comes from the P&G taper (faders.ts faderDb).
    const channelNumber = +slider.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, keyName = slider.dataset.mf!, value = keyName === 'lvl' ? faderDecibels(+slider.value) : +slider.value;
    // a strip on a shut GCA is held (XTM #440): the test comes before the drawing, the POST and the map
    if (keyName === 'lvl' && this.refuse(slider, channelNumber, now)) return;
    if (keyName === 'lvl') slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', slider.value);
    else if (keyName === 'push' || keyName === 'pull') slider.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${pushRot(value)}deg`);
    else if (keyName === 'pan') slider.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${value * 135}deg`);
    else if (keyName === 'sens') slider.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${sensitivityRotation(value)}deg`);
    else paintSendKnob(slider, this.held);
    const id = `${channelNumber}:${keyName}`, time = performance.now();
    if (!now && time - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, time);
    const auxiliaryMatch = /^aux(\d)$/.exec(keyName);
    if (keyName === 'lvl') {
      faders.set({ ch: channelNumber, level_db: value });
      placed(channelNumber)?.setLevel(positionOf(channelNumber), value <= FADER_OFF ? -60 : value);
    }
    else if (keyName === 'pan' || keyName === 'push') {
      faders.set({ ch: channelNumber, [keyName]: value });
      // Position n of the placement moves with them (x, its depth).
      const placement = placed(channelNumber);
      if (placement) { const [across, depth] = placement.position(positionOf(channelNumber)); placement.setPosition(positionOf(channelNumber), keyName === 'pan' ? value : across, keyName === 'push' ? depthOf(value)! : depth); }
    } else if (keyName === 'pull') { faders.set({ ch: channelNumber, pull: value }); placedLive(channelNumber)?.setHeight?.(positionOf(channelNumber), -value); }
    else if (auxiliaryMatch) faders.set({ ch: channelNumber, aux: +auxiliaryMatch[1], ...sendOfPosition(+slider.value) });
    else if (keyName === 'sens') setSensitivity(channelNumber, value);
  }

  /** The strips whose fader was refused in this touch. Why: one foot line for each touch, and a group that opens during a refused drag does not make the cap jump to the finger. */
  private refused = new Set<number>();
  /**
   * Refuses a move of the fader of a held strip (its GCA (Group Control Amplifier) master is off or almost off, XTM #440):
   * the cap goes back to the level of the TAP, nothing is sent, and the first try of each touch says why at the foot.
   * Gives true when the move was refused. Why: a member raised unheard is a surprise when the group returns.
   */
  private refuse(slider: HTMLInputElement, channelNumber: number, now: boolean): boolean {
    const channel = faders.ch(channelNumber), first = !this.refused.has(channelNumber);
    if (first && !faders.held(channel)) return false;
    const at = faderCapPosition(channel.level_db).toFixed(3);
    slider.value = at;
    slider.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', at);
    if (first) {
      this.refused.add(channelNumber);
      footLine(`CH ${channelNumber}: ${gcaSpoken(channel.gca ?? 0)} is off. Its fader is held`, { key: { lettering: 'GCAS', name: 'GCAS: show the eight GCA masters', press: () => window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.rackKey, to: 'gca', page: 0 } })) } });
    }
    // a move without a hand on it (a key of the keyboard, a double-click) is one touch: the next one says why again
    if (now && !this.held) this.refused.delete(channelNumber);
    return true;
  }

  /** The placement that the rack follows. */
  private followed: PlaceLink | null = null;
  /** Stops the poll of the followed placement. */
  private unwatch: (() => void) | null = null;
  /** Follows the placement on the map: it is polled while this rack shows, and the rack is drawn again at a change (names). */
  private follow(): void {
    const placementNow = placement();
    if (placementNow !== this.followed) {
      this.unwatch?.();
      this.followed = placementNow;
      this.unwatch = placementNow?.watch(this.element) ?? null;
    }
    this.renderSoon();
  }
  /** The channel whose TRANSDUCER key asked for its board (0: none): the board then opens on the microphone. */
  private microphoneAsked = 0;
  /** Draws the rack again in the next frame. Why: the PINS bucket asks at each change of its list (pinned-strips.ts). */
  redraw(): void { this.renderSoon(); }
  /** The frame request of the next build (0: none). */
  private soon = 0;
  /** Builds once in the next frame, for all requests (a placement change made three: its pick, its poll, the statebase). */
  private renderSoon(): void { if (!this.soon) this.soon = requestAnimationFrame(() => { this.soon = 0; this.render(); }); }

  /** The level after the fader of channel n, and the buses that it feeds. Why: the face has them, so its circuit board asks the Tap for the input only. */
  private boardLevels(channelNumber: number): { online: boolean; out: number[] | null; from: string; to: string } {
    const channel = faders.ch(channelNumber), to = [channel.m1 && 'M1', channel.m2 && 'M2', ...channel.subs.map((assigned, subIndex) => assigned && `SUB ${subIndex + 1}`)].filter(Boolean).join(' ');
    return { online: faders.online, out: channel.flow ? channel.dbfs : null, from: '', to: to || 'NO BUS' };
  }

  /**
   * Draws the rack. It holds back while a control is in the hand, a tape is
   * edited, or the rack is hidden.
   *
   * Why: a change of shape needs new modules. Only the changed modules are drawn again (src/modules/rack-patch.ts).
   */
  /** Fills each new equaliser stand-in with the strip's CONSOLE equaliser module (an InsertRack of one, in the host's rack). */
  private equaliserMount(): void {
    this.element.querySelectorAll<HTMLElement>('.mf-eq-slot[data-mf-eq]:not([data-mf-eq-up])').forEach((slot) => {
      const channelNumber = +slot.dataset.mfEq!, face = CONSOLE_EQUALISER_FACES[channelNumber - 1];
      if (!face) return;
      slot.dataset.mfEqUp = '1';
      new InsertRack(slot, [{ ...face, rackBreak: false, after: undefined }], 'CEQ', { seen: this.element }).build();
    });
    this.equaliserFit();
  }
  /** The strips' height, seen: each equaliser in a strip's place is fitted to it (below). */
  private equaliserSeen: ResizeObserver | null = null;
  /**
   * Gives each equaliser standing in a strip's place the strips' zoom, so it is their height and one strip wide.
   *
   * Why: the CONSOLE equaliser module drawn at its own size stood taller than its row in every look (user, 2026-12-19: `"weird`
   * `EQ height"`); a module's top and bottom are always seen (modules fit the height).
   */
  private equaliserFit(): void {
    const fit = (): void => {
      const equalisers = Array.from(this.element.querySelectorAll<HTMLElement>('.mf-eq-slot .ir-slot > .wbs-mod'));
      if (!equalisers.length) return;
      // the zoom the bucket gives its strips (src/app/rack-ratio.ts sets it on each .ir-slot strip, not on the equaliser inside
      // its own slot): a strip that is seen
      const strip = Array.from(this.element.querySelectorAll<HTMLElement>('.mf-mod')).find((module) => module.offsetHeight > 0);
      const zoom = strip ? getComputedStyle(strip).zoom : '';
      equalisers.forEach((module) => { if (module.style.zoom !== zoom) module.style.zoom = zoom && zoom !== '1' ? zoom : ''; });
    };
    fit();
    if (!this.equaliserSeen) {
      // the module comes a moment later (its face loads lazily), and the strips change height with the window
      let owed = false;
      const soon = (): void => { if (owed) return; owed = true; requestAnimationFrame(() => { owed = false; fit(); }); };
      this.equaliserSeen = new ResizeObserver(soon);
      this.equaliserSeen.observe(this.element);
      new MutationObserver(soon).observe(this.element, { childList: true, subtree: true });
    }
  }
  private render(): void {
    installPgDefinitions();
    if (anyMicrophone()) loadMicrophones(() => this.render()); // The microphone sketches of the scribble strips (once: loadMicrophones keeps it).
    if (this.held || tapeBusy(this.element)) { this.owed = true; return; }
    // (#66: FADER ROUTE behind FADERS was drawn again with it, at each change from the TAP while it opened.)
    if (this.built && !isShown(this.element)) { this.owed = true; return; }
    this.owed = false;
    // A channel on a new source: a new tape on the old one (tape-stack.ts stackSource).
    if (faders.online) for (let channelNumber = 1; channelNumber <= CHANNELS; channelNumber++) stackSource(faders.ch(channelNumber));
    // Each FADERS bank ends with its CHANNELS module (Channels.WBSps.ca), in the space that its rack of ten has, with
    // its ROUTE · equaliser · FADER keys on every rack (user, 2026-12-13: `"I want to see the faders and the EQ buttons there"`).
    // A bank not shown yet is its modules' empty panels (shellOf): the strips are built when their tab first shows.
    // A wide rack holds `per` banks a row (user, 2026-12-14: "if there are this many module spaces... fill it with the
    // others"): their strips, one blank, then one CHANNELS module for the row ("the grouping modules should follow …
    // with a space between"). Each row starts its own rack.
    const per = this.per, row = BANK * per;
    const status = (first: number) => (this.routeRack ? m524aHtml(first) : m526Html(first));
    if (this.routeRack) wireM524a();
    // Banks no show on the air uses are AVAILABLE: nothing of them is changed or removed; a channel wakes while something
    // is routed to it (user, 2026-12-25: "as things get routed, the channels, EQs and faders come alive").
    const available = new Set<number>(Array.from({ length: CHANNELS }, (_, channelIndex) => channelIndex + 1)
      .filter((channelNumber) => !bankInUse(bankOf(channelNumber)) && !faders.ch(channelNumber).flow));
    setBanksAvailable(new Set(Array.from({ length: CHANNELS / BANK }, (_, bank) => bank)
      .filter((bank) => Array.from({ length: BANK }, (_, strip) => bank * BANK + strip + 1).every((channelNumber) => available.has(channelNumber)))));
    const mods = this.only ? pinnedStripsHtml(this.only()) : Array.from({ length: CHANNELS }, (_, channelIndex) => {
      // a strip turned to its equaliser: a stand-in, filled with its equaliser module once (equaliserMount); patchRack keeps it while it stays
      const channelNumber = channelIndex + 1;
      // paired: the kept flips wait; the fader rack is all faders, the router rack routers and equalisers
      const equaliser = this.eq.has(channelNumber) && !(this.paired && !this.routeRack) && CONSOLE_EQUALISER_FACES[channelNumber - 1];
      let moduleHtml = equaliser ? `<div class="mf-eq-slot" data-mf-eq="${channelNumber}"></div>` : faderModuleHtml(channelNumber, this.routeRack !== (!this.paired && this.route.has(channelNumber)));
      moduleHtml = moduleHtml.replace(' data-rack-break="rack"', '');
      if (available.has(channelNumber)) moduleHtml = moduleHtml.replace('class="', 'class="mf-available ');
      if (channelNumber > 1 && (channelNumber - 1) % row === 0) moduleHtml = moduleHtml.replace(/^<(\w+) /, '<$1 data-rack-break="rack" ');
      // the row's CHANNELS module too (XTM#170: its sixteen dot-matrix bank keys, 140 elements, were built on each of the
      // 16 banks, 15 of them hidden: +1,500 elements at launch)
      const lead = bankOf(channelNumber - ((channelNumber - 1) % row)), banks = channelsHtml(lead, consoleViews(this.routeRack ? 'fadersroute' : 'faders'), per);
      return (this.drawn.has(bankOf(channelNumber)) ? moduleHtml : shellOf(moduleHtml))
        // after the strips, CHANNELS, then the status module at the end of the row (user, 2026-12-20: "flip positions
        // here"): the M526 CHANNEL STATUS on FADERS (user, 2026-12-19: "a channel status module called an M526"), the
        // M524A COMPUTER STATUS on FADER ROUTE ("M524A should be a computer status module")
        + ((channelNumber % row === 0 || channelNumber === CHANNELS) ? (this.drawn.has(lead) ? banks : shellOf(banks)) + (this.drawn.has(lead) ? status(channelNumber - ((channelNumber - 1) % row)) : shellOf(status(channelNumber - ((channelNumber - 1) % row)))) : '');
    }).join('');
    // The same rack as the last time (the poll of a placement asks each second): build nothing (#66, a trace 2026-12-11:
    // the whole rack was built and fitted again at each poll, about 0.3 s each time).
    const html = `<div class="wbs-bay mf-bay${this.only ? ' mf-pinned-bay' : ''}">${mods}</div>`;
    if (html === this.built && this.element.querySelector('.mf-bay')) return;
    this.built = html;
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    patchRack(this.element, html);
    this.equaliserMount();
    this.meters.bind(this.element);
    this.findPainted();
    this.stamp = -1;
    // The key that was just pushed continues its wink where it was (faders.css .mf-wink-now).
    const winked = this.winked, elapsed = winked ? performance.now() - winked.at : 1e9;
    const element = winked && elapsed < 600 ? this.element.querySelector<HTMLElement>(`[data-mf-mod="${winked.channelNumber}"] .mf-wink[data-mf-key="${winked.keyName}"]`) : null;
    if (!element) this.winked = null;
    // A key updated in place keeps its classes (rack-patch.ts, #43): take the wink off the keys that are done.
    this.element.querySelectorAll<HTMLElement>('.mf-wink-now').forEach((key) => { if (key !== element) { key.classList.remove('mf-wink-now'); delete key.dataset.winkAt; } });
    if (element && winked && element.dataset.winkAt !== String(winked.at)) {
      // A new push of a key that kept its element: start its wink again.
      if (element.classList.contains('mf-wink-now')) { element.classList.remove('mf-wink-now'); void element.offsetWidth; }
      element.dataset.winkAt = String(winked.at);
      element.classList.add('mf-wink-now');
      element.style.setProperty('--wink-t', `${-elapsed}ms`);
    }
  }
  /**
   * The banks whose strips are built. The others are empty panels (shellOf) until their tab shows (drawShown).
   *
   * Why: XTM.WBSps.ca#39. One bank of 8 strips shows at a time, and each strip is about 210 elements: the 40 strips
   * of the other banks were 8,400 of the 16,500 elements at launch.
   */
  private drawn = new Set<number>([bankOf(1)]);

  /**
   * Builds the strips of a bank whose empty panels are now on the shown tab. The paint loop calls it in each frame.
   *
   * Why: the rack (src/app/rack-ratio.ts) puts .rack-spill on the modules of the tabs that do not show. An empty panel
   * that a fit has had (data-rack-seen) and that is without it is on screen, so its bank is built now (the panel has the module's place and width, so nothing moves).
   */
  private drawShown(): void {
    if (banksNowShown(this.element, this.shells, this.drawn, this.owed)) this.render();
  }

  /** The empty panels of the rack. */
  private shells: HTMLElement[] = [];
  /** The knobs and the sliders that paint() moves, with their channel. */
  private sliders: { slider: HTMLInputElement; keyName: string; channelNumber: number; knob: HTMLElement | null }[] = [];
  /** The fader caps that paint() moves, with their channel. */
  private caps: { fader: HTMLElement; channelNumber: number; slider: HTMLInputElement | null }[] = [];

  /**
   * Finds what paint() moves. render() calls it after each change of the rack.
   *
   * Why: paint() runs in each frame. A query of the rack (thousands of elements) in each frame cost more than the
   * paint (XTM (Ward-Beck XTM console) #264).
   */
  private findPainted(): void {
    const channelOf = (element: Element) => +element.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!;
    this.shells = Array.from(this.element.querySelectorAll<HTMLElement>('[data-mf-shell]'));
    this.sliders = Array.from(this.element.querySelectorAll<HTMLInputElement>('[data-mf-mod] input[data-mf]'), (slider) => ({ slider, keyName: slider.dataset.mf!, channelNumber: channelOf(slider), knob: slider.closest<HTMLElement>('.wr-pan') }));
    this.caps = Array.from(this.element.querySelectorAll<HTMLElement>('[data-mf-mod] .pgf.mf-pg'), (fader) => ({ fader, channelNumber: channelOf(fader), slider: fader.querySelector<HTMLInputElement>('input[data-mf="lvl"]') }));
  }

  /** The banks a row of the rack holds (banksPerRow of its width). */
  private per = 1;
  /** The wink key that was pushed last, and when. */
  private winked: { channelNumber: number; keyName: string; at: number } | null = null;
  /** The HTML (HyperText Markup Language) of the rack at the last build. */
  private built = '';
  /** A build was asked for while a fader was held (or the rack was hidden). */
  private owed = false;

  /**
   * Paints each frame while the rack shows: the caps and knobs (from the TAP and the placement), and the
   * meters.
   *
   * Why: the values change at each poll and on the map. A paint is faster than a new build of the rack.
   */
  private paint(): void {
    this.drawShown();
    // the other half of the console came on screen, or left it: the strips are drawn again (rack-pair.ts)
    const together = !this.only && paired(this.element, this.rackKey);
    if (together !== this.paired) { this.paired = together; this.element.classList.toggle('mf-paired', together); this.render(); }
    // The levels of the placement as they move (dragged on the map): the caps follow, but not the cap in the hand.
    // Each value is as the TAP has it, so that two windows on one TAP show the same (user, 2026-12-09: "say i have two
    // windows... and one local core... they should be mirrored no?"): caps, PAN / PUSH, PICK, SENS and the auxiliary knobs.
    if (!this.held) {
      if (faders.online) for (let channelNumber = 1; channelNumber <= CHANNELS; channelNumber++) followTap(faders.ch(channelNumber));
      for (const { slider, keyName, channelNumber, knob } of this.sliders) {
        const channel = faders.ch(channelNumber), auxiliaryMatch = /^aux(\d)$/.exec(keyName);
        const send = auxiliaryMatch ? channel.aux[+auxiliaryMatch[1] - 1] : undefined;
        const value = keyName === 'pull' ? pullOf(channel) : keyName === 'sens' ? shownSensitivity(channel) : send ? +sendPosition(send).toFixed(3) : undefined;
        if (value === undefined || +slider.value === value) continue;
        slider.value = String(value);
        if (send) paintSendKnob(slider, true);
        else knob?.style.setProperty('--rot', `${keyName === 'pull' ? pushRot(value) : sensitivityRotation(value)}deg`);
      }
      for (const { fader, channelNumber, slider } of this.caps) {
        const at = faderCapPosition(levelOf(faders.ch(channelNumber))).toFixed(3);
        if (fader.style.getPropertyValue('--pos') !== at) {
          fader.classList.toggle('mf-glide', movingAtTap(channelNumber));
          fader.style.setProperty('--pos', at);
          if (slider) slider.value = at;
        }
      }
      // PAN and PUSH from the position (dragged on the map).
      for (const { slider, keyName, channelNumber, knob } of this.sliders) {
        if (keyName !== 'pan' && keyName !== 'push') continue;
        const channel = faders.ch(channelNumber), push = keyName === 'push', value = push ? pushOf(channel) : panOf(channel), rot = `${(push ? pushRot(value) : value * 135).toFixed(1)}deg`;
        if (knob && knob.style.getPropertyValue('--rot') !== rot) { knob.style.setProperty('--rot', rot); slider.value = String(value); }
      }
    }
    // The meters of the strips in each frame (the vane of the VU (Volume Unit) and the bars have their own ballistics).
    this.meters.paint((channelKey) => (faders.online ? faders.ch(+channelKey).dbfs : null), (channelKey) => toneOf(faders.online ? faders.ch(+channelKey) : null));
    this.paintSources();
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
  }
  /** When each channel last carried sound, milliseconds (performance.now). */
  private sounded = new Map<number, number>();
  /**
   * Turns a channel's source screen green while its flow carries sound, red otherwise (user, 2026-12-25: "browser tab
   * here on channel 2 should be in green dot matrix as the signal is there": an ACTIVE flow that is non zero and non
   * null, and flowing bits). The Tap says -120 for digital silence (and for no frames at all); green is kept for two
   * seconds after the last sound, so that a pause does not flicker. The screen follows at its next sync (dot-select.ts).
   */
  private paintSources(): void {
    const now = performance.now();
    this.element.querySelectorAll<HTMLSelectElement>('select.mf-pick[data-mf-ch]').forEach((select) => {
      const channelNumber = +select.dataset.mfCh!, channel = faders.ch(channelNumber);
      const flowShown = shownFlow(channel);
      const connected = faders.online && !!flowShown;
      if (connected && channel.dbfs.some((level) => level > -119)) this.sounded.set(channelNumber, now);
      const ink = connected && now - (this.sounded.get(channelNumber) ?? -Infinity) < 2000 ? 'green' : 'red';
      if ((select.dataset.dmInk ?? 'red') !== ink) select.dataset.dmInk = ink;
      // the window's sign (XTM #428): a flow (of the input in use, XTM #429) that the Tap no longer has is offline (inverted); nothing picked and a
      // silent flow are plain, because silence is no fault
      setSign(select.nextElementSibling as HTMLElement | null, flowShown && sourceGone(flowShown) ? 'offline' : 'plain');
    });
  }
  /** The meter of each strip, by theme (strip-meter.ts). */
  private meters = new StripMeters();
}
