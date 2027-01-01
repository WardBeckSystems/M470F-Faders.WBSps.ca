# Test: FADERS

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a
submodule):

```sh
node tools/module-test.mjs Faders.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML files of this repo goes to a file that git tracks, and each `#anchor` goes to a heading |
| `cargo test -p wbs-faders` | The devices list. The pan law, the fader limits, the SUB pairs, the AUX sends before and after the fader, SOLO in place. The fold to stereo and the sub-groups. The insert modules and the send names of each strip and group, and the INSERT points. The loads of older `faders.json` files. The last known name of a source, saved with its flow. The summing outputs. Each parameter reads a value and its write body is valid. |
| Golden files (part of `cargo test -p wbs-faders`) | The mix (SENSITIVITY, the coefficients, the fold, the sum onto the buses) of six fixed settings: a strip panned left, centre and right; a strip on SUB 1-2; AUX PRE and POST; a sub-group fed 5.1. An impulse and a 1 kHz staircase (−60 … 0 dBFS) go in; the first samples, the third-octave bands, the energy, the tail and the level of each step are compared with `rust/tests/golden/` (samples ±1e-4, levels ±0.1 dB). After a meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test golden`, then commit the files. |
| Worker blocks (part of `cargo test -p wbs-faders`) | The running worker, in its own rings in the temporary folder: constant levels go into the inputs, the insert returns and the talk, over four steps (set up, rewired, a flow made again wider, all unassigned). The master, SUB, AUXILIARY and summing outputs, the insert sends of CH 1, 2 and 49 and of the sub-groups, the meters, the saved names and the error line are compared with `rust/tests/golden/worker-blocks.json`. It runs in real time (about 40 s). The gain ramps have their own unit tests. After a meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test worker_blocks`, then commit the file. |
| The XTM, headless, on CONSOLE → FADERS | Min. 9 modules (a bank: 8 channels + M470B) with the models M470F and M470B. No part goes out of its module. No script error. |
| The XTM, headless, on CONSOLE → FADER ROUTE | Min. 9 modules with the models M470R and M470B |
| The XTM, headless, on CONSOLE → SUMMING | Min. 9 modules with the models M473 and M479 |
| The XTM, headless, with a simulated Tap | A source that is gone shows its last known name and GONE on the M470F, the M470R and the M473, and GONE alone without a name. Before the list of flows comes, no source shows GONE. No module shows a hexadecimal flow id. |
| The XTM, headless, with `--golden` | Each view above, with the Tap blocked in the page: the model, the number of keys, the lit keys and the dot-matrix text of each module, compared with `test/golden/<view>.json`. After a meant change of the face: `node tools/module-test.mjs Faders.WBSps.ca --no-rust --no-api --bless`, then commit the files. |
| `test/automation-keys.test.mjs` | In headless Chrome, with an editor in a second page (the real strip link of AudioAutomation, tracks and player made in the test) and port 8467 blocked: OFF, READ, TOUCH, LATCH, WRITE, SAFE, TRIM and the kind key set the editor; a mode chosen in the editor lights the strip; WRITING comes, stays when a strip is drawn again and while the editor is a hidden window, and goes when the editor stops or closes. With the storage guard of the XTM and no ALLOW MEMORY, the strips and an editor in a window of its own (each with a storage of its own) still follow each other |
| `GET /api/faders` (only when the Tap answers on :8467) | A 200 JSON reply with the keys `channels`, `groups`, `aux_masters`, `buses` |

Exit 0: each check passed or was skipped. A failure shows the reason below the summary table. The screenshot is in
the scratch folder.

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open CONSOLE → FADERS. Select a source on the red selector of a fader. Make sure that its meter moves.
2. Move the fader, turn PAN and push CH ON. Make sure that the masters follow.
3. Open CONSOLE → FADER ROUTE. Make sure that each module shows MASTER 1 · 2, SUB 1 … 8 and four AUX knobs. Turn a
   knob left of 6 o'clock (PRE), then right of it (PST). Push its middle: the send goes off and on.
4. Hold the model number of an M470R. Make sure that the MIC panel opens (MAKER, MODEL, TYPE, PATTERN). Hold it
   again: the bucket comes back.
5. Open CONSOLE → SUMMING. Select a bus on an M473. Make sure that M1 / M2, the AUX sends and its fader route it to the
   masters and the auxes.
6. On air with no page (XTM #401). Close every XTM window. Give channel 1 a source:
   `curl -s localhost:8467/api/faders -d '{"ch":1,"flow":"wbs-flow-ref-tone"}'`. Read
   `curl -s localhost:8467/api/faders | jq '.channels[0].on_air, .on_air'`: both are `true`. Send `{"ch":1,"on":false}`:
   both are `false`. Send `{"ch":1,"on":true,"m1":false,"m2":false}`: `false`. Send `{"ch":1,"subs":{"1":true}}`:
   `true`, and `.groups[0].on_air` is `true`.
7. Subscribe an NMOS IS-07 receiver to `faders/1/on_air`. Switch CH ON of channel 1 off and on fast. Make sure that the
   receiver gets each change, in order, and nothing more in the next 3 seconds. Restart the Tap: the receiver has the
   right value again within some seconds.
8. Rest the fader of a channel at its bottom and move it a little. Make sure that the tally does not flicker.
9. Two presses (XTM #400). Set a show ON AIR. On the circuit board of the M475A, push SOLO IN PLACE one time: the key
   says PRESS AGAIN and nothing changes. Push it again within 3 seconds: solo in place is on. Hold Control and click a
   fader that is under its −15 mark: PRESS AGAIN is at the top of the fader; a second Control + click moves it. Set the
   show to REHEARSE: each takes one press.
10. TONE OFF (XTM #403). Pick a POD-33 tone as the source of channel 3, and a microphone as the source of channel 4.
    Make sure that TONE is above the meter of channel 3 within 2 seconds, and that the TONE OFF key in the footer is
    lit. Push TONE OFF: the foot line says "TONE OFF: CH 3", CH ON of channel 3 is off, TONE is an outline, and
    channel 4 plays on. Push TONE OFF again: "NO TONE".
11. Do step 10 for each generator (M446, Bit Spitter, batch, arpeggio, Shepard, 8-channel ID), with the tone through
    an outboard insert, and with the tone on the flow of a sub-group. Send time code to a recorder during a press:
    the time code must not stop. Send `faders/tone_off` from a control protocol with every page closed.
12. Set a show ON AIR. Push CH ON of channel 3 (it carries tone): the key says PRESS AGAIN. Push it again within 3
    seconds: the channel is on.

Last test by hand: not recorded.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, each pull request
and each week (two at a time; a 429 counts as a pass). To check the links to other sites, add `--external` to the
command above.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
