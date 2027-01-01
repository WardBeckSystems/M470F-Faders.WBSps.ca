/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests the auxiliary sends bucket in headless Chrome with a stand-in Audio Tap (XTM (Ward-Beck XTM console) #431): a moved cap
 * never changes a channel level and never moves the map; a send that does not feed its bus stands at the bottom; a cap
 * moved up from an off send switches it on in one POST; SEND, PRE, the auxiliary keys, 0 decibels on a double-click; another
 * auxiliary picked during a drag waits; the caps follow the Tap; the words `CH OFF` and `FADER OFF`; an older Tap with
 * four sends.
 *
 *     node --test "SUB MODULE - Faders.WBSps.ca/test/auxiliary-sends.test.mjs"      in a checkout of the XTM
 */
import { test, before, after, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { startStandIn, moduleSource, sleep } from './stand-in-tap.mjs';

const PAGE = `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/css/xtm.css">
  <style>body { overflow: hidden; } #auxiliarySendsStage { height: 900px; width: 30000px; overflow: hidden; }</style><div id="auxiliarySendsStage"></div>
  <script type="module">
    import { AuxiliarySendsView, pickAuxiliary, pickedAuxiliary } from ${JSON.stringify(moduleSource('auxiliary-sends.ts'))};
    import { faders } from ${JSON.stringify(moduleSource('faders.ts'))};
    window.asked = [];
    window.addEventListener('xtm-auxiliary-sends', (asked) => window.asked.push({ from: asked.detail.from, bank: asked.detail.bank }));
    new AuxiliarySendsView(document.getElementById('auxiliarySendsStage')).build();
    Object.assign(window, { faders, pickAuxiliary, pickedAuxiliary, built: true });
  </script>`;
const STRIP = (channelNumber) => `.sends-mod[data-mf-mod="${channelNumber}"]`;
const RANGE = (channelNumber) => `${STRIP(channelNumber)} input[data-mf-send]`;

let standIn, page;
before(async () => { standIn = await startStandIn({ '/sends-test': PAGE }); });
after(async () => { await standIn?.close(); });
/** Opens the page on a fresh Tap; `prepare` changes the Tap's state first. */
async function open(prepare = () => {}) {
  standIn.reset();
  prepare(standIn.state);
  page = await standIn.open('/sends-test', `window.built && window.faders.online && document.querySelector('${RANGE(1)}') !== null`);
  }
beforeEach(() => open());

const click = (selector) => page.read(`document.querySelector(${JSON.stringify(selector)}).click()`);
const capOf = (channelNumber) => page.read(`+document.querySelector('${STRIP(channelNumber)} .pgf').style.getPropertyValue('--pos')`);
const sendOf = (channelNumber, auxiliary) => standIn.state.channels[channelNumber - 1].aux[auxiliary - 1];
/** Sets a send at the Tap and waits for the page to have it. */
async function atTap(channelNumber, auxiliary, changes, channel = {}) {
  Object.assign(sendOf(channelNumber, auxiliary), changes);
  Object.assign(standIn.state.channels[channelNumber - 1], channel);
  await standIn.polled();
  await sleep(120);
}
/** Presses on the send fader of a channel and drags it up by `pixels` in four moves. */
async function dragUp(channelNumber, pixels, release = true) {
  const place = await page.middle(RANGE(channelNumber));
  await page.mouse('mouseMoved', place, { buttons: 0 });
  await page.mouse('mousePressed', place);
  let last = place;
  for (let step = 1; step <= 4; step++) { last = { x: place.x, y: place.y - (pixels * step) / 4 }; await page.mouse('mouseMoved', last); await sleep(90); }
  if (release) await page.mouse('mouseReleased', last);
  return last;
}

test('the face: M470S strips of AUX 1, the M470B with SENDS lit, the M479S, and no channel control', async () => {
  assert.equal(await page.read(`document.querySelectorAll('.sends-mod:not([data-mf-shell])').length >= 8`), true);
  assert.equal(await page.read(`document.querySelector('${STRIP(1)} .sends-screen b').textContent`), 'AUX 1');
  assert.equal(await page.read(`document.querySelector('${STRIP(1)} .sends-cap-mark').textContent`), 'A1');
  assert.equal(await page.read(`document.querySelectorAll('#auxiliarySendsStage input[data-mf="lvl"], #auxiliarySendsStage [data-mf-key="on"], #auxiliarySendsStage [data-mf-key="solo"], #auxiliarySendsStage select').length`), 0, 'no channel fader, ON, SOLO or source picker');
  assert.equal(await page.read(`document.querySelector('.mf-banks [data-auxiliary-sends]').getAttribute('aria-pressed')`), 'true', 'SENDS is lit');
  assert.equal(await page.read(`document.querySelectorAll('.sends-m479s:not([data-mf-shell]) [data-sends-pick]').length`), 8);
  assert.equal(await page.read(`[...document.querySelectorAll('${STRIP(1)} .send-scale:not(.send-scale-right) b')].map((mark) => mark.textContent).join(' ')`), '+10 5 0 5 10 20 30 40 50 ∞');
  assert.equal(await page.read(`getComputedStyle(document.querySelector('${STRIP(1)} .send-scale b')).display !== 'none'`), true);
});

test('a moved cap sends only the send: never a channel level', async () => {
  await atTap(3, 1, { level_db: -20, on: true });
  const channelLevel = standIn.state.channels[2].level_db, before = await capOf(3);
  await dragUp(3, 80);
  await sleep(200);
  const mine = standIn.posts.filter((body) => body.ch === 3);
  assert.ok(mine.length > 0, 'the send was sent');
  assert.ok(mine.every((body) => body.aux === 1 && body.level_db !== undefined), `every POST names the auxiliary: ${JSON.stringify(mine)}`);
  assert.equal(standIn.posts.filter((body) => body.aux === undefined && body.aux_master === undefined).length, 0, 'nothing without `aux`');
  assert.equal(standIn.state.channels[2].level_db, channelLevel, 'the channel level did not change');
  assert.ok(sendOf(3, 1).level_db > -20, 'the send rose');
  assert.notEqual(await capOf(3), before);
  assert.equal(standIn.otherPosts?.length ?? 0, 0, 'nothing went to another address (the map)');
});

test('a send that is off, or at off level, stands at the bottom; an off send shows its kept level', async () => {
  await atTap(2, 1, { level_db: -10, on: false });
  await atTap(4, 1, { level_db: -60, on: true });
  assert.equal(await capOf(2), 0);
  assert.equal(await capOf(4), 0);
  assert.equal(await page.read(`+document.querySelector('${STRIP(2)} .sends-kept').style.getPropertyValue('--kept')`), 0.54, 'the kept −10 is marked');
  assert.equal(await page.read(`document.querySelector('${STRIP(4)} .sends-kept')`), null);
});

test('a cap moved up from an off send switches it on in the same POST', async () => {
  await atTap(2, 1, { level_db: -10, on: false });
  await dragUp(2, 120);
  await sleep(200);
  const first = standIn.posts.find((body) => body.ch === 2);
  assert.equal(first.aux, 1);
  assert.equal(first.on, true, `level and on in one POST: ${JSON.stringify(first)}`);
  assert.ok(first.level_db > -60);
  assert.equal(sendOf(2, 1).on, true);
});

test('SEND switches the send and the cap goes back to the kept level; PRE turns the tap', async () => {
  await atTap(5, 1, { level_db: 0, on: true, pre: false });
  assert.equal(await capOf(5), 0.75);
  await click(`${STRIP(5)} [data-mf-key="send"]`);
  await sleep(150);
  assert.deepEqual(standIn.posts.at(-1), { ch: 5, aux: 1, on: false });
  assert.equal(await capOf(5), 0);
  await click(`${STRIP(5)} [data-mf-key="send"]`);
  await sleep(150);
  assert.deepEqual(standIn.posts.at(-1), { ch: 5, aux: 1, on: true });
  assert.equal(await capOf(5), 0.75, 'back at its kept level');
  await click(`${STRIP(5)} [data-mf-key="pre"]`);
  await sleep(150);
  assert.deepEqual(standIn.posts.at(-1), { ch: 5, aux: 1, pre: true });
});

test('a double-click sets 0 decibels', async () => {
  await atTap(6, 1, { level_db: -30, on: true });
  await page.read(`document.querySelector('${RANGE(6)}').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
  await sleep(150);
  assert.deepEqual(standIn.posts.at(-1), { ch: 6, aux: 1, level_db: 0 });
  assert.equal(await capOf(6), 0.75);
});

test('an AUX key picks the bus of every strip, kept for a reload; the master is that bus', async () => {
  await atTap(1, 3, { level_db: 5, on: true });
  await click(`.sends-m479s [data-sends-pick="3"]`);
  await sleep(200);
  assert.equal(await page.read(`document.querySelector('${STRIP(1)} .sends-screen b').textContent`), 'AUX 3');
  assert.equal(await page.read(`document.querySelector('${STRIP(1)} .sends-cap-mark').textContent`), 'A3');
  assert.equal(await capOf(1), 0.875);
  assert.equal(await page.read(`sessionStorage.getItem('xtm.window.auxiliarysends.v1')`), '{"auxiliary":3}');
  assert.equal(await page.read(`document.querySelector('.sends-m479s [data-mf-key="am3"]') !== null`), true);
  await click(`.sends-m479s [data-mf-key="am3"]`);
  await sleep(150);
  assert.deepEqual(standIn.posts.at(-1), { aux_master: 3, on: false });
  await dragUp(1, 40);
  await sleep(150);
  assert.ok(standIn.posts.filter((body) => body.ch === 1).every((body) => body.aux === 3));
});

test('another auxiliary picked while a cap is held waits for the release', async () => {
  await atTap(3, 1, { level_db: -20, on: true });
  const last = await dragUp(3, 40, false);
  await page.read(`window.pickAuxiliary(2)`);
  await sleep(200);
  assert.equal(await page.read(`document.querySelector('${STRIP(3)} .sends-screen b').textContent`), 'AUX 1', 'still the held bus');
  await page.mouse('mouseMoved', { x: last.x, y: last.y - 20 });
  await sleep(120);
  await page.mouse('mouseReleased', { x: last.x, y: last.y - 20 });
  await sleep(250);
  assert.ok(standIn.posts.filter((body) => body.ch === 3).every((body) => body.aux === 1), 'the held cap wrote its own bus to the end');
  assert.equal(await page.read(`document.querySelector('${STRIP(3)} .sends-screen b').textContent`), 'AUX 2');
});

test('the caps follow the Tap, except the held one', async () => {
  await atTap(3, 1, { level_db: -20, on: true });
  await dragUp(3, 40, false);
  const held = await capOf(3);
  Object.assign(sendOf(4, 1), { level_db: 0, on: true });
  Object.assign(sendOf(3, 1), { level_db: -50 });
  await standIn.polled();
  await sleep(200);
  assert.equal(await capOf(4), 0.75, 'another strip moved');
  assert.equal(await capOf(3), held, 'the held cap stayed');
  await page.mouse('mouseReleased', await page.middle(RANGE(3)));
});

test('the strip says why a send that is on is silent', async () => {
  await atTap(7, 1, { level_db: 0, on: true, pre: false }, { on: false });
  assert.equal(await page.read(`document.querySelector('${STRIP(7)} .sends-why').textContent`), 'CH OFF');
  assert.equal(await capOf(7), 0.75, 'the cap stays');
  await atTap(7, 1, {}, { on: true, level_db: -80 });
  assert.equal(await page.read(`document.querySelector('${STRIP(7)} .sends-why').textContent`), 'FADER OFF');
  await atTap(7, 1, { pre: true });
  assert.equal(await page.read(`document.querySelector('${STRIP(7)} .sends-why').textContent`), '', 'a PRE send does not need the fader');
});

test('the SENDS key asks the switcher, with the view and the bank', async () => {
  await click(`.mf-banks [data-auxiliary-sends]`);
  assert.deepEqual(await page.read(`window.asked`), [{ from: 'auxiliarysends', bank: 0 }]);
});

test('an older Tap with four sends: keys 5-8 are disabled, and a kept AUX 6 falls back to AUX 1', async () => {
  await open((state) => { for (const channel of state.channels) channel.aux.length = 4; });
  await page.read(`window.pickAuxiliary(6)`);
  await sleep(200);
  assert.equal(await page.read(`document.querySelector('${STRIP(1)} .sends-screen b').textContent`), 'AUX 1');
  assert.deepEqual(await page.read(`[...document.querySelectorAll('.sends-m479s:not([data-mf-shell]) [data-sends-pick]')].filter((key) => key.disabled).map((key) => key.dataset.sendsPick)`), ['5', '6', '7', '8']);
});
