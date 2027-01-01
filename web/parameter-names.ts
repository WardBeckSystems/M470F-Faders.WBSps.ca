/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Writes on each control of a strip the parameter it is in the Audio Tap's registry: `data-parameter="faders/3/pan"`.
 * A key that only turns a page gets `data-view-key`.
 *
 * Why: a face did not say which parameter a control is, and the words of a send knob fit the wrong parameter, so
 * nothing could copy a control of the faders safely (XTM (Ward-Beck XTM console) #442; the attribute is shared with XTM
 * #406). The names are added to the finished markup of a module from the attributes it has already (`data-mf`,
 * `data-mf-key`), so the strips keep their own code. Only parameters that the registry has are named: a send of a
 * sub-group and a GCA (Group Control Amplifier) level are not in it. This file is pure: test/parameter-names.test.mjs
 * runs it without a browser.
 *
 * Used by: M470F.ts (a channel strip), summing.ts (a sub-group, an auxiliary master), auxiliary-sends.ts (a send strip).
 */

/** The parameter of a slider, by its `data-mf` name: the end of its path, or null when the registry has none. */
type SliderNames = (sliderName: string) => string | null;
/** The parameter of a key, by its `data-mf-key` name. */
type KeyNames = (keyName: string) => string | null;

/** The keys of a strip that only turn a page or open a bucket: they are passed on while a control is picked. */
const VIEW_KEYS = new Set(['page', 'eq', 'gcas', 'home', 'unpin']);

/** Adds the names to a module's markup: each slider and key whose name gives a path under `base`. */
function nameControls(html: string, base: string, sliders: SliderNames, keys: KeyNames): string {
  return html
    .replace(/ data-mf="([\w]+)"/g, (attribute, sliderName: string) => { const end = sliders(sliderName); return end ? `${attribute} data-parameter="${base}/${end}"` : attribute; })
    .replace(/ data-mf-key="([\w]+)"/g, (attribute, keyName: string) => {
      if (VIEW_KEYS.has(keyName)) return `${attribute} data-view-key`;
      const end = keys(keyName);
      return end ? `${attribute} data-parameter="${base}/${end}"` : attribute;
    });
}

/** The sliders of a channel strip: its level, its three position knobs, its sensitivity, and the level of each send. */
const channelSlider: SliderNames = (sliderName) => {
  const send = /^aux(\d)$/.exec(sliderName);
  if (send) return `aux/${send[1]}/level`;
  return ({ lvl: 'level', pan: 'pan', push: 'push', pull: 'pick', sens: 'sens' } as Record<string, string>)[sliderName] ?? null;
};
/** The keys of a channel strip: ON, SOLO, the masters, the sub-groups, INSERT, and ON of each send. */
const channelKey: KeyNames = (keyName) => {
  const sub = /^sub(\d)$/.exec(keyName), sendOn = /^aon(\d)$/.exec(keyName);
  if (sub) return `sub/${sub[1]}`;
  if (sendOn) return `aux/${sendOn[1]}/on`;
  return ['on', 'solo', 'm1', 'm2', 'ins'].includes(keyName) ? keyName : null;
};

/** Names the controls of the M470F, M470R or M460 strip of a channel. */
export const nameChannelControls = (html: string, channelNumber: number): string => nameControls(html, `faders/${channelNumber}`, channelSlider, channelKey);

/** Names the controls of the M473 of a sub-group: its level, ON, the masters and INSERT. Its sends are not in the registry. */
export const nameGroupControls = (html: string, groupNumber: number): string =>
  nameControls(html, `faders/group/${groupNumber}`, (sliderName) => (sliderName === 'lvl' ? 'level' : null), (keyName) => (['on', 'm1', 'm2', 'ins'].includes(keyName) ? keyName : null));

/** Names the level knob and ON of the auxiliary masters in a markup (`am3`: master 3). */
export const nameMasterControls = (html: string): string =>
  html.replace(/ data-mf="am(\d)"/g, (attribute, master: string) => `${attribute} data-parameter="faders/aux/${master}/level"`)
    .replace(/ data-mf-key="am(\d)"/g, (attribute, master: string) => `${attribute} data-parameter="faders/aux/${master}/on"`);

/** Names the controls of the M470S of a channel: the send fader, SEND and PRE of one auxiliary bus. */
export const nameSendControls = (html: string, channelNumber: number, auxiliary: number): string =>
  html.replace(/ data-mf-send="\d"/, (attribute) => `${attribute} data-parameter="faders/${channelNumber}/aux/${auxiliary}/level"`)
    .replace(' data-mf-key="send"', ` data-mf-key="send" data-parameter="faders/${channelNumber}/aux/${auxiliary}/on"`)
    .replace(' data-mf-key="pre"', ` data-mf-key="pre" data-parameter="faders/${channelNumber}/aux/${auxiliary}/pre"`);
