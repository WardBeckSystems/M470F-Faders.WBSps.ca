/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests the automation keys of the strips (web/automation-keys.ts) in headless Chrome: OFF, READ, TOUCH, LATCH, WRITE,
 * SAFE, TRIM and the kind key, and the WRITING mark, with an automation editor in a second page.
 *
 *     node Faders.WBSps.ca/test/automation-keys.test.mjs      in a checkout of the XTM (Ward-Beck XTM console)
 *
 * The FADERS and SUMMING views are on one page: Vite, the build tool of the XTM, serves their source on a free port of
 * this computer. The second page is the stand-in editor: the real link of AudioAutomation.WBSps.ca/web/strips.ts, with
 * tracks and a player made here. That server also stands in for the Audio Tap: it answers each call of /api with 404. The
 * port of a real Tap (8467) is blocked under every host name before the first page loads, because a page of the XTM
 * calls it by itself; the first test proves the block.
 */
import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { hostname, tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const module = resolve(dirname(fileURLToPath(import.meta.url)), '..'), shell = resolve(module, '..');
const editorModule = readdirSync(shell).find((name) => name.endsWith('AudioAutomation.WBSps.ca'));
const { startChrome } = await import(pathToFileURL(join(shell, 'tools', 'check-looks.mjs')).href);
const { createServer: createVite } = await import(pathToFileURL(join(shell, 'node_modules', 'vite', 'dist', 'node', 'index.js')).href);
const sleep = (milliseconds) => new Promise((wake) => setTimeout(wake, milliseconds));

/** The port of an Audio Tap: one can run on this computer with live sound. */
const TAP_PORT = 8467;
const HEADERS = { 'content-type': 'text/html', 'content-security-policy': "default-src 'self' data: blob: 'unsafe-inline' 'unsafe-eval'" };
const STRIPS = `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/css/xtm.css">
  <style>body { overflow: hidden; } #fadersStage, #summingStage { height: 900px; overflow: hidden; } /* all the banks in one row */ #fadersStage { width: 27000px; }</style><div id="fadersStage"></div><div id="summingStage"></div>
  <script type="module">
    import { FadersView } from ${JSON.stringify(`/${basename(module)}/web/index.ts`)};
    import { SummingView } from ${JSON.stringify(`/${basename(module)}/web/summing.ts`)};
    window.view = new FadersView(document.getElementById('fadersStage')).build();
    new SummingView(document.getElementById('summingStage')).build();
    window.built = true;
  </script>`;
/** The stand-in editor: one fader, one cut and one send of channel 1, the fader of channel 2 and of sub group 1. */
const EDITOR = `<!doctype html><meta charset="utf-8"><script type="module">
    import { linkStrips } from ${JSON.stringify(`/${editorModule}/web/strips.ts`)};
    const track = (id, control, kind) => ({ key: id + '/' + control, kind, address: { device: 'console', id, control } });
    const tracks = [track('CH001', 'fader', 'level'), track('CH001', 'cut', 'switch'), track('CH001', 'aux1.level', 'level'), track('CH002', 'fader', 'level'), track('GRP1', 'fader', 'level')];
    const modes = new Map(), writing = new Set();
    const player = { safes: new Set(), mode: (key) => modes.get(key) ?? 'touch', setMode: (keys, group, mode) => keys.forEach((key) => modes.set(key, mode)), writing: (key) => writing.has(key) };
    const look = linkStrips({ tracks: () => tracks }, player, localStorage);
    let timer = setInterval(look, 250);
    window.editor = { modes, writing, player, every(milliseconds) { clearInterval(timer); timer = setInterval(look, milliseconds); } };
  </script>`;

/**
 * The same two pages with the storage guard of the XTM (html/boot/storage-guard.js) and no ALLOW MEMORY: each window then
 * keeps everything in a session of its own. The editor has its storage across the windows, as its main.ts does.
 */
const GUARD = `<script>${readFileSync(join(shell, 'html', 'boot', 'storage-guard.js'), 'utf8')}</script>`;
const STRIPS_APART = STRIPS.replace('<meta charset="utf-8">', `<meta charset="utf-8">${GUARD}`);
const EDITOR_APART = EDITOR.replace('<meta charset="utf-8">', `<meta charset="utf-8">${GUARD}`)
  .replace('const look = linkStrips({ tracks: () => tracks }, player, localStorage);',
    `const { acrossWindows, windowChannel, windowsApart } = await import(${JSON.stringify(`/${editorModule}/web/across-windows.ts`)});
    const { STRIP_ENTRIES } = await import(${JSON.stringify(`/${editorModule}/web/strips.ts`)});
    const look = linkStrips({ tracks: () => tracks }, player, acrossWindows(localStorage, STRIP_ENTRIES, windowChannel(), windowsApart));`);

let vite, server, chrome, cache, browserContextId, strips, editor;
const errors = [];

/** Opens a page of the test in the browser context of the test, with the Tap blocked before it loads. */
async function openPage(path, ready) {
  const { targetId } = await chrome.send('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await chrome.send('Target.attachToTarget', { targetId, flatten: true });
  const send = (method, parameters) => chrome.send(method, parameters, sessionId);
  /** Gives the value of an expression in the page. */
  const read = async (expression) => {
    const { result, exceptionDetails } = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  /** Waits until the expression is true, and says what did not come. */
  const until = async (expression, what, milliseconds = 10000) => {
    for (const end = Date.now() + milliseconds; Date.now() < end; await sleep(30)) if (await read(expression)) return;
    assert.fail(`did not come: ${what}`);
  };
  await send('Page.enable');
  await send('Runtime.enable');
  await send('Network.enable');
  await send('Network.setBlockedURLs', { urls: [`*:${TAP_PORT}/*`] });
  await send('Emulation.setDeviceMetricsOverride', { width: 1900, height: 1850, deviceScaleFactor: 1, mobile: false });
  await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('xtm.tap', location.origin); } catch { /* the blank page has no storage */ }` });
  await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${path}` });
  await until(ready, path, 60000);
  return { send, read, until, close: () => chrome.send('Target.closeTarget', { targetId }) };
}
const keySelector = (identifier, value) => `.mf-automation[data-automation="${identifier}"] [data-mf-automation="${value}"]`;
/** Pushes a key of a strip with the mouse of the browser. */
async function push(identifier, value) {
  const place = await strips.read(`(() => { const box = document.querySelector('${keySelector(identifier, value)}').getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; })()`);
  await strips.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...place });
  await strips.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...place, button: 'left', buttons: 1, clickCount: 1 });
  await strips.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...place, button: 'left', clickCount: 1 });
}
/** The lit keys of a strip, without the kind key. */
const lit = (identifier) => strips.read(`[...document.querySelectorAll('.mf-automation[data-automation="${identifier}"] [aria-pressed="true"]')].map((key) => key.dataset.mfAutomation).filter((value) => value !== 'kind')`);
const isLit = (identifier, value) => `document.querySelector('${keySelector(identifier, value)}').getAttribute('aria-pressed') === 'true'`;
const stored = () => strips.read(`JSON.parse(localStorage.getItem('xtm.automation.channels.v1') ?? '{}')`);
/** The strips that show WRITING on their face. */
const MARKED = `[...document.querySelectorAll('.mf-automation')].filter((group) => getComputedStyle(group, '::after').content === '"WRITING"').map((group) => group.dataset.automation).join()`;
const mode = (key) => editor.read(`window.editor.modes.get('${key}') ?? null`);

