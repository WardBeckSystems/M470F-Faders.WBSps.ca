/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests SOLO CLEAR of the client (web/listen-clear.ts, XTM (Ward-Beck XTM console) issue 404): many lit keys give one
 * POST; a Tap that refuses the clear gets one POST for each lit key; no answer gives false. No page and no Tap: the
 * calls go to a stand-in that notes them.
 *
 *     node "SUB MODULE - Faders.WBSps.ca/test/listen-clear.test.mjs"      in a checkout of the XTM, or of this module
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { clearListenKeys, listenKeysLit, listenWords } from '../web/listen-clear.ts';

const ADDRESS = 'http://tap.test/api/faders';
/** Eight channels with every listen key lit: 24 keys. */
const MANY = { channels: Array.from({ length: 8 }, (_, index) => ({ ch: index + 1, solo: true, pfl: true, afl: true })) };

/** Makes a stand-in for `fetch` that notes each body and answers with `answer(body)`. */
function standIn(answer) {
  const sent = [];
  return { sent, send: async (_address, request) => { const body = JSON.parse(request.body); sent.push(body); return answer(body); } };
}

test('many keys give one POST', async () => {
  const tap = standIn(() => ({ ok: true }));
  assert.equal(await clearListenKeys(ADDRESS, listenKeysLit(MANY), tap.send), true);
  assert.deepEqual(tap.sent, [{ listen_clear: true }]);
});

test('a refusal gives one POST for each key', async () => {
  const tap = standIn((body) => ({ ok: !('listen_clear' in body) }));
  assert.equal(await clearListenKeys(ADDRESS, listenKeysLit(MANY), tap.send), true);
  assert.equal(tap.sent.length, 1 + 24);
  assert.ok(tap.sent.slice(1).every((body) => Object.keys(body).length === 2 && Object.values(body).includes(false)));
  assert.deepEqual(tap.sent.slice(1).map((body) => body.ch).sort((first, second) => first - second), MANY.channels.flatMap((channel) => [channel.ch, channel.ch, channel.ch]));
});

test('no answer gives false', async () => {
  assert.equal(await clearListenKeys(ADDRESS, listenKeysLit(MANY), async () => { throw new Error('no Tap'); }), false);
});

test('the words name what is lit, in the order PFL, AFL, SOLO', () => {
  assert.equal(listenWords(listenKeysLit({ channels: [{ ch: 12, solo: true }, { ch: 3, pfl: true }, { ch: 7, pfl: true }] }), false), 'PFL 3, 7; SOLO 12');
});
