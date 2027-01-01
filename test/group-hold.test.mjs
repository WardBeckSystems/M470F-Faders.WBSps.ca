/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests the hold of a strip on a shut GCA (Group Control Amplifier), and the signs, in headless Chrome with a stand-in
 * Audio Tap (XTM (Ward-Beck XTM console) #440): a held fader sends nothing and goes back to the Tap's level; one foot
 * line for each touch; a group that opens during a refused drag stays refused until the hand lets go; channel ON still
 * works; an older Tap without `gcas` never holds; a master moved at the Tap moves the cap of its M470G.
 *
 *     node --test "SUB MODULE - Faders.WBSps.ca/test/group-hold.test.mjs"      in a checkout of the XTM
 */
import { test, before, after, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { startStandIn, moduleSource, sleep } from './stand-in-tap.mjs';

const PAGE = `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/css/xtm.css">
  <style>body { overflow: hidden; } #fadersStage, #gcaStage { height: 900px; overflow: hidden; } #fadersStage { width: 27000px; } #gcaStage { width: 1800px; }</style><div id="fadersStage"></div><div id="gcaStage"></div>
  <script type="module">
    import { FadersView } from ${JSON.stringify(moduleSource('index.ts'))};
    import { GcaView } from ${JSON.stringify(moduleSource('gca.ts'))};
    import { faders } from ${JSON.stringify(moduleSource('faders.ts'))};
    new FadersView(document.getElementById('fadersStage')).build();
    new GcaView(document.getElementById('gcaStage')).build();
    window.faders = faders;
    window.built = true;
  </script>`;
const RANGE = (channelNumber) => `[data-mf-mod="${channelNumber}"] input[data-mf="lvl"]`;
const LINE = `(document.querySelector('.rewindle-line:not([hidden])')?.textContent ?? '')`;

let standIn, page;
before(async () => { standIn = await startStandIn({ '/hold-test': PAGE }); });
after(async () => { await standIn?.close(); });
beforeEach(async () => {
  standIn.reset();
  page = await standIn.open('/hold-test', `window.built && window.faders.online && document.querySelector('${RANGE(1)}') !== null && document.querySelector('[data-gca-mod="1"]') !== null`);
});

/** The level POSTs of a channel's own fader (not a send, not a master). */
const levelPosts = (channelNumber) => standIn.posts.filter((body) => body.ch === channelNumber && body.aux === undefined && body.level_db !== undefined);
/** Where the cap of a channel stands, 0 … 1. */
const capOf = (channelNumber) => page.read(`+document.querySelector('[data-mf-mod="${channelNumber}"] .pgf').style.getPropertyValue('--pos')`);
/** Puts channel 3 on GCA 1 and sets the master, at the Tap, and waits for the page to have it. */
async function onGroup(master, channel = {}) {
  Object.assign(standIn.state.channels[2], { gca: 1, ...channel });
  Object.assign(standIn.state.gcas[0], { strips: [3], ...master });
  await standIn.polled();
}
/** Presses on the fader of a channel and drags it up by `pixels` in four moves; gives the place where it ended. */
async function dragUp(channelNumber, pixels, release = true) {
  const place = await page.middle(RANGE(channelNumber));
  await page.mouse('mouseMoved', place, { buttons: 0 });
  await page.mouse('mousePressed', place);
  let last = place;
  for (let step = 1; step <= 4; step++) { last = { x: place.x, y: place.y - (pixels * step) / 4 }; await page.mouse('mouseMoved', last); await sleep(90); }
  if (release) await page.mouse('mouseReleased', last);
  return last;
}

test('a free fader moves and is sent (the test can drag)', async () => {
  const before = await capOf(3);
  await dragUp(3, 60);
  assert.ok(levelPosts(3).length > 0, 'the level was sent');
  assert.notEqual(await capOf(3), before, 'the cap moved');
});

test('a strip on a group whose ON is off is held: nothing is sent, the cap stays, one foot line for each touch', async () => {
  await onGroup({ on: false }, { level_db: -10 });
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] .pgf').hasAttribute('data-group-held')`), true, 'the cap is marked held');
  assert.equal(await page.read(`document.querySelector('${RANGE(3)}').getAttribute('aria-readonly')`), 'true');
  assert.equal(await page.read(`document.querySelector('${RANGE(3)}').disabled`), false, 'the keyboard still reaches it');
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').dataset.groupMark`), 'held');
  assert.equal(await page.read(`document.querySelector('[data-gca-mod="1"] [data-gca-off="3"]').dataset.groupMark`), 'held', 'the M470G marks the strip too');
  const before = await capOf(3);
  const place = await page.middle(RANGE(3));
  await page.mouse('mouseMoved', place, { buttons: 0 });
  await page.mouse('mousePressed', place);
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 20 });
  await sleep(100);
  assert.match(await page.read(LINE), /^CH 3: GCA 1 is off\. Its fader is held/, 'the first try says why');
  // the line taken away: a second line in the same touch would bring it back
  await page.read(`document.querySelector('.rewindle-line').remove()`);
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 50 });
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 80 });
  await sleep(100);
  assert.equal(await page.read(LINE), '', 'one foot line for each touch');
  await page.mouse('mouseReleased', { x: place.x, y: place.y - 80 });
  await sleep(150);
  assert.equal(levelPosts(3).length, 0, 'no level was sent');
  assert.equal(await capOf(3), before, 'the cap is at the level of the Tap');
  assert.equal(standIn.state.channels[2].level_db, -10);
  // a new touch says why again
  await dragUp(3, 30);
  assert.match(await page.read(LINE), /^CH 3: GCA 1 is off/, 'the next touch says why again');
  assert.equal(levelPosts(3).length, 0);
});