before(async () => {
  assert.ok(editorModule, 'the shell has the automation editor');
  cache = mkdtempSync(join(tmpdir(), 'automation-keys-'));
  vite = await createVite({ root: shell, configFile: false, logLevel: 'error', cacheDir: cache, appType: 'custom', server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true, include: [] } });
  server = createServer((request, answer) => {
    if (request.url === '/strips-test') answer.writeHead(200, HEADERS).end(STRIPS);
    else if (request.url === '/editor-test') answer.writeHead(200, HEADERS).end(EDITOR);
    else if (request.url === '/strips-apart') answer.writeHead(200, HEADERS).end(STRIPS_APART);
    else if (request.url === '/editor-apart') answer.writeHead(200, HEADERS).end(EDITOR_APART);
    else if (request.url.startsWith('/api/')) answer.writeHead(404).end();
    else vite.middlewares(request, answer, () => answer.writeHead(404).end());
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  chrome = await startChrome();
  chrome.on((message) => { if (message.method === 'Runtime.exceptionThrown') errors.push(message.params.exceptionDetails.exception?.description ?? message.params.exceptionDetails.text); });
});
after(async () => {
  await chrome?.close();
  server?.close();
  await vite?.close();
  if (cache) rmSync(cache, { recursive: true, force: true });
});
beforeEach(async () => {
  ({ browserContextId } = await chrome.send('Target.createBrowserContext'));
  strips = await openPage('/strips-test', `window.built && document.querySelector('${keySelector('CH001', 'safe')}') && document.querySelector('${keySelector('GRP1', 'safe')}') !== null`);
  editor = await openPage('/editor-test', 'window.editor !== undefined');
  await strips.send('Page.bringToFront');
});
afterEach(() => chrome.send('Target.disposeBrowserContext', { browserContextId }));

test('the pages cannot call a Tap of this computer', async () => {
  for (const page of [strips, editor]) for (const host of ['localhost', '127.0.0.1', '[::1]', hostname()]) {
    const reached = await page.read(`fetch('http://${host}:${TAP_PORT}/api/version', { mode: 'no-cors' }).then(() => true, () => false)`);
    assert.equal(reached, false, `${host} is blocked`);
  }
});

test('each of the six keys lights alone on its strip, and sets the editor', async () => {
  assert.deepEqual(await lit('CH001'), ['touch'], 'TOUCH at the start');
  for (const value of ['off', 'read', 'latch', 'write', 'touch']) {
    await push('CH001', value);
    assert.deepEqual(await lit('CH001'), [value]);
    await editor.until(`window.editor.modes.get('CH001/fader') === '${value}'`, `${value} in the editor`);
  }
  await push('CH001', 'safe');
  assert.deepEqual(await lit('CH001'), ['safe']);
  await editor.until(`window.editor.player.safes.has('CH001/fader')`, 'SAFE in the editor');
  assert.deepEqual(await lit('CH002'), ['touch'], 'the other strip stays');
  await push('GRP1', 'read');
  assert.deepEqual([await lit('GRP1'), await lit('CH001')], [['read'], ['safe']]);
  await editor.until(`window.editor.modes.get('GRP1/fader') === 'read'`, 'READ of the sub group in the editor');
});

test('the kind key sets one kind alone, and TRIM its trim mode; ALL ends the choices by kind', async () => {
  for (const [wanted, lettering] of [['fader', 'FADER'], ['cut', 'CUT'], ['small-fader', 'SEND']]) {
    await push('CH001', 'kind');
    assert.equal(await strips.read(`document.querySelector('${keySelector('CH001', 'kind')}').textContent`), lettering, wanted);
  }
  assert.equal(await strips.read(`document.querySelector('${keySelector('CH001', 'touch')}').disabled`), true, 'a send has no TOUCH');
  await push('CH001', 'read');
  await push('CH001', 'trim');
  assert.deepEqual(await stored(), { 'CH001:small-fader': 'trim-read' });
  await editor.until(`window.editor.modes.get('CH001/aux1.level') === 'trim-read'`, 'the trim of the send in the editor');
  assert.equal(await mode('CH001/fader'), null, 'the fader has no new mode');
  for (let step = 0; step < 3; step++) await push('CH001', 'kind');
  await push('CH001', 'latch');
  assert.deepEqual(await stored(), { CH001: 'latch' });
});

test('a mode chosen in the editor lights the strip', async () => {
  await sleep(400); // the editor looked one time, so a change after it is its own
  await editor.read(`window.editor.modes.set('CH002/fader', 'latch')`);
  await strips.until(isLit('CH002', 'latch'), 'LATCH on the strip');
  assert.deepEqual([await lit('CH002'), await lit('CH001')], [['latch'], ['touch']]);
});

test('WRITING shows on the strips that the editor writes, also when they are drawn again, and goes with the end', async () => {
  assert.equal(await strips.read(MARKED), '');
  await editor.read(`window.editor.writing.add('CH001/cut'); window.editor.writing.add('GRP1/fader')`);
  await strips.until(`${MARKED} === 'CH001,GRP1'`, 'the marks');
  await strips.read(`window.view.render()`);
  assert.equal(await strips.read(MARKED), 'CH001,GRP1', 'a strip that is drawn again has its mark at once');
  await editor.read(`window.editor.writing.clear()`);
  await strips.until(`${MARKED} === ''`, 'no mark', 1500);
});

test('WRITING goes away with an editor that closed while it wrote', async () => {
  await editor.read(`window.editor.writing.add('CH001/fader')`);
  await strips.until(`${MARKED} === 'CH001'`, 'the mark');
  await editor.close();
  await strips.until(`${MARKED} === ''`, 'no mark', 4000);
});

test('WRITING stays while the editor is a hidden window, whose timers Chrome runs one time each second', async () => {
  await editor.read(`window.editor.writing.add('CH001/fader'); window.editor.every(1000)`);
  await strips.until(`${MARKED} === 'CH001'`, 'the mark');
  for (const end = Date.now() + 5000; Date.now() < end; await sleep(50)) assert.equal(await strips.read(MARKED), 'CH001');
});

test('without ALLOW MEMORY, the strips and an editor in a window of its own still follow each other', async () => {
  const stripsApart = await openPage('/strips-apart', `window.built && document.querySelector('${keySelector('CH001', 'safe')}') !== null`);
  const editorApart = await openPage('/editor-apart', 'window.editor !== undefined');
  for (const page of [stripsApart, editorApart]) assert.equal(await page.read(`typeof window.wbsSessionOnly === 'function' && localStorage.getItem('wbs_storage_consent') !== 'allowed'`), true, 'the guard runs and memory is not allowed');
  await stripsApart.read(`localStorage.setItem('xtm.test.apart', 'strips')`);
  assert.equal(await editorApart.read(`localStorage.getItem('xtm.test.apart')`), null, 'each window has a storage of its own');
  await sleep(400); // the editor looked one time
  await stripsApart.read(`document.querySelector('${keySelector('CH001', 'read')}').click()`);
  await editorApart.until(`window.editor.modes.get('CH001/fader') === 'read'`, 'READ of the strip in the editor');
  await editorApart.read(`window.editor.modes.set('CH002/fader', 'latch')`);
  await stripsApart.until(isLit('CH002', 'latch'), 'LATCH of the editor on the strip');
  assert.equal(await stripsApart.read(isLit('CH001', 'read')), true, 'the press stays');
  await editorApart.read(`window.editor.writing.add('CH001/fader')`);
  await stripsApart.until(`${MARKED} === 'CH001'`, 'the WRITING mark');
  // The pages with one storage heard the channel too, and took nothing from it.
  assert.deepEqual(await stored(), {}, 'the windows that share a storage are left alone');
});

test('no script of the pages failed', () => assert.deepEqual(errors, []));
