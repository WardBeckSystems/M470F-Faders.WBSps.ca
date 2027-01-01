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
| `cargo test -p wbs-faders` | The devices list. The pan law, the fader limits, the SUB pairs, the AUX sends before and after the fader, SOLO in place. The fold to stereo and the sub-groups. The insert modules and the send names of each strip and group, and the INSERT points. The loads of older `faders.json` files. The last known name of a source, saved with its flow. The summing outputs. Each parameter reads a value and its write body is valid. The PRE rule of the M479 (XTM #433): the rule table for a strip and for a sub-group, the GCA as a part of the fader, a move between the two levels, SOLO and POST sends that change nothing, an unknown word, an older `faders.json`, and the signal path without a send that its rule cuts. |
| Golden files (part of `cargo test -p wbs-faders`) | The mix (SENSITIVITY, the coefficients, the fold, the sum onto the buses) of six fixed settings: a strip panned left, centre and right; a strip on SUB 1-2; AUX PRE and POST; a sub-group fed 5.1. An impulse and a 1 kHz staircase (−60 … 0 dBFS) go in; the first samples, the third-octave bands, the energy, the tail and the level of each step are compared with `rust/tests/golden/` (samples ±1e-4, levels ±0.1 dB). After a meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test golden`, then commit the files. |
| Worker blocks (part of `cargo test -p wbs-faders`) | The running worker, in its own rings in the temporary folder: constant levels go into the inputs, the insert returns and the talk, over four steps (set up, rewired, a flow made again wider, all unassigned). The master, SUB, AUXILIARY and summing outputs, the insert sends of CH 1, 2 and 49 and of the sub-groups, the meters, the saved names and the error line are compared with `rust/tests/golden/worker-blocks.json`. It runs in real time (about 40 s). The gain ramps have their own unit tests. After a meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test worker_blocks`, then commit the file. |
| The XTM, headless, on CONSOLE → FADERS | Min. 9 modules (a bank: 8 channels + M470B) with the models M470F and M470B. No part goes out of its module. No script error. |
| The XTM, headless, on CONSOLE → FADER ROUTE | Min. 9 modules with the models M470R and M470B |
| The XTM, headless, on CONSOLE → SUMMING | Min. 9 modules with the models M473 and M479 |
| The XTM, headless, on CONSOLE → AUX SENDS | Min. 9 modules with the models M470S, M470B and M479S |
| The XTM, headless, with a simulated Tap | A source that is gone shows its last known name and GONE on the M470F, the M470R and the M473, and GONE alone without a name. Before the list of flows comes, no source shows GONE. No module shows a hexadecimal flow id. With a Tap that gives PRE rules: the printed name of each AUX master on the M479 is the key of its rule and carries the rule, and a PRE send that its rule cuts has `data-cut` on the M470R and the M473. |
| The XTM, headless, with `--golden` | Each view above, with the Tap blocked in the page: the model, the number of keys, the lit keys and the dot-matrix text of each module, compared with `test/golden/<view>.json`. After a meant change of the face: `node tools/module-test.mjs Faders.WBSps.ca --no-rust --no-api --bless`, then commit the files. |
| `test/automation-keys.test.mjs` | In headless Chrome, with an editor in a second page (the real strip link of AudioAutomation, tracks and player made in the test) and port 8467 blocked: OFF, READ, TOUCH, LATCH, WRITE, SAFE, TRIM and the kind key set the editor; a mode chosen in the editor lights the strip; WRITING comes, stays when a strip is drawn again and while the editor is a hidden window, and goes when the editor stops or closes. With the storage guard of the XTM and no ALLOW MEMORY, the strips and an editor in a window of its own (each with a storage of its own) still follow each other |
| `test/second-input.test.mjs` | The input in use of a strip, its source and its microphone, also with a reply of an older Tap. The linked SENS: the same step for both, and both stop when one reaches −20 or +20 dB |
| The XTM, headless, with a simulated Tap that has second inputs | The IN 1 / IN 2 key on the M470F and the M470R: dim with no second source, IN 2 when picked, the warning sign when fallen back. The source screen shows the source of the input in use |
| The XTM, headless, with a simulated Tap that has strips on playback | A channel on playback shows PLAYBACK on its source screen (M470F and M470R), and GONE when the recorder does not play (PLAYBACK GONE, or PBCK GONE on four letters). A channel that is only in the set shows its source |
| The XTM, headless, with a simulated Tap | A source that is gone shows its last known name and GONE on the M470F, the M470R and the M473, and GONE alone without a name. Before the list of flows comes, no source shows GONE. No module shows a hexadecimal flow id. |
| `test/group-state.test.mjs` | Without a browser: a GCA master is shut when its ON is off or at −55 dB or below; the sign of a strip is held, above (sum over +15 dB), below (sum at −80 dB or less while the fader is not off) or none; the words give the numbers |
| `test/group-hold.test.mjs` | In headless Chrome with a stand-in Tap (`test/stand-in-tap.mjs`): a fader on a shut GCA sends nothing and stays at the Tap's level, by drag, keyboard and double-click; one foot line for each touch; a group that opens during a refused drag stays refused until release; a group shut during a drag stops it; CH ON still works; the signs and their titles; a master moved at the Tap moves the cap of its M470G; a Tap without `gcas` never holds |
| `test/send-taper.test.mjs` | Without a browser: the taper of a send fader (+10 dB at the top, 0 dB three quarters up, off at the bottom), each mark there and back; a send that does not feed its bus stands at the bottom; a cap moved up from an off send carries `on`; the channel faders stand where they stood before they shared the arithmetic |
| `test/auxiliary-sends.test.mjs` | In headless Chrome with a stand-in Tap: the AUX SENDS bucket has no channel control; a dragged cap writes only `{ch, aux, level_db}` and nothing to another address; an off send at the bottom with its kept mark; level and `on` in one POST; SEND, PRE, the AUX keys and the master; a double-click sets 0 dB; another bus picked during a drag waits; the caps follow the Tap except the held one; `CH OFF` and `FADER OFF`; an older Tap with four sends |
| `test/parameter-names.test.mjs` | Without a browser: each fader, knob and key of a channel strip, a group strip, an auxiliary master and a send strip names its parameter of the registry (`data-parameter`, such as `faders/3/pan`), and each name is a path that the Audio Tap has; a key that only turns a page says so (`data-view-key`) and names no parameter. Why: TOUCH THE CONTROL of the OWN CONTROLS bucket copies a control only when it is sure (XTM #442). |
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
6. The PRE rule (XTM #433). Listen to AUX 3 on headphones. On a channel with sound, turn the AUX 3 knob left of 6 o'clock
   (PRE). On the M479, click the printed name AUX 3 and select CUT UP. Open the fader slowly, then fast: the feed stops
   at about −75 dB with no click, and the blue light in the knob becomes a ring. Close the fader: the feed comes back
   below −78 dB. Push CH ON off: the feed stops under each rule. Select CUT DOWN: the feed sounds only while the fader
   is open. Select CH ONLY: the fader changes nothing. Do the same from a control surface with no page open
   (`faders/aux/3/pre_rule`). Restart the Tap: the rule is still there.
7. The second input (XTM #429). Use two flows with different sound. Select the first on the source screen of a channel
   and open its fader. Push the dim IN 1 key: the circuit board opens. Under INPUT 2, select the second flow at SOURCE.
   LEVEL shows both inputs. Close the board and push IN 1: the key shows IN 2, the sound changes with no click, and
   the source screen shows the second flow. The EQ, the fader and the routes stay. Push LINK on the board, and turn
   SENS: both sensitivities move. Push FALL BACK, select IN 1, and stop the first flow: after 3 seconds the key shows
   IN 2 with a warning sign. Start the first flow: after 1 second the key shows IN 1. Pick input 2 from a control
   surface with no page open (`faders/<n>/input_pick`). Restart the Tap: the second source and the pick are still
   there. Take a snapshot, change both inputs, recall it: no click, and the pick is as in the snapshot.
8. The REPLAY set (XTM #430; the switch itself is not built yet). `POST /api/faders {"ch": 5, "replay_set": true}`:
   `GET` shows `replay: {"on": false, "strips": [5], "live": []}`. `POST {"replay": true}` is refused with its
   reason, and nothing changes. `POST {"replay": false}` is taken. Restart the Tap: the set is still there. Take a
   snapshot, change the set, recall the snapshot: the set did not change.
9. Put a channel on GCA 1 (its GCA key). Open the GCA masters (GCAS) in a second window and switch GCA 1 off. Make sure
   that the channel's cap is dim, that it does not move, and that the foot of the window says why. Switch GCA 1 on:
   the fader moves again. Raise the master and the fader to the top: the GCA key shows ▲.
10. On air with no page (XTM #401). Close every XTM window. Give channel 1 a source:
    `curl -s localhost:8467/api/faders -d '{"ch":1,"flow":"wbs-flow-ref-tone"}'`. Read
    `curl -s localhost:8467/api/faders | jq '.channels[0].on_air, .on_air'`: both are `true`. Send `{"ch":1,"on":false}`:
    both are `false`. Send `{"ch":1,"on":true,"m1":false,"m2":false}`: `false`. Send `{"ch":1,"subs":{"1":true}}`:
    `true`, and `.groups[0].on_air` is `true`.
11. Subscribe an NMOS IS-07 receiver to `faders/1/on_air`. Switch CH ON of channel 1 off and on fast. Make sure that the
    receiver gets each change, in order, and nothing more in the next 3 seconds. Restart the Tap: the receiver has the
    right value again within some seconds.
12. Rest the fader of a channel at its bottom and move it a little. Make sure that the tally does not flicker.
13. Two presses (XTM #400). Set a show ON AIR. On the circuit board of the M475A, push SOLO IN PLACE one time: the key
    says PRESS AGAIN and nothing changes. Push it again within 3 seconds: solo in place is on. Hold Control and click a
    fader that is under its −15 mark: PRESS AGAIN is at the top of the fader; a second Control + click moves it. Set the
    show to REHEARSE: each takes one press.
14. TONE OFF (XTM #403). Pick a POD-33 tone as the source of channel 3, and a microphone as the source of channel 4.
    Make sure that TONE is above the meter of channel 3 within 2 seconds, and that the TONE OFF key in the footer is
    lit. Push TONE OFF: the foot line says "TONE OFF: CH 3", CH ON of channel 3 is off, TONE is an outline, and
    channel 4 plays on. Push TONE OFF again: "NO TONE".
15. Do step 14 for each generator (M446, Bit Spitter, batch, arpeggio, Shepard, 8-channel ID), with the tone through
    an outboard insert, and with the tone on the flow of a sub-group. Send time code to a recorder during a press:
    the time code must not stop. Send `faders/tone_off` from a control protocol with every page closed.
16. Set a show ON AIR. Push CH ON of channel 3 (it carries tone): the key says PRESS AGAIN. Push it again within 3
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
