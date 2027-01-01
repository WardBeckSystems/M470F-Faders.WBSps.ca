/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests web/group-state.ts without a browser: when a GCA (Group Control Amplifier) master is shut, and the sign of a
 * strip whose sum is past an end of the range (XTM (Ward-Beck XTM console) #440).
 *
 *     node --test test/group-state.test.mjs      (Node 24: it reads the TypeScript file itself)
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GROUP_SHUT_DECIBELS, groupIsShut, groupSum, groupMark, groupMarkWords } from '../web/group-state.ts';

const master = (level, on = true) => ({ on, level_db: level });
const strip = (level) => ({ level_db: level });

test('a group is shut when its ON is off, or at or below the last printed mark', () => {
  assert.equal(GROUP_SHUT_DECIBELS, -55);
  assert.equal(groupIsShut(master(0, false)), true, 'ON off');
  assert.equal(groupIsShut(master(-54.5)), false, '−54.5 is open');
  assert.equal(groupIsShut(master(-55)), true, '−55 is shut');
  assert.equal(groupIsShut(master(-80)), true, 'off is shut');
  assert.equal(groupIsShut(master(15)), false);
});

test('held comes first, and a strip on no GCA has no sign', () => {
  assert.equal(groupMark(strip(15), master(15, false)), 'held');
  assert.equal(groupMark(strip(0), master(-80)), 'held');
  assert.equal(groupMark(strip(15), null), 'none');
});

test('above: only when the sum is over the top', () => {
  assert.equal(groupSum(strip(10), master(5)), 15);
  assert.equal(groupMark(strip(10), master(5)), 'none', '+15 is the top itself');
  assert.equal(groupMark(strip(10), master(5.5)), 'above', '+15.5');
  assert.equal(groupMark(strip(15), master(15)), 'above', '+30');
});

test('below: the sum at the bottom or under it, while the fader itself is not off', () => {
  assert.equal(groupMark(strip(-25), master(-54.5)), 'none', '−79.5');
  assert.equal(groupMark(strip(-25.5), master(-54.5)), 'below', '−80');
  assert.equal(groupMark(strip(-40), master(-50)), 'below', '−90');
  assert.equal(groupMark(strip(-80), master(-10)), 'none', 'the fader itself is off');
});

test('the words give the numbers', () => {
  assert.equal(groupMarkWords(strip(15), master(12), 'GCA 1'), 'On GCA 1: +27 dB, 12 dB above the top');
  assert.match(groupMarkWords(strip(-40), master(-50), 'GCA 2 GUESTS'), /^On GCA 2 GUESTS: −90 dB, at or below the bottom/);
  assert.match(groupMarkWords(strip(0), master(0, false), 'GCA 3'), /^GCA 3 is off\. This fader is held/);
  assert.equal(groupMarkWords(strip(0), master(0), 'GCA 3'), '');
  assert.equal(groupMarkWords(strip(0), null, ''), '');
});
