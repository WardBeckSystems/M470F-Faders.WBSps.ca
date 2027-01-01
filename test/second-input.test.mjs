/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests what a reader takes of the two inputs of a strip (web/input-in-use.ts, XTM (Ward-Beck XTM console) #429): the
 * input in use, its source and its microphone, and the linked trims.
 *
 *     node test/second-input.test.mjs
 *
 * It needs Node 24 (it loads the TypeScript file as it is) and nothing else: no browser and no Audio Tap.
 */
import test from 'node:test';
import assert from 'node:assert/strict';
import { flowInUse, hearsMicrophone, inputInUse, labelInUse, linkedTrims, microphoneStrips } from '../web/input-in-use.ts';

const LIMITS = { minimum: -20, maximum: 20 };

test('the input in use: input 2 only when the Tap says so', () => {
  const strip = { ch: 4, flow: 'a', label: 'HOST', input_in_use: 2, second: { flow: 'b', label: 'SPARE' } };
  assert.deepEqual([inputInUse(strip), flowInUse(strip), labelInUse(strip)], [2, 'b', 'SPARE']);
  strip.input_in_use = 1;
  assert.deepEqual([inputInUse(strip), flowInUse(strip), labelInUse(strip)], [1, 'a', 'HOST']);
});

test('a reply of a Tap from before the second input is input 1', () => {
  assert.deepEqual([inputInUse({ flow: 'a' }), flowInUse({ flow: 'a' }), labelInUse({ flow: 'a' })], [1, 'a', '']);
  assert.equal(flowInUse({}), '');
});

test('the microphone is that of the input in use', () => {
  const microphones = microphoneStrips('{"4":{"maker":"A","model":"B"}}', '{"5":{"maker":"C","model":"D"}}');
  assert.deepEqual(microphones, { first: [4], second: [5] });
  assert.equal(hearsMicrophone({ ch: 4, flow: 'a' }, microphones), true);
  assert.equal(hearsMicrophone({ ch: 4, flow: 'a', input_in_use: 2, second: { flow: 'b' } }, microphones), false);
  assert.equal(hearsMicrophone({ ch: 5, flow: 'a', input_in_use: 2, second: { flow: 'b' } }, microphones), true);
  assert.deepEqual(microphoneStrips(null, 'not JSON'), { first: [], second: [] });
});

test('a strip on playback hears the playback flow and no microphone (XTM #430)', () => {
  const microphones = microphoneStrips('{"4":{"maker":"A","model":"B"}}', null);
  const strip = { ch: 4, flow: 'a', label: 'HOST', replay: true, replay_flow: 'wbs-sprockets-strip-4' };
  assert.deepEqual([flowInUse(strip), labelInUse(strip), hearsMicrophone(strip, microphones)], ['wbs-sprockets-strip-4', 'PLAYBACK', false]);
  strip.replay = false;
  assert.deepEqual([flowInUse(strip), labelInUse(strip), hearsMicrophone(strip, microphones)], ['a', 'HOST', true]);
});

test('trims that are not linked move alone', () => {
  assert.deepEqual(linkedTrims([0, -4], 1, 6, false, LIMITS), [6, -4]);
  assert.deepEqual(linkedTrims([0, -4], 2, 6, false, LIMITS), [0, 6]);
});

test('linked trims move by the same step', () => {
  assert.deepEqual(linkedTrims([0, -4], 1, 6, true, LIMITS), [6, 2]);
  assert.deepEqual(linkedTrims([0, -4], 2, -10, true, LIMITS), [-6, -10]);
});

test('linked trims stop when either reaches an end, and the offset stays', () => {
  // Input 2 is 4 decibels under input 1: going down, input 2 reaches -20 first.
  assert.deepEqual(linkedTrims([0, -4], 1, -20, true, LIMITS), [-16, -20]);
  // Going up, input 1 reaches +20 first.
  assert.deepEqual(linkedTrims([0, -4], 2, 20, true, LIMITS), [20, 16]);
  // At the end already: nothing moves.
  assert.deepEqual(linkedTrims([20, 16], 2, 18, true, LIMITS), [20, 16]);
  assert.deepEqual(linkedTrims([-16, -20], 1, -18, true, LIMITS), [-16, -20]);
});
