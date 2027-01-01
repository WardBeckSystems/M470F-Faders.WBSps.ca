/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Tests web/parameter-names.ts without a browser: each control of a strip names a path, and every named path is a
 * parameter that the Audio Tap's registry has (the facts of the XTM (Ward-Beck XTM console), tools/module-readme/facts.json),
 * for channels 1, 57 and 128 (XTM #442).
 *
 *     node --test "SUB MODULE - Faders.WBSps.ca/test/parameter-names.test.mjs"      in a checkout of the XTM
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { nameChannelControls, nameGroupControls, nameMasterControls, nameSendControls } from '../web/parameter-names.ts';

/** The path forms of the registry, a number of any kind as `#`: from the facts of the console when this folder is in it. */
const factsFile = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'tools', 'module-readme', 'facts.json');
const known = new Set();
if (existsSync(factsFile)) {
  const collect = (value) => {
    if (Array.isArray(value)) value.forEach(collect);
    else if (value && typeof value === 'object') { if (typeof value.path === 'string' && value.kind) known.add(value.path.replace(/<\w+>|\d+/g, '#')); Object.values(value).forEach(collect); }
  };
  collect(JSON.parse(readFileSync(factsFile, 'utf8')));
}
const named = (html) => [...html.matchAll(/data-parameter="([^"]+)"/g)].map((match) => match[1]);
const STRIP = '<section><input data-mf="lvl"><input data-mf="pan"><input data-mf="push"><input data-mf="pull"><input data-mf="sens"><input data-mf="aux3"><button data-mf-key="on"><button data-mf-key="solo"><button data-mf-key="m1"><button data-mf-key="m2"><button data-mf-key="sub4"><button data-mf-key="aon3"><button data-mf-key="ins"><button data-mf-key="solo_safe"><button data-mf-key="gca"><button data-mf-key="page"><button data-mf-key="eq"><button data-mf-key="gcas"></section>';

test('a channel strip names its level, knobs, sends and keys; a page key is a view key', () => {
  for (const channelNumber of [1, 57, 128]) {
    const html = nameChannelControls(STRIP, channelNumber), base = `faders/${channelNumber}`;
    assert.deepEqual(named(html), ['level', 'pan', 'push', 'pick', 'sens', 'aux/3/level', 'on', 'solo', 'm1', 'm2', 'sub/4', 'aux/3/on', 'ins'].map((end) => `${base}/${end}`));
    assert.equal((html.match(/ data-view-key/g) ?? []).length, 3, 'ROUTE, EQ and GCAS only turn a page');
    assert.ok(html.includes('<button data-mf-key="gca">') && html.includes('<button data-mf-key="solo_safe">'), 'a key the registry does not have stays without a name');
  }
});

test('a sub-group, an auxiliary master and a send strip', () => {
  assert.deepEqual(named(nameGroupControls('<input data-mf="lvl"><input data-mf="aux1"><button data-mf-key="on"><button data-mf-key="m2"><button data-mf-key="aon1">', 5)), ['faders/group/5/level', 'faders/group/5/on', 'faders/group/5/m2'], 'the sends of a sub-group are not in the registry');
  assert.deepEqual(named(nameMasterControls('<input data-mf="am7"><button data-mf-key="am7">')), ['faders/aux/7/level', 'faders/aux/7/on']);
  assert.deepEqual(named(nameSendControls('<input data-mf-send="6"><button data-mf-key="send"><button data-mf-key="pre">', 128, 6)), ['faders/128/aux/6/level', 'faders/128/aux/6/on', 'faders/128/aux/6/pre']);
});

test('every named path is a parameter of the registry', { skip: known.size ? false : 'not in a checkout of the XTM' }, () => {
  const all = [...named(nameChannelControls(STRIP, 1)), ...named(nameChannelControls(STRIP, 57)), ...named(nameChannelControls(STRIP, 128)),
    ...named(nameGroupControls('<input data-mf="lvl"><button data-mf-key="on"><button data-mf-key="m1"><button data-mf-key="m2"><button data-mf-key="ins">', 8)),
    ...named(nameMasterControls('<button data-mf-key="am8"><input data-mf="am8">')), ...named(nameSendControls('<button data-mf-key="send"><button data-mf-key="pre"><input data-mf-send="8">', 57, 8))];
  for (const path of all) assert.ok(known.has(path.replace(/\d+/g, '#')), `${path} is not in tools/module-readme/facts.json`);
});
