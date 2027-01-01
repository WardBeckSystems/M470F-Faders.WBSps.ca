/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests web/send-taper.ts without a browser: the taper of a send fader there and back, what a move of its cap writes,
 * and that the channel faders stand where they stood before they shared the arithmetic (XTM (Ward-Beck XTM console) #431).
 *
 *     node --test test/send-taper.test.mjs      (Node 24: it reads the TypeScript file itself)
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SEND_MARKS, SEND_MAXIMUM, SEND_OFF, SEND_TAPER, sendCapPosition, sendFaderDecibels, sendFaderPosition, sendFeeds, sendMark, sendOfCap, taperDecibels, taperPosition } from '../web/send-taper.ts';

/** The taper of the channel faders (faders.ts FADER_TAPER), and the positions its own loop gave before the arithmetic moved. */
const FADER_TAPER = [[15, 1], [10, 0.8784], [5, 0.7621], [0, 0.6315], [-5, 0.517], [-15, 0.3918], [-25, 0.2683], [-35, 0.1556], [-45, 0.1002], [-55, 0.0465], [-80, 0]];
function positionBefore(decibels) {
  const clamped = Math.max(-80, Math.min(15, decibels));
  for (let taperIndex = 1; taperIndex < FADER_TAPER.length; taperIndex++) {
    const [decibelsBelow, positionBelow] = FADER_TAPER[taperIndex - 1], [decibelsAbove, positionAbove] = FADER_TAPER[taperIndex];
    if (clamped >= decibelsAbove) return positionAbove + ((clamped - decibelsAbove) / (decibelsBelow - decibelsAbove)) * (positionBelow - positionAbove);
  }
  return 0;
}
function decibelsBefore(position) {
  const clamped = Math.max(0, Math.min(1, position));
  for (let taperIndex = 1; taperIndex < FADER_TAPER.length; taperIndex++) {
    const [decibelsBelow, positionBelow] = FADER_TAPER[taperIndex - 1], [decibelsAbove, positionAbove] = FADER_TAPER[taperIndex];
    if (clamped >= positionAbove) return Math.round((decibelsAbove + ((clamped - positionAbove) / (positionBelow - positionAbove)) * (decibelsBelow - decibelsAbove)) * 2) / 2;
  }
  return -80;
}

test('the channel faders stand where they stood', () => {
  for (let decibels = -90; decibels <= 20; decibels += 0.5) assert.equal(taperPosition(FADER_TAPER, decibels), positionBefore(decibels), `${decibels} dB`);
  for (let step = -5; step <= 1005; step++) assert.equal(taperDecibels(FADER_TAPER, step / 1000), decibelsBefore(step / 1000), `place ${step / 1000}`);
});

test('the send taper: +10 at the top, 0 three quarters up, off at the bottom', () => {
  assert.equal(sendFaderPosition(SEND_MAXIMUM), 1);
  assert.equal(sendFaderPosition(0), 0.75);
  assert.equal(sendFaderPosition(SEND_OFF), 0);
  assert.equal(sendFaderPosition(40), 1, 'past the top stands at the top');
  assert.equal(sendFaderPosition(-99), 0, 'past the bottom stands at the bottom');
  assert.equal(sendFaderDecibels(1), 10);
  assert.equal(sendFaderDecibels(0.75), 0);
  assert.equal(sendFaderDecibels(0), SEND_OFF);
  assert.ok(sendFaderPosition(0) > 0.6315, 'the 0 of a send is higher than unity on a channel fader');
});

test('each mark there and back, and the taper only goes down', () => {
  for (const [decibels] of SEND_MARKS) assert.equal(sendFaderDecibels(sendFaderPosition(decibels)), decibels, `${decibels} dB`);
  for (let index = 1; index < SEND_TAPER.length; index++) assert.ok(SEND_TAPER[index][0] < SEND_TAPER[index - 1][0] && SEND_TAPER[index][1] < SEND_TAPER[index - 1][1]);
  for (let decibels = SEND_OFF; decibels <= SEND_MAXIMUM; decibels += 0.5) assert.equal(sendFaderDecibels(sendFaderPosition(decibels)), decibels, `${decibels} dB to half a decibel`);
});

test('a send that does not feed its bus stands at the bottom, and keeps its level', () => {
  assert.equal(sendFeeds({ level_db: -10, on: true }), true);
  assert.equal(sendFeeds({ level_db: -10 }), true, 'an older Tap without ON');
  assert.equal(sendFeeds({ level_db: -10, on: false }), false);
  assert.equal(sendFeeds({ level_db: SEND_OFF, on: true }), false);
  assert.equal(sendCapPosition({ level_db: -10, on: false }), 0);
  assert.equal(sendCapPosition({ level_db: 0, on: true }), 0.75);
});

test('a cap moved up from an off send switches it on in the same change', () => {
  assert.deepEqual(sendOfCap(0.75, { level_db: -20, on: false }), { level_db: 0, on: true });
  assert.deepEqual(sendOfCap(0.75, { level_db: -20, on: true }), { level_db: 0 });
  assert.deepEqual(sendOfCap(0, { level_db: -20, on: false }), { level_db: SEND_OFF }, 'the bottom leaves ON as it is');
  assert.deepEqual(sendOfCap(0, { level_db: -20, on: true }), { level_db: SEND_OFF });
});

test('the words of a level', () => {
  assert.equal(sendMark(4.5), '+4.5 dB');
  assert.equal(sendMark(0), '0 dB');
  assert.equal(sendMark(-12), '−12 dB');
  assert.equal(sendMark(SEND_OFF), 'OFF');
});
