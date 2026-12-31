/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * A stand-in Audio Tap and a page of this module's source, for the tests of the faces in headless Chrome.
 *
 * Why: the tests of the hold (group-hold.test.mjs), the pinned strips and the auxiliary sends need a Tap that answers
 * GET /api/faders with a state the test sets, and that keeps each POST so the test can say what was sent. Vite, the
 * build tool of the XTM (Ward-Beck XTM console), serves the source of the shell on a free port of this computer; the
 * same server is the stand-in Tap (the page's `xtm.tap` names it). The port of a real Tap (8467) is blocked in each page.
 *
 * Used by: the *.test.mjs files of this folder. Needs a checkout of the XTM around this module, Node 24 and Chrome.
 */
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

/** The folder of this module, and of the shell (the XTM) around it. */
export const moduleFolder = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const shellFolder = resolve(moduleFolder, '..');
/** The path of a source file of this module as the page imports it. */
export const moduleSource = (file) => `/${basename(moduleFolder)}/web/${file}`;
export const sleep = (milliseconds) => new Promise((wake) => setTimeout(wake, milliseconds));

const TAP_PORT = 8467;
const HEADERS = { 'content-type': 'text/html', 'content-security-policy': "default-src 'self' data: blob: 'unsafe-inline' 'unsafe-eval'" };

/** Gives one auxiliary send at its start: off level, POST fader, ON. */
const freshSend = () => ({ level_db: -60, pre: false, on: true, pan: null, rear: 0 });
/** Gives channel `channelNumber` as a Tap answers it at its start, with `changes` over it. */
export const standInChannel = (channelNumber, changes = {}) => ({
  ch: channelNumber, stereo: false, flow: `flow-${channelNumber}`, label: `SOURCE ${channelNumber}`, sens_db: 0, filt: true, comp: false, filt_module: '', comp_module: '', ins: false, ins_send: '', ins_ret: '', ins_label: '',
  level_db: 0, pan: 0, push: 0, pull: 0, on: true, solo: false, m1: true, m2: true, subs: Array(8).fill(false), gca: 0, aux: Array.from({ length: 8 }, freshSend), dbfs: [-120], ...changes,
});
/** Gives the state of a Tap with `channelCount` channels, eight GCA (Group Control Amplifier) masters and eight auxiliary masters. */
export function standInState(channelCount = 16) {
  return {
    channels: Array.from({ length: channelCount }, (_, channelIndex) => standInChannel(channelIndex + 1)),
    groups: [], aux_masters: Array.from({ length: 8 }, () => ({ level_db: 0, on: true, dbfs: [-120] })),
    gcas: Array.from({ length: 8 }, (_, amplifierIndex) => ({ gca: amplifierIndex + 1, level_db: 0, on: true, strips: [] })),
    buses: { master: { flow: 'wbs-faders-master', dbfs: [-120, -120] }, sub: { flow: 'wbs-faders-sub', dbfs: [] }, aux: { flow: 'wbs-faders-aux', dbfs: [] } }, outs: [], error: '',
  };
}

/** Writes a POST body into the state, as the Tap does for the fields the faces send: a channel, one of its sends, a GCA master, an auxiliary master. */
function apply(state, body) {
  const { ch: channelNumber, aux: sendNumber, gca: amplifierNumber, aux_master: masterNumber, ...rest } = body;
  if (channelNumber === undefined && amplifierNumber !== undefined) { const amplifier = state.gcas?.find((entry) => entry.gca === amplifierNumber); if (amplifier) Object.assign(amplifier, rest); return; }
  if (masterNumber !== undefined) { if (state.aux_masters[masterNumber - 1]) Object.assign(state.aux_masters[masterNumber - 1], rest); return; }
  const channel = state.channels.find((entry) => entry.ch === channelNumber);
  if (!channel) return;
  if (sendNumber !== undefined) Object.assign(channel.aux[sendNumber - 1], rest);
  else Object.assign(channel, amplifierNumber === undefined ? rest : { ...rest, gca: amplifierNumber });
  // the masters list their strips, as the Tap's answer does
  for (const amplifier of state.gcas ?? []) amplifier.strips = state.channels.filter((entry) => entry.gca === amplifier.gca).map((entry) => entry.ch);
}

/**
 * Starts the server and Chrome. `pages` maps a path to its HTML (HyperText Markup Language). Gives { state, posts, open(path, ready), close() }:
 * `state` is what GET /api/faders answers (the test changes it), `posts` every body POSTed to /api/faders, in order.
 */
export async function startStandIn(pages) {
  const { startChrome } = await import(pathToFileURL(join(shellFolder, 'tools', 'check-looks.mjs')).href);
  const { createServer: createVite } = await import(pathToFileURL(join(shellFolder, 'node_modules', 'vite', 'dist', 'node', 'index.js')).href);
  const cache = mkdtempSync(join(tmpdir(), 'faders-stand-in-'));
  const vite = await createVite({ root: shellFolder, configFile: false, logLevel: 'error', cacheDir: cache, appType: 'custom', server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true, include: [] } });
  const standIn = { state: standInState(), posts: [], otherPosts: [], errors: [] };
  const server = createServer((request, answer) => {
    const path = request.url.split('?')[0];
    if (pages[path]) return void answer.writeHead(200, HEADERS).end(pages[path]);
    if (path === '/api/faders' && request.method === 'GET') return void answer.writeHead(200, { 'content-type': 'application/json', 'cache-control': 'no-store' }).end(JSON.stringify(standIn.state));
    if (path === '/api/faders' && request.method === 'POST') {
      let text = '';
      request.on('data', (chunk) => { text += chunk; });
      request.on('end', () => { try { const body = JSON.parse(text); standIn.posts.push(body); apply(standIn.state, body); } catch { /* not JSON (JavaScript Object Notation): ignored, as a Tap answers 400 */ } answer.writeHead(200, { 'content-type': 'application/json' }).end('{}'); });
      return;
    }
    // a write to any other address of the Tap is kept: a test proves that nothing but the faders was written
    if (path.startsWith('/api/')) { if (request.method !== 'GET') standIn.otherPosts.push(path); return void answer.writeHead(404).end(); }
    vite.middlewares(request, answer, () => answer.writeHead(404).end());
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  const chrome = await startChrome();
  chrome.on((message) => { if (message.method === 'Runtime.exceptionThrown') standIn.errors.push(message.params.exceptionDetails.exception?.description ?? message.params.exceptionDetails.text); });
  let browserContextId = null;

  /** Opens a page in a fresh browser context, with `stored` in its sessionStorage and localStorage before it loads, and waits until `ready` is true. */
  async function open(path, ready, { width = 1900, height = 1200, local = {}, session = {}, keepContext = false } = {}) {
    if (!keepContext || !browserContextId) {
      if (browserContextId) await chrome.send('Target.disposeBrowserContext', { browserContextId });
      ({ browserContextId } = await chrome.send('Target.createBrowserContext'));
    }
    const { targetId } = await chrome.send('Target.createTarget', { url: 'about:blank', browserContextId });
    const { sessionId } = await chrome.send('Target.attachToTarget', { targetId, flatten: true });
    const send = (method, parameters) => chrome.send(method, parameters, sessionId);
    const read = async (expression) => {
      const { result, exceptionDetails } = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
      return result.value;
    };
    const until = async (expression, what, milliseconds = 10000) => {
      for (const end = Date.now() + milliseconds; Date.now() < end; await sleep(30)) if (await read(expression)) return;
      assert.fail(`did not come: ${what}`);
    };
    /** The middle of the element that `selector` finds, in the window. */
    const middle = (selector) => read(`(() => { const box = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2, height: box.height, width: box.width }; })()`);
    const mouse = (type, place, more = {}) => send('Input.dispatchMouseEvent', { type, x: place.x, y: place.y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1, ...more });
    await send('Page.enable');
    await send('Runtime.enable');
    await send('Network.enable');
    await send('Network.setBlockedURLs', { urls: [`*:${TAP_PORT}/*`] });
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    const store = `try { localStorage.setItem('xtm.tap', location.origin); for (const [key, value] of Object.entries(${JSON.stringify(local)})) if (localStorage.getItem(key) === null) localStorage.setItem(key, value); for (const [key, value] of Object.entries(${JSON.stringify(session)})) if (sessionStorage.getItem(key) === null) sessionStorage.setItem(key, value); } catch { /* the blank page has no storage */ }`;
    await send('Page.addScriptToEvaluateOnNewDocument', { source: store });
    await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${path}` });
    await until(ready, path, 90000);
    await send('Page.bringToFront');
    return { send, read, until, middle, mouse, close: () => chrome.send('Target.closeTarget', { targetId }) };
  }

  /** Waits for the next two polls of the page (250 milliseconds each), so that a change of `state` has arrived and is drawn. */
  const polled = () => sleep(700);
  const close = async () => { await chrome.close(); server.close(); await vite.close(); rmSync(cache, { recursive: true, force: true }); };
  return Object.assign(standIn, { open, polled, close, reset() { standIn.state = standInState(); standIn.posts.length = 0; standIn.otherPosts.length = 0; } });
}