test('a master at or below −55 dB holds; at −54.5 dB it does not', async () => {
  await onGroup({ level_db: -55 });
  await dragUp(3, 60);
  assert.equal(levelPosts(3).length, 0, 'held at −55');
  await onGroup({ level_db: -54.5 });
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] .pgf').hasAttribute('data-group-held')`), false);
  await dragUp(3, 60);
  assert.ok(levelPosts(3).length > 0, 'free at −54.5');
});

test('a group that opens during a refused drag stays refused until the hand lets go', async () => {
  await onGroup({ on: false });
  const before = await capOf(3);
  const place = await page.middle(RANGE(3));
  await page.mouse('mouseMoved', place, { buttons: 0 });
  await page.mouse('mousePressed', place);
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 30 });
  standIn.state.gcas[0].on = true;
  await standIn.polled();
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 60 });
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 90 });
  await sleep(100);
  await page.mouse('mouseReleased', { x: place.x, y: place.y - 90 });
  await sleep(200);
  assert.equal(levelPosts(3).length, 0, 'no jump to the finger');
  assert.equal(await capOf(3), before);
  await dragUp(3, 60);
  assert.ok(levelPosts(3).length > 0, 'the next touch moves it');
});

test('a group shut while a fader is in the hand stops the fader', async () => {
  await onGroup({ on: true });
  const place = await page.middle(RANGE(3));
  await page.mouse('mouseMoved', place, { buttons: 0 });
  await page.mouse('mousePressed', place);
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 20 });
  await sleep(120);
  assert.ok(levelPosts(3).length > 0, 'it moved while the group was open');
  standIn.state.gcas[0].on = false;
  await standIn.polled();
  const sent = levelPosts(3).length, level = standIn.state.channels[2].level_db;
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 70 });
  await page.mouse('mouseMoved', { x: place.x, y: place.y - 110 });
  await sleep(120);
  await page.mouse('mouseReleased', { x: place.x, y: place.y - 110 });
  await sleep(200);
  assert.equal(levelPosts(3).length, sent, 'nothing more was sent');
  assert.equal(standIn.state.channels[2].level_db, level);
});

test('the keyboard and a double-click are refused too, and CH ON still works', async () => {
  await onGroup({ on: false });
  await page.read(`document.querySelector('${RANGE(3)}').focus()`);
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'ArrowUp', code: 'ArrowUp', windowsVirtualKeyCode: 38 });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'ArrowUp', code: 'ArrowUp', windowsVirtualKeyCode: 38 });
  await sleep(100);
  assert.match(await page.read(LINE), /^CH 3: GCA 1 is off/);
  await page.read(`document.querySelector('${RANGE(3)}').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
  await sleep(100);
  assert.equal(levelPosts(3).length, 0, 'no level from the keyboard or the double-click');
  await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="on"]').click()`);
  await sleep(150);
  assert.deepEqual(standIn.posts.filter((body) => body.ch === 3), [{ ch: 3, on: false }], 'CH ON was sent');
});

test('moved to an open group the strip is free; put on a shut one it is held', async () => {
  await onGroup({ on: false });
  // the GCA key steps 1 … 8, then none: seven presses more than GCA 1 reach none; GCA 2 … 8 are open
  await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').click()`);
  await standIn.polled();
  await dragUp(3, 60);
  assert.ok(levelPosts(3).length > 0, 'on the open GCA 2 it moves');
  standIn.posts.length = 0;
  Object.assign(standIn.state.gcas[2], { on: false });
  await standIn.polled();
  await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').click()`);
  // (a poll that was on its way when the key was pressed may still answer with the old group: the next one has the new)
  await standIn.polled();
  await dragUp(3, 60);
  assert.equal(levelPosts(3).length, 0, 'on the shut GCA 3 it is held');
});

test('the signs: above the top and at the bottom, with the numbers in the title', async () => {
  await onGroup({ level_db: 12 }, { level_db: 15 });
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').dataset.groupMark`), 'above');
  assert.match(await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').title`), /On GCA 1: \+27 dB, 12 dB above the top/);
  assert.equal(await page.read(`getComputedStyle(document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]'), '::after').content`), '"▲"');
  await onGroup({ level_db: -50 }, { level_db: -40 });
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').dataset.groupMark`), 'below');
  assert.equal(await page.read(`getComputedStyle(document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]'), '::after').content`), '"▼"');
  await onGroup({ level_db: 0 }, { level_db: 0 });
  assert.equal(await page.read(`document.querySelector('[data-mf-mod="3"] [data-mf-key="gca"]').dataset.groupMark ?? ''`), '');
});

test('a master moved at the Tap moves the cap of its M470G, and its ON key', async () => {
  const before = await page.read(`+document.querySelector('[data-gca-mod="2"] .pgf').style.getPropertyValue('--pos')`);
  Object.assign(standIn.state.gcas[1], { level_db: -30, on: false });
  await standIn.polled();
  const now = await page.read(`+document.querySelector('[data-gca-mod="2"] .pgf').style.getPropertyValue('--pos')`);
  assert.ok(now < before - 0.1, `the cap went down (${before} to ${now})`);
  assert.equal(await page.read(`document.querySelector('[data-gca-mod="2"] [data-gca-key="on"]').getAttribute('aria-pressed')`), 'false');
});

test('an older Tap without the masters never holds', async () => {
  delete standIn.state.gcas;
  standIn.state.channels[2].gca = 1;
  await standIn.polled();
  await dragUp(3, 60);
  assert.ok(levelPosts(3).length > 0, 'the fader moves');
  assert.equal(standIn.errors.length, 0, standIn.errors.join('\n'));
});
