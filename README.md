# FADERS: the faders, the routing and the sub-groups of the console

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M470F Fader Module (128 channels)

```mermaid
flowchart LR
    M470F__input(["INPUT"])
    M470F__sense[/"SENSITIVITY"\]
    M470F__equaliser["EQ INSERT"]
    M470F__compressor["COMP INSERT"]
    M470F__insert["INSERT POINT"]
    M470F__meter>"STRIP METER"]
    M470F__fader[/"FADER"\]
    M470F__on["CH ON"]
    M470F__solo["SOLO IN PLACE"]
    M470F__pan["PAN"]
    M470F__input --> M470F__sense
    M470F__sense --> M470F__equaliser
    M470F__equaliser --> M470F__compressor
    M470F__compressor --> M470F__insert
    M470F__insert --> M470F__fader
    M470F__fader --> M470F__on
    M470F__on --> M470F__solo
    M470F__solo --> M470F__pan
    M470F__pan --> M470R__assign
    M470F__insert --> M470F__meter
    M470F__insert --> M470R__auxiliary
    M470F__fader -.-> M470R__auxiliary
    M470R__assign["M470R · M1 M2 SUB KEYS"]:::outside
    M470R__auxiliary["M470R · AUX SENDS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M470R Assignment Module (also the M460 face for channels 57-128)

```mermaid
flowchart LR
    M470R__assign{{"M1 M2 SUB KEYS"}}
    M470R__auxiliary[/"AUX SENDS"\]
    M470R__master_bus(("MASTER BUS"))
    M470R__sub_bus(("SUB 1-8 BUSES"))
    M470R__bus_meter>"BUS METERS"]
    M470R__master_output(["MASTER OUT"])
    M470R__sub_output(["SUB OUT"])
    M470R__assign --> M470R__master_bus
    M470R__assign --> M470R__sub_bus
    M470R__auxiliary --> M479__talk_sum
    M470R__master_bus --> M470R__master_output
    M470R__sub_bus --> M470R__sub_output
    M470R__sub_bus --> M473__fold
    M470R__master_bus --> M470R__bus_meter
    M470R__sub_bus --> M470R__bus_meter
    M479__talk_sum["M479 · AUX 1-8 SUM"]:::outside
    M473__fold["M473 · STEREO FOLD"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M473 Submaster Module

```mermaid
flowchart LR
    M473__input(["PATCHED FLOW"])
    M473__fold(("STEREO FOLD"))
    M473__equaliser["EQ INSERT"]
    M473__compressor["COMP INSERT"]
    M473__insert["INSERT POINT"]
    M473__meter>"GROUP METER"]
    M473__level[/"SUB FADER"\]
    M473__on["ON"]
    M473__assign{{"M1 / M2"}}
    M473__auxiliary[/"AUX SENDS"\]
    M473__input --> M473__fold
    M473__fold --> M473__equaliser
    M473__equaliser --> M473__compressor
    M473__compressor --> M473__insert
    M473__insert --> M473__level
    M473__level --> M473__on
    M473__on --> M473__assign
    M473__assign --> M470R__master_bus
    M473__input --> M473__meter
    M473__fold --> M473__meter
    M473__insert --> M473__auxiliary
    M473__level -.-> M473__auxiliary
    M473__auxiliary --> M479__talk_sum
    M470R__master_bus["M470R · MASTER BUS"]:::outside
    M479__talk_sum["M479 · AUX 1-8 SUM"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M479 AUX Summing Module

```mermaid
flowchart LR
    M479__talk(["INTERCOM TALK"])
    M479__talk_sum(("AUX 1-8 SUM"))
    M479__level[/"AUX MASTER"\]
    M479__on["ON"]
    M479__meter>"AUX METERS"]
    M479__output(["AUX OUT"])
    M479__talk --> M479__talk_sum
    M479__talk_sum --> M479__level
    M479__level --> M479__on
    M479__on --> M479__output
    M479__on --> M479__meter
```

### M470G GCA Master Module (eight)

```mermaid
flowchart LR
    M470G__master[["GCA FADER / ON"]]
    M470G__master -.-> M470F__fader
    M470F__fader["M470F · FADER"]:::outside
    classDef outside stroke-dasharray: 4 4
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M470F Fader Module** | ONE CONSOLE CHANNEL: ON, PAN, FADER, METER | [#faders](https://xtm.wbsps.ca/#faders) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M460 M460 Assignment Module** | THE M460 BUS ASSIGN KEYS AND AUX SENDS OF ONE CHANNEL, CHANNELS 57-128 | [#fadersroute](https://xtm.wbsps.ca/#fadersroute) | new; from [M460](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M460-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M470R Assignment Module** | THE BUSES AND AUX SENDS OF ONE CHANNEL | [#fadersroute](https://xtm.wbsps.ca/#fadersroute) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M473 Submaster Module** | ONE SUB GROUP TO THE MASTERS AND AUXES | [#summing](https://xtm.wbsps.ca/#summing) | [M473](https://github.com/WardBeckSystems/MODULES.SUMMING.M473-Submaster-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M479 AUX Summing Module** | THE FOUR AUX MASTERS, EACH WITH A VU | [#summing](https://xtm.wbsps.ca/#summing) | [M479](https://github.com/WardBeckSystems/MODULES.SUMMING.M479-Dual-Auxiliary-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M470S Send Fader Module** | ONE SEND TO ONE AUX BUS, ON A FADER | [#auxiliarysends](https://xtm.wbsps.ca/#auxiliarysends) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M479S Send Bus Module** | PICKS THE AUX BUS OF THE SEND FADERS | [#auxiliarysends](https://xtm.wbsps.ca/#auxiliarysends) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M470G GCA Master Module** | ONE FADER FOR A GROUP OF CHANNELS | [#gca](https://xtm.wbsps.ca/#gca) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

Faders.WBSps.ca holds the faders of the Ward-Beck XTM console and the Tap plugin that mixes them.

- The XTM shows them under the footer's **CONSOLE** drop-up: **FADERS**, **FADER ROUTE**, **SUMMING**, **CONSOLE EQ**
  SUMMING FX and GCA.
- The Ward-Beck Audio Tap does the mix (`/api/faders`, crate `wbs-faders`).
- The user asked for it (user, 2026-12-06: "a rack of faders from the AMS81 … those should be called M470F for
  fader", "each should have two pages").

| Module | What it does |
|---|---|
| **M470F** (FADER page) | One channel: the input selector, CH ON, SOLO, PAN · PUSH · PICK, the P&G fader of the AMS-81 and the meter |
| **M470R** (ROUTE page) | The assigns of the same channel: M1 · M2, SUB 1 … 8, SENS, INSERT, TRANSDUCER and AUX 1 … 4 |
| **M473** | One sub-group: SUB n of the console plus a flow of any width, folded to stereo, onto the masters and the auxes |
| **M479** | Four AUX (auxiliary) masters, each with a square VU (volume unit) meter. Two modules hold AUX 1-4 and AUX 5-8 |
| **M470G** | One GCA master: its fader turns all the channels on it up or down together. No audio goes through it |
| CONSOLE EQ | The EQ insert of each channel: M462B / M462A / M462, sixteen banks of eight |
| SUMMING FX | The EQ (M462B) and the compressor (M466 + M466M) of each sub-group |

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

- M470F Fader Module
- M460 M460 Assignment Module
- M470R Assignment Module
- M473 Submaster Module
- M479 AUX Summing Module
- M470G GCA Master Module
- M470S Send Fader Module
- M479S Send Bus Module

### M470F Fader Module

#### What it is for

The M470F is one channel of the console: its source, its place in the stereo picture, its fader and its meter. Use it for the live mix. The console has 128 channels, and the bucket shows eight of them at a time.

#### How it works

The Audio Tap mixes the sound on this computer. The source goes through the sensitivity, the equalizer, the compressor and the insert to the fader. From there it goes through CH ON and PAN to the masters, the sub groups and the aux sends. The M470R, the other face of the same strip, selects those buses. A new channel starts at 0 dB, in the centre, on, and assigned to both masters.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Source screen** | Selects the flow of the channel, for the input that the IN 1 / IN 2 key shows. When the source goes away, the screen keeps its last name, shows GONE and is inverted. PLAYBACK with a striped edge on the module: REPLAY has put the channel on the recording, and it does not play its input. The screen is then no selector. |
| 2 | **IN 1 / IN 2** | Shows which of the two inputs of the channel is heard. Push it to fade to the other input in 10 milliseconds. The EQ, the dynamics, the fader and the routes stay. The source screen and SENS then show that input. The key is dim while input 2 has no source: push it to open the circuit board, and select the source of INPUT 2 there. IN 2 with a warning sign: FALL BACK changed to input 2 because input 1 is silent. With an older Audio Tap the key is not there. |
| 3 | **CH ON** | Turns the channel on or off. Off also stops the aux sends that are set to PRE. It starts on. While a show is ON AIR, CH ON on a channel that carries line-up tone takes two presses: the first press says PRESS AGAIN. |
| 4 | **PAN** | Moves the sound from left to right. On a stereo source it is the balance, and it shows BAL. A double-click centres it. |
| 5 | **PUSH** | Moves the sound closer (F) or away (B). A double-click centres it. |
| 6 | **PICK** | Sets the height of the sound, from the ceiling (C) to the floor (F). A double-click centres it. |
| 7 | **SOLO** | Sends this channel to the monitor, after its fader. The masters do not change. While solo in place is on, the key reads SIP, and only soloed and solo safe channels stay in the masters. A tap leaves the key on. A hold keeps it on only while you hold it. |
| 8 | **PFL** | Sends this channel to the pre-fader listen bus of the monitor. The mix does not change. A tap leaves the key on. A hold keeps it on only while you hold it. |
| 9 | **AFL** | Sends this channel to the after-fader listen bus of the monitor, with its PAN. The mix does not change. A tap leaves the key on. A hold keeps it on only while you hold it. |
| 10 | **S SAFE** | Keeps this channel in the masters while another channel is soloed in place. |
| 11 | **OFF, READ, TOUCH, LATCH, WRITE** | Select what the automation does with this strip. OFF does not record or play. READ follows the take. TOUCH, the start mode, writes while you hold the fader. LATCH writes from the first move until the stop. WRITE replaces the take as it runs. |
| 12 | **SAFE** | Protects the strip: playback never moves it. |
| 13 | **TRIM** | Makes the mode keys write and play a trim offset in place of the move itself. |
| 14 | **ALL** | Selects the kind of control that the mode keys set. Each push goes to the next kind: ALL, FADER, CUT, SEND, S.CUT, SOFT. |
| 15 | **Fader** | Sets the level of the channel, from off at the bottom to 15 dB of gain at the top. Unity gain is at the −15 mark. A double-click or Control + click goes to unity. While its GCA master is off or at the 70 mark or below, the fader is held: the cap is dim and does not move. While the show of the channel is ON AIR, a Control + click that raises the fader takes two presses: the first press says PRESS AGAIN, and the second press within 3 seconds moves the fader. |
| 16 | **Meter** | Shows the level of the channel: bars or, in the Ward-Beck.ca and McCurdy.ca looks, a VU meter where 0 VU is −18 dBFS. TONE above the meter means that the channel carries line-up tone. It is lit while the channel is on, and an outline while the channel is off. Its tooltip names the generator. |
| 17 | **ROUTE** | Turns this strip to its routing face, the M470R. It does nothing while the bucket with the routing is also on the screen. |
| 18 | **EQ** | Opens the equalizer of this channel. |
| 19 | **GCA** | Puts the strip on a GCA master. Each push goes to the next one, 1 to 8, and then to none. The key shows the number and lights. A sign in its corner shows a bar while the fader is held. It shows ▲ or ▼ while fader plus master is past the top or the bottom of the range. |
| 20 | **GCAS** | Opens the bucket of the eight GCA masters. |
| 21 | **Tape** | Holds the name of the channel. Click it to write (16 characters at most), to colour it or to draw on it. A new source puts a new tape on top. A click on an old strip at its left goes back to that source. |
| 22 | **INSERT RETURN** | In the drawer under the bottom screw. Selects the flow that comes back into the insert of the channel. |

#### How to put a source on the air

1. Click the source screen and pick the flow of the source.
2. Pull the fader to the bottom.
3. Push CH ON until it lights.
4. Raise the fader until the meter shows the level that you want.
5. Turn PAN to put the sound left or right.

**Result:** The sound is in MASTER 1 and MASTER 2, and the meter moves with it.

#### How to find a channel that makes a noise

1. Push PFL on the first channel and listen on the monitor.
2. Push PFL again and go to the next channel.
3. Stop at the noisy channel.
4. Push CH ON on that channel to turn it off.
5. Push SOLO CLEAR on a monitor module.

**Result:** Only the noisy channel is off, and no listen key is in.

#### How to record the moves of a fader

1. Push TOUCH on the strip.
2. Start the automation take.
3. Hold the fader and make the move.
4. Let go of the fader: writing stops.
5. Push READ and play the take again.

**Result:** The fader follows the move that you made.

#### How to take line-up tone off before air

1. Look for TONE above the meters: each such channel carries tone.
2. Push TONE OFF in the footer, under CHANGES. The key is lit while tone is on a path of the console.
3. Read the line at the foot of the window. It names each channel that was closed.

**Result:** CH ON is off on each channel that carried tone, so no tone is in MASTER, SUB or AUX. The generators keep running for other users, and time code is not changed. Push CH ON to bring a channel back.

#### How to keep a strip under the hand while the banks change

1. Push PIN on the M470B at the side of the bucket.
2. Touch the channel in the list.
3. Make sure that the strip shows in the PINS bucket at the right end.
4. Change the bank. The pinned strip stays.

**Result:** The pinned strip and the strip in its bank are one channel: both faders move together.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The meter moves, but the channel is not in the mix. | Another channel is soloed in place, or no bus is selected. | Push SOLO CLEAR on a monitor module. Then push ROUTE and make sure that M1 and M2 are lit. |
| The fader moves by itself. | The strip follows a take of the automation. | Push OFF or SAFE on the strip. |
| The fader is up, but the channel is quiet or silent. | The channel is on a GCA master that is down or off. | Push GCAS and raise that master, or push GCA until no number shows. |
| The fader does not move, and its cap is dim. | The channel is on a GCA master that is off or almost off, so the page holds the fader. | Push GCAS, then push ON and raise that master. Or push GCA until no number shows. |
| The source screen is inverted and shows GONE. | The sender of the flow stopped. | Start the sender again, or pick another flow. |
| The key shows IN 2 with a warning sign. | FALL BACK is on, and input 1 was silent for 3 seconds. The channel plays input 2. It goes back by itself after input 1 has sound for 1 second. | Find why input 1 is silent. Push the key to stay on input 2, or set FALL BACK off on the circuit board. |
| The source screen shows PLAYBACK, and the module has a striped edge. | REPLAY is on, and the channel is in its set. It plays the recording of the recorder, not its microphone. This is no fault. GONE on the screen: the recorder does not play, and the channel is silent. | Set REPLAY off to bring every channel back to its input. |

#### Good to know

- The keys of the M470B at the side select which eight channels you see.
- PUSH moves the sound in depth. It is not a push button.
- A pinned strip shows its home bank in place of ROUTE, and UNPIN in place of EQ. The home bank key turns the console to that bank.
- Each window pins up to four strips of its own. A reload keeps them, and a new window starts with the last list.

### M460 M460 Assignment Module

#### What it is for

This M460 routes one of the channels 57 to 128. It does the same job as the M470R of channels 1 to 56, but each aux send also has its own key. Use it to select the buses and the foldback of the channel.

#### How it works

The strip is the routing face of the same channel that the M470F shows as a fader. The white keys send the sound to the masters and the sub groups. The amber keys turn the eight sends on and off, and the knobs set their levels. Sends 1 to 4 are the aux buses. Sends 5 to 8 have the name FB (foldback, the sound that performers hear). The Audio Tap makes the mix.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **M1 and M2** | Send the channel to MASTER 1 (left) and MASTER 2 (right). Both start on. |
| 2 | **SUB 1 to SUB 8** | Send the channel to the sub groups. They work in pairs: an odd number takes the left share of PAN, an even number the right. |
| 3 | **A1 to A4** | Turn aux sends 1 to 4 on or off. The level of the knob stays. |
| 4 | **FB5 to FB8** | Turn sends 5 to 8, the foldback, on or off. |
| 5 | **Source screen** | Selects the flow of the channel. It is the same source that the fader face shows. |
| 6 | **Meter** | Shows the level of the channel. |
| 7 | **SENS** | Sets the input sensitivity from −20 to +20 dB. It starts at 0 dB, and a double-click sets it back. |
| 8 | **INSERT: PRE FDR** | Puts an insert in the path, after the equalizer and compressor and before the fader. It starts out. |
| 9 | **INSERT: PRE EQ** | Puts an insert in the path, after SENS and before the equalizer. It starts out. |
| 10 | **INSERT: POST FDR** | Puts an insert in the path, after the fader and before PAN and the assigns. It starts out. |
| 11 | **Multitrack outs TRACK 1 to TRACK 32** | On the circuit board: hold the model number for 0.6 s, then open CIRCUIT and SETTINGS. Send this channel to the tracks, after its fader and its POST FDR insert. SOLO does not change a track. |
| 12 | **TRANSDUCER** | Opens the page where you pick the maker, the model, the type and the pattern of the microphone. |
| 13 | **Send knobs** | Sets the level of the send from off to +10 dB. Turn left from the 6 o'clock position for PRE (before the fader), or right for POST (after the fader). It starts off. A double-click changes the tap at the same level, and Control + click sets 0 dB. |
| 14 | **FB5-8 / A1-4** | Changes the four knobs of all the strips between sends 1 to 4 and sends 5 to 8. |
| 15 | **FADER** | Turns this strip to its fader face. |
| 16 | **EQ** | Opens the equalizer of this channel. |
| 17 | **GCA** | Puts the strip on the next GCA master, 1 to 8, and then on none. |
| 18 | **GCAS** | Opens the bucket of the eight GCA masters. |
| 19 | **Tape** | Holds the name of the channel. Click it to write, to colour it or to draw on it. |
| 20 | **INSERT RETURN** | In the drawer under the bottom screw. Selects the flow that comes back into each of the three inserts. |

#### How to send a channel to the foldback of a performer

1. Push FB5-8 until the knobs show sends 5 to 8.
2. Push the amber FB5 key until it lights.
3. Turn the knob of send 5 to the left, for a send before the fader.
4. Stop at the level that the performer asks for.

**Result:** The performer hears the channel, also when its fader is down.

#### How to move a channel from the masters to a sub group

1. Push SUB 1 and SUB 2 until they light.
2. Push M1 and M2 until they are dark.
3. Go to the SUMMING bucket and look at groups 1 and 2.

**Result:** The channel comes into the masters through its sub group only.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The amber key is lit, but nothing goes to the bus. | The knob of that send is at off. | Turn the knob away from the 6 o'clock position. |
| The foldback goes away when the fader is down. | The send is set to POST. | Double-click the knob to change it to PRE at the same level. |
| INSERT is lit, but the sound is not processed. | No sound comes back, so the channel continues without the insert. | Push the bottom screw and pick the return flow. |

#### Good to know

- You see this face on the banks from 57-64 to 121-128. The banks before it show the M470R.
- The M460 bucket under its own name is another module: it routes flows to the outputs of the ROUTER.

### M470R Assignment Module

#### What it is for

The M470R is the routing face of channels 1 to 56. Use it to select where a channel goes: the masters, the eight sub groups and the eight aux sends. The sensitivity, the insert and the microphone data are also here.

#### How it works

It is the same channel as the M470F, seen from the other side. The Audio Tap takes the source and applies SENS. The sound then goes through the equalizer, the compressor, the insert and the fader to the buses that are lit. Each aux send takes the sound before the fader (PRE) or after it (POST). Each channel has two inputs. Each input has its own source, sensitivity and microphone. The channel plays one of them, and the Audio Tap fades between them in 10 milliseconds before the inserts. Input 2 has no source at the start, and the channel then works as a channel with one input.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **M1 and M2** | Send the channel to MASTER 1 (left) and MASTER 2 (right). Both start on. |
| 2 | **SUB 1 to SUB 8** | Send the channel to the sub groups. They work in pairs: an odd number takes the left share of PAN, an even number the right. They start off. |
| 3 | **Source screen** | Selects the flow of the channel, for the input that the IN 1 / IN 2 key shows. PLAYBACK with a striped edge on the module: REPLAY has put the channel on the recording, and it does not play its input. The screen is then no selector. |
| 4 | **IN 1 / IN 2** | Shows which of the two inputs of the channel is heard. Push it to fade to the other input in 10 milliseconds. The EQ, the dynamics, the fader and the routes stay. The source screen and SENS then show that input. The key is dim while input 2 has no source: push it to open the circuit board, and select the source of INPUT 2 there. IN 2 with a warning sign: FALL BACK changed to input 2 because input 1 is silent. With an older Audio Tap the key is not there. |
| 5 | **Meter** | Shows the level of the channel. TONE above the meter means that the channel carries line-up tone. It is lit while the channel is on, and an outline while the channel is off. Its tooltip names the generator. |
| 6 | **SENS** | Sets the input sensitivity from −20 to +20 dB in five turns. It starts at 0 dB, and a double-click sets it back. It is the sensitivity of the input that the IN 1 / IN 2 key shows. |
| 7 | **INSERT: PRE FDR** | Puts an insert in the path, after the equalizer and compressor and before the fader. It starts out. |
| 8 | **INSERT: PRE EQ** | Puts an insert in the path, after SENS and before the equalizer. It starts out. |
| 9 | **INSERT: POST FDR** | Puts an insert in the path, after the fader and before PAN and the assigns. It starts out. |
| 10 | **Multitrack outs TRACK 1 to TRACK 32** | On the circuit board: hold the model number for 0.6 s, then open CIRCUIT and SETTINGS. Send this channel to the tracks, after its fader and its POST FDR insert. SOLO does not change a track. |
| 11 | **INPUT 2 (circuit board)** | Hold the model number to open the circuit board. INPUT 2 is at the top of SETTINGS. SOURCE selects the flow of the second input. SENS sets its sensitivity from −20 to +20 dB. LEVEL shows the level of each input after its SENS. The IN key changes the input. LINK moves the two SENS by the same step, and they stop when one reaches its end. FALL BACK plays input 2 while input 1 is silent (below −60 dBFS for 3 seconds). It goes back after input 1 has sound for 1 second. It starts off. The microphone on the board is the microphone of the input that is heard: each input has its own. |
| 12 | **TRANSDUCER** | Opens the page where you pick the MAKER, MODEL, TYPE and PATTERN of the microphone. |
| 13 | **AUX 1 to AUX 4** | Sets the level of the send from off to +10 dB. Turn left from the 6 o'clock position for PRE (before the fader), or right for POST (after the fader). It starts off. A double-click changes the tap at the same level, and Control + click sets 0 dB. A right click opens a panel with the PAN of the send. |
| 14 | **Middle of an aux knob** | Turns the send off and on. The level stays. |
| 15 | **A5-8 / A1-4** | Changes the four knobs of all the strips between sends 1 to 4 and sends 5 to 8. |
| 16 | **FADER** | Turns this strip to its fader face, the M470F. The other strips stay. |
| 17 | **EQ** | Opens the equalizer of this channel. |
| 18 | **GCA** | Puts the strip on the next GCA master, 1 to 8, and then on none. |
| 19 | **GCAS** | Opens the bucket of the eight GCA masters. |
| 20 | **Tape** | Holds the name of the channel. Click it to write, to colour it or to draw on it. |
| 21 | **Bottom screw** | Opens the drawer of the insert. It lights while the return has sound. It is red when INSERT is in and no sound comes back. |
| 22 | **INSERT RETURN** | In the drawer under the bottom screw. Selects the flow that comes back into each of the three inserts. |

#### How to group the microphones of a band

1. Push SUB 1 and SUB 2 on each microphone channel.
2. Push M1 and M2 on the same channels until they are dark.
3. Open the SUMMING bucket.
4. Raise the faders of groups 1 and 2.

**Result:** Two faders control the level of the whole band.

#### How to send a channel to an effect

1. Turn AUX 1 to the right, to 0 dB.
2. Pick the AUX 1 flow as the source of the effect.
3. Pick the output of the effect as the source of a free channel.
4. Raise the fader of that channel.

**Result:** The effect follows the fader of the first channel.

#### How to put a processor in the insert

1. Pick the flow wbs-faders-ins- with the channel number as the source of the processor.
2. Push the bottom screw of the strip.
3. Pick the output of the processor at INSERT RETURN.
4. Push INSERT until it lights.

**Result:** The sound goes through the processor before the fader, and the screw is lit.

#### How to change to the spare microphone

1. Push the dim IN 1 key of the channel. The circuit board opens.
2. Under INPUT 2, select the flow of the spare microphone at SOURCE.
3. Set its SENS until LEVEL shows the same level for IN 1 and IN 2.
4. Close the board.
5. Push IN 1 when the first microphone fails.

**Result:** The key shows IN 2, and the channel plays the spare microphone. The EQ, the dynamics, the fader and the routes did not change.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The bottom screw is red. | INSERT is in, but no sound comes back. The channel goes on without the insert. | Pick the return flow in the drawer, or push INSERT to take it out. |
| The channel is only on one side. | Only M1 or only M2 is lit. | Push the other master key. |
| The aux send stops when you pull the fader down. | The knob is on the POST side. | Double-click the knob: it goes to PRE at the same level. |
| The key shows IN 2 with a warning sign. | FALL BACK is on, and input 1 was silent for 3 seconds. The channel plays input 2. It goes back by itself after input 1 has sound for 1 second. | Find why input 1 is silent. Push the key to stay on input 2, or set FALL BACK off on the circuit board. |
| The source screen shows PLAYBACK, and the module has a striped edge. | REPLAY is on, and the channel is in its set. It plays the recording of the recorder, not its microphone. This is no fault. GONE on the screen: the recorder does not play, and the channel is silent. | Set REPLAY off to bring every channel back to its input. |

#### Good to know

- A touch on the printed number of a send, for example A3, opens the AUX SENDS bucket on that bus.

### M473 Submaster Module

#### What it is for

The M473 is the master of one of the eight sub groups. Use it to control many channels, such as all the microphones of a band, with one fader. It can also send the group to the eight aux buses.

#### How it works

The channels that have SUB n lit come into group n directly. A flow that you pick on the screen is added to them. The sum goes through the insert and the fader, and then to MASTER 1, to MASTER 2 and to the aux sends. A group starts on, at 0 dB, and assigned to both masters. The Audio Tap makes the sum.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **AUX 8 to AUX 1** | Sets the level of the send from off to +10 dB. Turn left from the 6 o'clock position for PRE (before the fader), or right for POST (after the fader). It starts off. A double-click changes the tap at the same level, and Control + click sets 0 dB. |
| 2 | **Middle of an aux knob** | Turns the send off and on. The level stays. |
| 3 | **ON** | Turns the group on or off. All its channels follow. |
| 4 | **INSERT** | Puts the insert of the group in the path, before the fader. It starts out. |
| 5 | **SUB screen** | Shows the number of the group. Click it to add one more flow to the group. |
| 6 | **M1 and M2** | Send the group to MASTER 1 (left) and MASTER 2 (right). Both start on. |
| 7 | **Fader** | Sets the level of the group, from off to 15 dB of gain. Unity gain is at the −15 mark. A double-click goes to unity. |
| 8 | **Meter** | Shows the level of the group, one bar for each channel of its sound. TONE above the meter means that line-up tone is on the flow of the group or on its insert return. |
| 9 | **OFF, READ, TOUCH, LATCH, WRITE** | Select what the automation does with this strip. OFF does not record or play. READ follows the take. TOUCH, the start mode, writes while you hold the fader. LATCH writes from the first move until the stop. WRITE replaces the take as it runs. |
| 10 | **SAFE** | Protects the strip: playback never moves it. |
| 11 | **TRIM** | Makes the mode keys write and play a trim offset in place of the move itself. |
| 12 | **ALL** | Selects the kind of control that the mode keys set. Each push goes to the next kind: ALL, FADER, CUT, SOFT. |
| 13 | **Tape** | Holds the name of the group. Click it to write, to colour it or to draw on it. |
| 14 | **INSERT RETURN** | In the drawer under the bottom screw. Selects the flow that comes back into the insert of the group. |

#### How to control a group of channels with one fader

1. Go to the routing face of each channel.
2. Push the SUB key of the group, and push M1 and M2 off.
3. Come back to the SUMMING bucket.
4. Write the name of the group on its tape.
5. Move the fader of the group.

**Result:** All the channels of the group go up and down together, and their own balance stays.

#### How to compress a whole group

1. Pick the flow wbs-faders-gins- with the group number as the source of the compressor.
2. Push the bottom screw of the M473.
3. Pick the output of the compressor at INSERT RETURN.
4. Push INSERT until it lights.

**Result:** The compressor works on the sum of the group.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| A channel is louder than you expect when the group is up. | The channel goes to the masters directly and also through the group. | On the channel, push M1 and M2 until they are dark. |
| The group fader is up, but you hear nothing. | No channel has the SUB key of this group, or ON is off. | Push ON, and look at the SUB keys of the channels. |
| The group is only on one side. | The channels use only one group of the pair. | Push the two SUB keys of the pair, and raise the two groups. |

#### Good to know

- The console has eight M473 modules, SUB 1 to SUB 8. For a stereo group, use an odd and an even number together.
- TONE OFF in the footer takes line-up tone off a group: a flow with tone is taken off the group, and an insert with tone on its return goes out. The channels of the group play on.

### M479 AUX Summing Module

#### What it is for

The M479 has the masters of four aux buses. Use it to set the level that leaves the console for an effect, a foldback or another user of the bus.

#### How it works

The aux sends of the channels and of the sub groups add up on their bus. The M479 sets the level of that sum, and the Audio Tap sends it out as a flow. One module has AUX 1 to AUX 4, and the other has AUX 5 to AUX 8. From top to bottom the highest number comes first. Each master starts on, at 0 dB. Each master also has a PRE rule. It says when the PRE sends into its bus are cut. CH ONLY: only CH ON of the channel cuts them. This is the rule at the start. CUT DOWN: they are also cut while the fader is closed. CUT UP: they are also cut while the fader is open. CH ON off cuts a PRE send under each rule. A fader is open from −75 dB and closed below −78 dB. The fader of a channel includes its GCA. A closed GCA, or a GCA that is off, counts as a closed fader. For a sub group, the fader is its level. The POST sends and the INTERCOM talk do not follow the rule.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **VU meter** | Shows the level of the bus. 0 VU is −20 dBFS. |
| 2 | **ON** | Turns the bus on or off. |
| 3 | **LEVEL** | Sets the level of the bus from off to +10 dB. A double-click sets 0 dB. |
| 4 | **PRE rule** | The printed name AUX n is the key of the PRE rule. Click it, or right click it, and select when the PRE sends into this bus are cut: CH ONLY, CUT DOWN (also while the fader is closed) or CUT UP (also while the fader is open). It starts at CH ONLY. A mark beside the name shows CUT DOWN or CUT UP. SENDS ON FADERS in the same panel opens the AUX SENDS bucket on this bus. With an older Audio Tap the name opens only that bucket. |
| 5 | **Tape** | Holds the name of the bus, such as the effect that it feeds. Click it to write. |

#### How to feed an effect from an aux bus

1. Push ON of AUX 1 until it lights.
2. Double-click its LEVEL for 0 dB.
3. Turn AUX 1 on each channel that needs the effect.
4. Turn LEVEL until the effect gets the correct level.
5. Write the name of the effect on the tape.

**Result:** The needle shows the sum of the sends, and the effect gets it.

#### How to stop one bus quickly

1. Find the tape with the name of the bus.
2. Push its ON key.

**Result:** The lamp of the key is out, and the bus is silent. The sends of the channels do not change.

#### How to stop a cue feed when the channel goes on air

1. Set the cue send of each channel to PRE: turn its knob left from the 6 o'clock position.
2. Find the AUX master of the cue bus on the M479.
3. Click its printed name, and select CUT UP.
4. Open the fader of one channel.
5. Close the fader again.

**Result:** The cue feed of a channel is silent while its fader is open, and comes back when the fader is closed. On the routing face, the blue light of a send that is cut is a ring.

#### How to make a foldback follow the faders

1. Find the AUX master of the foldback on the M479.
2. Click its printed name, and select CUT DOWN.

**Result:** Each PRE send into this bus is silent while its fader is closed. The level of the send does not follow the fader.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The needle does not move. | No channel sends to the bus, or the sends are off. | Turn the knob of this aux on a channel, away from off. |
| The needle moves, but the receiver is silent. | The receiver does not take the flow of this bus. | Pick the aux flow in the source list of the receiver. |
| A PRE send is silent, and the blue light in its knob is a ring. | The PRE rule of its AUX master cuts the send now. | Click the printed name of that AUX master and select CH ONLY, or move the fader. |

### M470G GCA Master Module

#### What it is for

The M470G is a group fader without sound of its own. Use it to change the level of many channels together when they do not go to the same bus. The console has eight of them, GCA 1 to GCA 8.

#### How it works

No sound goes through a GCA master. It adds its gain to the fader of each channel that has its number on the GCA key. The sends after the fader follow it. The sends before the fader do not. At unity, the −15 mark, it changes nothing. While a master is off, or at the 70 mark or below, the pages hold the faders of its channels. A control surface, a recall and the automation can still move them.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **ON** | Turns the whole GCA on or off. Off mutes each channel on it. It starts on. |
| 2 | **Channel numbers** | Show the channels on this GCA. Push a number to take that channel off. The list shows NO CHANNELS when it is empty. A number carries the same sign as the GCA key of its strip. |
| 3 | **Fader** | Sets the gain that each channel of the GCA gets, from off to +15 dB. Unity gain is at the −15 mark. A double-click goes to unity. The cap follows a move made in another window. |
| 4 | **Tape** | Holds the name of the GCA. Click it to write, to colour it or to draw on it. |

#### How to control the guests with one fader

1. Go to the FADERS bucket.
2. Push GCA on each guest channel until it shows 1.
3. Open the GCA bucket.
4. Make sure that the numbers of the guests show on GCA 1.
5. Move the fader of GCA 1.

**Result:** All guests get louder or quieter together. Their own faders do not move.

#### How to take one channel out of the group

1. Find the number of the channel on the M470G.
2. Push that number.

**Result:** The number goes away, and the channel has only the level of its own fader.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| A channel is silent, but its fader is up and CH ON is lit. | Its GCA master is off or at the bottom. | Push ON and raise the fader of the GCA. |
| A foldback does not follow the GCA. | The send is set to PRE, before the fader. | Set the send to POST on the routing face of the channel. |
| The level of a channel jumps when you put it on a GCA. | The fader of the GCA is not at unity. | Double-click the fader of the GCA first. |
| A number on the M470G shows ▲. | The fader of that channel plus the master is above +15 dB, the top of one fader. | Lower the master or the fader of the channel. |

### M470S Send Fader Module

#### What it is for

The M470S puts one send of a channel on a fader. Use it to mix a foldback or an effects feed on faders in place of small knobs.

#### How it works

The AUX SENDS bucket has one M470S for each channel. Its fader is the send of that channel to the auxiliary bus that the M479S picks. It never changes the level of the channel. The scale reads true decibels: +10 at the top, 0 three quarters up, off at the bottom. A send that is off, or at off level, stands at the bottom. The band, the cap and the screen have the colour of the auxiliary buses, so that nobody takes this fader for a channel fader.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Screen** | Shows the auxiliary bus of this fader and the name on the tape of that bus. |
| 2 | **SEND** | Turns the send on or off. A send that is off keeps its level, and a thin mark shows it. Push again and the cap goes back to it. |
| 3 | **PRE** | Takes the send before the fader of the channel when it is lit, and after the fader when it is not. |
| 4 | **Fader** | Sets the level of the send, from off to +10 dB. The cap shows the bus, for example A3. Moved up from a send that is off, it turns the send on. A double-click, or Control and a click, sets 0 dB. A right-click opens PAN and REAR of the send. |
| 5 | **CH OFF, FADER OFF** | Say why a send that is on does not reach its bus: the channel is off, or the send is after a fader that is shut. |
| 6 | **Tape** | Holds the name of the channel, the same tape as on the M470F. Click it to write. |

#### How to mix a foldback feed on faders

1. Push SENDS on the M470B.
2. Push the key of the auxiliary bus on the M479S.
3. Make sure that each screen shows that bus.
4. Raise the fader of each channel that the performer wants to hear.

**Result:** The foldback feed changes. The channel faders and the programme do not.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The cap is high but the bus is silent | The strip says CH OFF or FADER OFF: the channel is off, or the send is after a shut fader. | Turn the channel on, open its fader, or push PRE. |
| The strip is dim and reads AVAILABLE | No show uses this bank and nothing is routed to the channel. | Route a source to the channel on the FADERS bucket. |

#### Good to know

- Each window has its own picked auxiliary bus. A reload keeps it. A new start never opens on this bucket.
- The sends of the sub-groups stay on the M473.

### M479S Send Bus Module

#### What it is for

The M479S picks the auxiliary bus that the send faders of the AUX SENDS bucket show. It also has the master of that bus.

#### How it works

The module has one key for each auxiliary bus, with the name on the tape of the bus. A push changes every M470S of this window to that bus. The row below is the master of the picked bus, the same control as on the M479.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **AUX 1 to AUX 8** | Pick the auxiliary bus of the send faders. The key of the picked bus is lit. With an Audio Tap that has four sends, keys 5 to 8 are off. |
| 2 | **ON** | Turns the master of the picked auxiliary bus on or off. |
| 3 | **Level knob** | Sets the level of the picked auxiliary bus. A double-click sets 0 dB. |
| 4 | **Meter** | Shows the level of the picked auxiliary bus. |
| 5 | **Tape** | Holds the name of the auxiliary bus. Click it to write. |

#### How to change to another auxiliary bus

1. Let go of every fader.
2. Push the key of the other bus.
3. Make sure that the screens and the caps show its number.

**Result:** The faders now show the sends to the other bus. No level changed.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The bus does not change while a fader is held | The bucket waits until the hand lets go, so that the held fader stays on its bus. | Let go of the fader. |

#### Good to know

- A touch on the printed A3 of an M470R, or on AUX 3 of an M479, opens the AUX SENDS bucket on that bus.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M470F Fader Module" height="420">
<img src="docs/front-m470r.png" alt="The front of the M470R Assignment Module" height="420">
<img src="docs/front-m473.png" alt="The front of the M473 Submaster Module" height="420">
<img src="docs/front-m479.png" alt="The front of the M479 AUX Summing Module" height="420">
<img src="docs/front-m470g.png" alt="The front of the M470G GCA Master Module" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: FADERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M470F for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#faders](https://xtm.wbsps.ca/#faders), [#fadersroute](https://xtm.wbsps.ca/#fadersroute), [#summing](https://xtm.wbsps.ca/#summing), [#auxiliarysends](https://xtm.wbsps.ca/#auxiliarysends) and [#gca](https://xtm.wbsps.ca/#gca). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

The steps of each job are in the [Manual](#manual).
<!-- /made:use -->

Start with the M470F: it makes the first sound. Then push ROUTE on it for the M470R, where the channel gets its buses.
SUMMING has the sub-groups and the AUX masters. GCA has the group faders: push the GCA key of a channel until it shows
the number of the GCA that you want. After GCA 8 the key goes back to none.

The fader scale has 0 at the top and ∞ (off) at the bottom. Unity (0 dB of gain) is the 15 mark: the sound goes
through as it is. The top of the scale is +15 dB. A double-click on a fader sets it to unity. The Ward-Beck.com look
shows no numbers: there, unity is the line at REF.

## Controls

M470F (FADER page):

| Control | What it does |
|---|---|
| Input selector | The MXL flow of the channel. The outputs of the bucket are not in the list. A source that is gone shows its last name and GONE; its id is in the tooltip. |
| CH ON | Turns the channel on and off (also the PRE sends, under each PRE rule of the M479). |
| SOLO | The monitor hears the channel after its fader (the AFL bus). In the solo in place mode (the key reads SIP, red) the masters and subs carry only the soloed and the SOLO SAFE channels. |
| PFL | Pre-fader listen: the monitor hears the channel before its fader. |
| AFL | After-fader listen: the monitor hears the channel after its fader, PAN kept. |
| S SAFE | SOLO SAFE: solo in place does not mute this channel. |
| PAN · PUSH · PICK | Left … right, closer … away, and the height. On a placed channel they move its position on the map. Double-click: centre. The API key of PICK is `pull`. |
| Fader | +15 dB at the top, off (∞) at the bottom, with the P&G taper. Double-click: unity. |
| Meter | The bars of the AMS-81 (micro POD-22), or one vertical VU in the Ward-Beck.ca and McCurdy.ca themes |
| ROUTE · EQ | ROUTE turns this channel to the other page (M470R). EQ turns it to its equalizer. Only this channel turns. |
| GCA · GCAS | GCA puts the channel on GCA 1, then 2 … 8, then none. GCAS opens the GCA bucket. |
| Name tape | Click it to type a name. A new source puts a new tape on top. Click the strip of an old tape to go back to its source. |

M470R (ROUTE page):

| Control | What it does |
|---|---|
| M1 · M2 | The assigns to MASTER 1 (left) and MASTER 2 (right) |
| SUB 1 … 8 | The assigns to the SUB buses, in pairs: odd = the left share, even = the right share |
| SENS | The input trim, −20 … +20 dB |
| INSERT | The INSERT point. The INPUTS router patches its return (INS CH n). The bottom screw shows the INSERT RETURN. |
| TRANSDUCER | Opens the microphone of the channel (as a hold on the model number M470R) |
| AUX knobs | One knob for each send, in pages A1-A4 and A5-A8. OFF is at 6 o'clock. Left of it is PRE (before the fader), right of it is PST (post fader). The level is −60 (off) … +10 dB. Push the middle: send off or on, level kept. Double-click: change PRE and PST. Control + click: 0 dB. |

M473 (SUMMING): INSERT, ON, the input selector, M1 · M2, the AUX sends, the fader, the meter and the name tape.
M479 (SUMMING): ON, the level knob (double-click: 0 dB), the VU meter, the PRE rule and the name tape for each AUX master. A click or a right click on the printed name (AUX n) opens the PRE rule; a mark beside the name shows a rule other than CH ONLY. The PRE rule says when the PRE sends into the bus are cut: CH ONLY (`channel_on`, by CH ON alone, the rule at the start), CUT DOWN (`cut_when_closed`, also while the fader is closed) or CUT UP (`cut_when_open`, also while the fader is open: a cue feed that stops on air). A fader is open from −75 dB and closed below −78 dB; between the two it stays as it was. The fader of a channel includes the level and ON of its GCA; the fader of a sub-group is its level. On the M470R and the M473, the blue light of a PRE send that its rule cuts is a ring. CHANNELS (M470B, from Channels.WBSps.ca) banks the console.

M470G (GCA):

| Control | What it does |
|---|---|
| ON | Off mutes each channel on this GCA. |
| Numbers | The channels on this GCA. Push a number to take that channel off. NO CHANNELS: none yet. |
| Fader | A gain on the fader of each channel on it, with the same scale as the M470F. The sends after the fader follow. The sends before the fader do not. |
| Name tape | Click it to type a name. |

Without the Tap, the buckets are dim and the controls do nothing.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M470F | in | the MXL flow that you pick, `wbs-rack-m462b-<n>` | – | – |
| M470F | out | `wbs-faders-filt-<n>` | – | – |
| M460 | in | the MXL flow that you pick, `wbs-rack-m462b-<n>` | – | – |
| M460 | out | `wbs-faders-filt-<n>` | – | – |
| M470R | in | the MXL flow that you pick, `wbs-rack-m462b-<n>` | – | – |
| M470R | out | `wbs-faders-filt-<n>` | – | – |
| M473 | in | `wbs-rack-m462b-<n>`, `wbs-rack-m466-<n>` | – | – |
| M473 | out | `wbs-faders-gfilt-<n>`, `wbs-faders-gcomp-<n>` | – | – |
| M479 | in | `wbs-coms-aux1`, `wbs-coms-aux2`, `wbs-coms-aux3`, `wbs-coms-aux4` | – | – |
| M479 | out | `wbs-faders-aux` | – | – |
| M470S | in | the MXL flow that you pick, `wbs-rack-m462b-<n>` | – | – |
| M470S | out | `wbs-faders-filt-<n>` | – | – |
| M479S | in | `wbs-coms-aux1`, `wbs-coms-aux2`, `wbs-coms-aux3`, `wbs-coms-aux4` | – | – |
| M479S | out | `wbs-faders-aux` | – | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `faders/1/level` is `GetFaders1Level` and `SetFaders1Level`; by OSC, the address `/faders/1/level`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/faders`**

```json
{
  "channels": [
    { "ch": 1, "stereo": false, "flow": "", "label": "", "sens_db": 0, "…": "20 more keys" },
    "… 127 more"
  ],
  "groups": [
    { "group": 1, "sub": 1, "flow": "", "label": "SUB 1", "channels": 1, "…": "14 more keys" },
    "… 7 more"
  ],
  "aux_masters": [{ "level_db": 0, "on": true, "talk": true }, "… 3 more"],
  "gcas": [{ "gca": 1, "level_db": 0, "on": true, "strips": [] }, "… 7 more"],
  "buses": {
    "master": { "flow": "wbs-faders-master", "dbfs": [-120, -120] },
    "sub": { "flow": "wbs-faders-sub", "dbfs": [-120, -120, "… 6 more"] },
    "aux": { "flow": "wbs-faders-aux", "dbfs": [-120, -120, -120, -120] }
  },
  "outs": [],
  "error": ""
}
```

**`POST /api/faders`**. The answer is the new state, as `GET` gives it.

```jsonc
{"ch":1,"flow":"wbs-flow-ref-tone","level_db":-6}
{"ch":1,"aux":2,"on":true}
{"group":1,"level_db":-3}
```
<!-- /made:api -->

All the routes and fields:

```
GET  /api/faders   {channels: [...] ×128, groups: [...] ×8, aux_masters: [...] ×8, gcas: [...] ×8, buses: {master, sub, aux}, outs: [...], error, on_air, tone}
GET  /api/faders/tone   {on_console, channels: [n], groups: [n], left: ["AUX 2: INTERCOM"], looked}   what TONE OFF would close now
POST /api/faders   {"tone_off": true}   TONE OFF: closes every channel and sub-group input that carries line-up tone
POST /api/faders   {"listen_clear": true}   SOLO CLEAR: every SOLO, PFL and AFL key out
GET  /api/faders   "listen": {"pfl", "afl", "active", "solo_in_place"}   the triggers of the listen buses (read-only)
POST /api/faders   {"ch": 1…128, "flow"?, "sens_db"?, "filt"?, "comp"?, "ins"?, "level_db"?, "pan"?, "push"?, "pull"?, "on"?, "solo"?, "solo_safe"?, "pfl"?, "afl"?, "m1"?, "m2"?, "subs"?, "gca"?: 0…8}
POST /api/faders   {"ch": 1…128, "aux": 1…8, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"group": 1…8, "flow"?, "filt"?, "comp"?, "ins"?, "level_db"?, "on"?, "m1"?, "m2"?}
POST /api/faders   {"group": 1…8, "aux": 1…8, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"aux_master": 1…8, "level_db"?, "on"?, "pre_rule"?: "channel_on" | "cut_when_closed" | "cut_when_open"}
POST /api/faders   {"gca": 1…8, "level_db"?, "on"?}
```

One body changes one thing. With `group`, the Tap ignores `ch` and `aux_master`. A number outside its range is set to
the nearest limit. The typed schema is in [rust/schema](rust/schema).

| Field | Values |
|---|---|
| `level_db` | Fader, group and GCA level as gain, −80 (off) … +15 dB; 0 = unity. AUX send and AUX master: −60 (off) … +10 dB |
| `sens_db` | −20 … +20 dB |
| `pan`, `push`, `pull` | −1 … +1 |
| `filt`, `comp`, `ins` | The EQ (equalizer), COMPRESSOR and INSERT switches |
| `subs` | `[bool ×8]`, or `{"n": bool}` for SUB n only |
| `outs` | The summing outputs now: `{flow, label, bus: "sub"|"aux", n}` |
| `pre_rule` | The PRE rule of an AUX master: when the PRE sends into its bus are cut. `channel_on` (the start), `cut_when_closed`, `cut_when_open`. Another word is an error and changes nothing. An older `faders.json` has none: `channel_on` |
| `fader_open` | Read only, on each channel and each group: the fader (with its GCA) is open. Open from −75 dB, closed below −78 dB; after a restart a fader between the two starts as closed |
| `on_air` | Read only, on each channel, on each group and for the whole console. See "On air" below |
| `tone`, `tone_from` | Read only, on each channel and each group: line-up tone is upstream, and the name of its generator. `tone` for the whole console: a press of TONE OFF would change something, or tone is left. See "Line-up tone" below |

The Tap transmits `wbs-faders-master` (2 channels), `wbs-faders-sub` (8 channels) and `wbs-faders-aux` (8 channels) as
MXL (Media eXchange Layer) flows. It also makes `wbs-faders-s<n>` and `wbs-faders-a<n>` (1 channel) while a strip is
routed to SUB n or AUX n. The insert sends are `wbs-faders-filt-<n>`, `-comp-<n>`, `-ins-<n>`, `-gfilt-<n>`,
`-gcomp-<n>` and `-gins-<n>`. The INTERCOM talks into AUX n through `wbs-coms-aux<n>`.

The Tap keeps the settings in `faders.json` beside its log. The strip, group and AUX 1-4 settings are also parameters of
the Tap registry (`rust/src/plugin.rs` `params()`, `GET /api/params?module=faders`), for example `faders/3/level`,
`faders/3/aux/2/on`, `faders/group/1/level`, `faders/aux/4/on` and `faders/aux/4/pre_rule`. Each is an NMOS IS-07 tally and an IS-12 object with
the same path. AUX 5-8 and the GCA masters have no parameter yet: use `POST /api/faders`.

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `faders/<n>/level`, n = 1 … 128 | FADERS 1 · LEVEL | number | −80 … 15 | dB | 0.1 | get, set |
| `faders/<n>/on`, n = 1 … 128 | FADERS 1 · CH ON | bool | true, false | – | – | get, set |
| `faders/<n>/solo`, n = 1 … 128 | FADERS 1 · SOLO | bool | true, false | – | – | get, set |
| `faders/<n>/pan`, n = 1 … 128 | FADERS 1 · PAN | number | −1 … 1 | – | 0.01 | get, set |
| `faders/<n>/push`, n = 1 … 128 | FADERS 1 · PUSH | number | −1 … 1 | – | 0.01 | get, set |
| `faders/<n>/pick`, n = 1 … 128 | FADERS 1 · PICK | number | −1 … 1 | – | 0.01 | get, set |
| `faders/<n>/sens`, n = 1 … 128 | FADERS 1 · SENSITIVITY | number | −20 … 20 | dB | 0.1 | get, set |
| `faders/<n>/filt`, n = 1 … 128 | FADERS 1 · EQ INSERT | bool | true, false | – | – | get, set |
| `faders/<n>/comp`, n = 1 … 128 | FADERS 1 · COMPRESSOR INSERT | bool | true, false | – | – | get, set |
| `faders/<n>/ins`, n = 1 … 128 | FADERS 1 · INSERT | bool | true, false | – | – | get, set |
| `faders/<n>/m1`, n = 1 … 128 | FADERS 1 · MASTER 1 | bool | true, false | – | – | get, set |
| `faders/<n>/m2`, n = 1 … 128 | FADERS 1 · MASTER 2 | bool | true, false | – | – | get, set |
| `faders/<n>/input`, n = 1 … 128 | FADERS 1 · INPUT | text | – | – | – | get, set |
| `faders/<n>/sub/<m>`, n = 1 … 128; m = 1 … 8 | FADERS 1 · SUB 1 | bool | true, false | – | – | get, set |
| `faders/<n>/aux/<m>/level`, n = 1 … 128; m = 1 … 4 | FADERS 1 · AUX 1 · LEVEL | number | −60 … 10 | dB | 0.1 | get, set |
| `faders/<n>/aux/<m>/on`, n = 1 … 128; m = 1 … 4 | FADERS 1 · AUX 1 · ON | bool | true, false | – | – | get, set |
| `faders/<n>/aux/<m>/pre`, n = 1 … 128; m = 1 … 4 | FADERS 1 · AUX 1 · PRE | bool | true, false | – | – | get, set |
| `faders/group/<n>/level`, n = 1 … 8 | M473 SUB 1 · LEVEL | number | −80 … 15 | dB | 0.1 | get, set |
| `faders/group/<n>/on`, n = 1 … 8 | M473 SUB 1 · ON | bool | true, false | – | – | get, set |
| `faders/group/<n>/m1`, n = 1 … 8 | M473 SUB 1 · MASTER 1 | bool | true, false | – | – | get, set |
| `faders/group/<n>/m2`, n = 1 … 8 | M473 SUB 1 · MASTER 2 | bool | true, false | – | – | get, set |
| `faders/group/<n>/filt`, n = 1 … 8 | M473 SUB 1 · EQ INSERT | bool | true, false | – | – | get, set |
| `faders/group/<n>/comp`, n = 1 … 8 | M473 SUB 1 · COMPRESSOR INSERT | bool | true, false | – | – | get, set |
| `faders/group/<n>/ins`, n = 1 … 8 | M473 SUB 1 · INSERT | bool | true, false | – | – | get, set |
| `faders/aux/<n>/level`, n = 1 … 4 | M479 AUX 1 · LEVEL | number | −60 … 10 | dB | 0.1 | get, set |
| `faders/aux/<n>/on`, n = 1 … 4 | M479 AUX 1 · ON | bool | true, false | – | – | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

### On air

The engine works out which strips reach the programme (`rust/src/on_air.rs`, XTM #401). The page does not have to.

| Path | Kind | True when |
|---|---|---|
| `faders/<n>/on_air`, n = 1 … 128 | bool, read only | Channel n has a source, and its gain to MASTER 1 or MASTER 2 is open |
| `faders/group/<n>/on_air`, n = 1 … 8 | bool, read only | SUB n is ON, is assigned to a master, and a flow of its own or a channel reaches it |
| `faders/on_air` | bool, read only | A channel or a group is on air |

- The path of a channel is: source, CH ON, the fader, the GCA (ON and level), PAN, then MASTER 1 or 2 directly, or a SUB
  and from there the group's ON, level and master assign. Each link can break it.
- While solo in place is on and a SOLO key is in, only the soloed and the SOLO SAFE channels are on air.
- An AUX send alone is not on air. PFL, AFL and a SOLO that only feeds the monitor change nothing.
- The engine uses the gain that the fader goes to, not the ramp. It opens at −75 dB and closes below −78 dB, so a fader
  that rests near its bottom does not make the tally flicker.
- The engine sets the three kinds of tally itself at each change, without a page. A quick on, off, on gives three
  events on NMOS IS-07. The parameters carry the mark `own_tally` for this.
- The same values are in `GET /api/faders` as `on_air`. An older Tap gives no `on_air`.

### Line-up tone and TONE OFF

The engine finds line-up tone on the console (`rust/src/tone.rs`, XTM #403). One key then takes it off every path.

| Path | Kind | Meaning |
|---|---|---|
| `faders/<n>/tone`, n = 1 … 128 | bool, read only | A test generator that runs is upstream of channel n |
| `faders/group/<n>/tone`, n = 1 … 8 | bool, read only | Tone is on the flow of SUB n, or on its INSERT return |
| `faders/tone` | bool, read only | A press of TONE OFF would change something, or tone is left on an INTERCOM talk |
| `faders/tone_off` | action | TONE OFF: the same as `POST /api/faders {"tone_off": true}` |
| `faders/group/<n>/input`, n = 1 … 8 | text | The flow added to SUB n. An undo can bring back a flow that TONE OFF took off |

- A test generator that runs puts the mark `tone` on its flow: the POD-33 tones, the M446, the Bit Spitters, the
  batch, the arpeggio, the Shepard tones, the 8-channel ID and diagonal. Time code, the game horn and the carts have
  no mark: they are not tone.
- The thread `faders-tone` looks once a second, and at once after a change of a source or an insert. It follows the
  signal path back from the input of each strip and from its INSERT return, through equalizers, routers and other
  processes. It does not enter the console's own outputs: an effect return goes quiet with its source.
- TONE OFF closes what is marked, looks one time more, and closes what is new:

| Where the tone is | What TONE OFF does |
|---|---|
| A channel, at any fader position | CH ON goes off. The input stays picked |
| A sub-group, on the flow of its own | That flow is taken off. Its channels play on |
| A sub-group, on its INSERT return | INSERT goes out |
| INTERCOM talk into an AUX | Not changed. `left` names it, and the key stays lit |

- The generators keep running: other users keep their tone.
- TONE OFF takes one press, also ON AIR: it only turns things off. CH ON brings a channel back. While a show is ON
  AIR, the page asks for a second press before CH ON brings tone back (the row `tone_to_main`, XTM #400).
- The faces show TONE above the meter of each such channel and group. The key is in the footer of the XTM.
- Not found: tone from outside the Tap, from a file, from a browser or from the sound system of the computer. A route
  changed less than about 3 seconds ago can still be judged by its old state.

`faders/solo_in_place` also carries `"two_presses": "solo_mode"`: while a show is ON AIR, a page asks for a second press
before it turns solo in place on (XTM #400). The Tap itself acts on one message.

A new parameter goes at the end of the list in `rust/src/plugin.rs`: NMOS IS-12 numbers the parameters in that order.

The triggers of the listen buses are read-only parameters, the last of the list (XTM #452):

| Path | Kind | Notes |
|---|---|---|
| `faders/listen/pfl` | bool, read-only | The trigger of the PFL bus: a PFL key is in. |
| `faders/listen/afl` | bool, read-only | The trigger of the AFL bus: an AFL key is in, or a SOLO while solo in place is off. |
| `faders/listen/active` | bool, read-only | Either of the two buses is active. |
| `faders/listen/solo_in_place` | bool, read-only | A SOLO is lit in the solo in place mode. It moves no monitor. |

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-faders`](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src)

<details>
<summary>150 public items</summary>

| Public item | What it does |
|---|---|
| `enum BeforeFaderRule` (`before_fader_rule`) | When the PRE-FADER sends into one auxiliary bus are cut. |
| `const RULES_AT_THE_START: [BeforeFaderRule; AUXILIARIES] = [BeforeFaderRule::Ch …` (`before_fader_rule`) | The rule of each auxiliary bus at the start: CHANNEL ON alone. |
| `const RULE_WORDS: [(BeforeFaderRule, &str); 3] = [(BeforeFaderRule::ChannelOn …` (`before_fader_rule`) | The three rules with their words on the wire, `channel_on` first. |
| `fn word(self) -> &'static str` (`before_fader_rule`, `BeforeFaderRule`) | Gives the word of the rule on the wire and in faders.json. |
| `fn from_word(word: &str) -> Option<BeforeFaderRule>` (`before_fader_rule`, `BeforeFaderRule`) | Reads a rule from its word. |
| `fn before_fader_gain(rule: BeforeFaderRule, on: bool, fader_is_open: bool) -> f64` (`before_fader_rule`) | Gives the gain of a PRE-FADER send before its level: 1 when it is heard, 0 when it is cut. |
| `enum ListenPoint` | The place of the strip that PFL takes, one choice for the console. |
| `const ALL: [ListenPoint; 4] = [ListenPoint::Input, ListenPoint::BeforeEqualiser …` (`ListenPoint`) | Every place, in the order of the signal. |
| `fn name(self) -> &'static str` (`ListenPoint`) | Gives the name on the wire and in faders.json. |
| `fn from_name(name: &str) -> Option<ListenPoint>` (`ListenPoint`) | Gives the place of a name, or None. |
| `const LISTEN_OUTPUTS: [(&str, &str, usize); 2] = [("wbs-faders-pfl", "FADERS PF …` | The two listen transmitters: flow id, label, channels. |
| `fn listening_flow() -> Option<&'static str>` | Gives the flow that the monitor controller should play now, or None. |
| `fn sensitivity_to_gain(decibels: f64) -> f64` | Gives the gain of SENSITIVITY (the input trim), clamped to `SENSITIVITY_RANGE`. |
| `fn fader_gain(decibels: f64) -> f64` | Gives the gain of the fader. |
| `fn auxiliary_gain(decibels: f64) -> f64` | Gives the gain of an auxiliary send or auxiliary master. |
| `fn send_live(on: bool, level_decibels: f64) -> bool` | Tells if an auxiliary send is live: its ON key is on and its level is above the bottom of `AUXILIARY_RANGE` (off). |
| `fn pan_law(pan: f64) -> (f64, f64)` | Gives the constant-power pan law: (left, right), −3 decibels each at the centre. |
| `fn fold(bus: &[Vec<f64>], frame_count: usize) -> (Vec<f64>, Vec<f64>)` | Folds a bus of any width to stereo (left, right) for `frame_count` samples. - Mono goes to both sides. |
| `fn apply(left: &[f64], right: &[f64], coefficients: &[[f64; COEFFICIENT_COUNT]], buses: &mut [Vec<Vec<f64>>; 3])` | Adds one block of a strip (left, right; the same for mono) into the masters and the subs (auxiliary.rs does the auxiliaries), with the coefficients `c[i][k]` … |
| `fn insert_module(strip_index: usize, which: usize) -> String` | Gives the bucket module of insert `which` (0 equaliser, 1 COMPRESSOR) of strip `k` (0-based). - The equaliser, by bank of eight: channel 1-8 the M462Bs, 9-16 … |
| `fn group_insert_module(group_index: usize, which: usize) -> String` | Gives the bucket module of insert `which` of sub-group `g` (0-based): M462B.31 … .38, M466.31 … .38. |
| `fn insert_send_flow(strip_index: usize) -> String` | Gives the flow of the INSERT point send of strip `k`. |
| `fn before_equaliser_send_flow(strip_index: usize) -> String` | Gives the flow of the `PRE EQ INSERT` send of strip `strip_index`. |
| `fn before_equaliser_return_flow(strip_index: usize) -> String` | Gives the `PRE EQ INSERT` return of strip `strip_index` in the ROUTER. |
| `fn after_fader_send_flow(strip_index: usize) -> String` | Gives the flow of the POST FADER INSERT send of strip `strip_index`. |
| `fn after_fader_return_flow(strip_index: usize) -> String` | Gives the POST FADER INSERT return of strip `strip_index` in the ROUTER. |
| `fn group_insert_send_flow(group_index: usize) -> String` | Gives the flow of the INSERT point send of sub-group `g`. |
| `fn insert_return_flow(strip_index: usize) -> String` | Gives the INSERT point return of strip `k`: the insert return destination of the ROUTER. |
| `fn group_insert_return_flow(group_index: usize) -> String` | Gives the INSERT point return of sub-group `g` in the ROUTER. |
| `fn group_send_flow(group_index: usize, which: usize) -> String` | Gives the flow that sub-group `g` sends to its insert `which` (2 channels). |
| `fn rack_out(id: &str) -> String` | Gives the output flow of a bucket module, with the same name as apps/racks gives it. |
| `fn send_flow(strip_index: usize, which: usize) -> String` | Gives the flow that strip `k` sends to its insert `which`. |
| `fn after_inserts(strip_index: usize, flow: &str, inserts: [bool; 2]) -> String` | Gives the flow that carries the signal of strip `k` after its inserts (`flow`: its input). |
| `fn insert_feed(strip_index: usize, flow: &str, inserts: [bool; 2], which: usize) -> String` | Gives the flow that feeds insert `which` of strip `k`: the input, or the output of the equaliser when both inserts are in. |
| `const OPEN_DECIBELS: f64 = -75.0` (`on_air`) | A path with this gain or more is open, decibels. |
| `const CLOSE_DECIBELS: f64 = -78.0` (`on_air`) | A path under this gain is closed, decibels. |
| `const OPEN_FROM_DECIBELS: f64 = OPEN_DECIBELS` (`on_air`) | The same two levels under the names of the PRE rule of the auxiliary masters (before_fader_rule.rs, XTM issue 433). |
| `const CLOSED_BELOW_DECIBELS: f64 = CLOSE_DECIBELS` (`on_air`) | – |
| `fn stays_open(was_open: bool, level_decibels: f64) -> bool` (`on_air`) | Tells if a fader at `level_decibels` is open: open from −75 decibels, closed below −78 decibels, and between the two it stays as it was (`was_open`). |
| `fn strip_is_on_air(strip: &crate::Strip) -> bool` (`on_air`) | Tells if a strip is on air in the simple form, from the strip alone (the whole rule is `update`): it has a source that is heard, CHANNEL ON is in, its fader … |
| `struct OnAir` (`on_air`) | What is on air now: each strip, each sub-group, and any of them. |
| `fn new(strip_count: usize) -> OnAir` (`on_air`, `OnAir`) | Makes the state of a bucket where nothing is on air yet. |
| `struct Change` (`on_air`) | One tally that changed: its parameter path, its label and its new value. |
| `fn strip_tally(number: usize) -> (String, String)` (`on_air`) | Gives the path and the label of the tally of strip `number` (1 …). |
| `fn group_tally(number: usize) -> (String, String)` (`on_air`) | Gives the path and the label of the tally of sub-group `number` (1 …). |
| `const ANY_TALLY: (&str, &str) = ("faders/on_air", "FADERS · ANY ON AIR")` (`on_air`) | The path and the label of the tally of the whole console. |
| `fn plug()` | Plugs the faders into the host: the route, the signal path, the parameters and the start. |
| `fn playback_flow(number: usize) -> String` (`replay`) | Gives the name of the playback flow of strip `number` (1 … 128), as the recorder writes it. |
| `struct Playback` (`replay`) | REPLAY on one strip. |
| `struct PlaybackReply` (`replay`) | REPLAY of one channel in the GET reply. |
| `struct LiveStrip` (`replay`) | A strip of the set that stays live, with the cause. |
| `struct ReplayReply` (`replay`) | REPLAY of the console in the GET reply: `replay`. |
| `struct ReplaySet` (`replay`) | The REPLAY switch in a POST: `{"replay": true}`. |
| `struct SecondInput` (`second_input`) | The second input of a strip: its flow, the last known name of the flow, and its own SENSITIVITY. |
| `struct Inputs` (`second_input`) | What a strip keeps for its two inputs. |
| `fn new() -> Inputs` (`second_input`, `Inputs`) | Makes the inputs of a new strip: no second source, input 1 picked, no link, no fall back. |
| `fn input_in_use(&self) -> usize` (`second_input`, `Strip`) | Gives the input that is heard: 2 when it is picked, or when the strip fell back to it; else 1. |
| `fn source(&self) -> &str` (`second_input`, `Strip`) | Gives the flow that is heard ("" for none): the playback flow of a strip on playback (replay.rs), else the flow of the input in use. |
| `fn has_source(&self) -> bool` (`second_input`, `Strip`) | Tells if one of the two inputs has a flow. |
| `fn inputs_on_air(&self) -> [bool; 2]` (`second_input`, `Strip`) | Tells for each input if it is on air: the input in use of a strip that is on air (on_air.rs). |
| `struct SecondInputSet` (`second_input`) | The second input in a POST: `{"ch": 3, "second": {"flow": "wbs-mic-b", "sens_db": -4}}`. |
| `struct InputKeys` (`second_input`) | The keys of the two inputs in a POST for one strip. |
| `struct SecondInputReply` (`second_input`) | Input 2 of a channel in the GET reply. |
| `struct InputsReply` (`second_input`) | The two inputs of a channel in the GET reply. |
| `const MARK: &str = "tone"` (`tone`) | The mark of a flow that carries line-up tone. |
| `struct Found` (`tone`) | What one look found. |
| `fn strip(&self, strip_index: usize) -> &str` (`tone`, `Found`) | Gives the generator on strip `strip_index` ("": none). |
| `fn group(&self, group_index: usize) -> &str` (`tone`, `Found`) | Gives the generator on sub-group `group_index`: on its own flow, else on its INSERT return ("": none). |
| `struct Sources` (`tone`) | The flows where the look starts, read from one status of the bucket. |
| `fn is_empty(&self) -> bool` (`tone`, `Sources`) | Tells if no flow is picked anywhere. |
| `fn sources(status: &Value) -> Sources` (`tone`) | Gives where a look starts, from the status `status` (GET /api/faders). |
| `fn look_with(sources: &Sources, own_output: &dyn Fn(&str) -> bool, lookup: &dyn Fn(&str) -> Option<Hop>) -> Found` (`tone`) | Looks for tone upstream of each source of `sources`, with the path lookup `lookup`. |
| `fn found() -> Found` (`tone`) | Gives what the last look found (nothing, not looked, before the first look). |
| `fn look() -> Found` (`tone`) | Looks now, from the bucket and the registered paths, and keeps the answer. |
| `struct Closed` (`tone`) | What a press of TONE OFF closes, or closed. |
| `fn tone_off(pressed: bool)` (`tone`) | TONE OFF: closes what the last look marked, looks one time more and closes what is new, then looks again so that the reply is true. |
| `fn status() -> Value` (`tone`) | Gives the reply of GET /api/faders/tone, for the TONE OFF key: `on_console` (a press would change something, or something is left), the channels and sub-groups … |
| `fn on_console(closed: &Closed) -> bool` (`tone`) | Tells if a press would change something, or something is left. |
| `fn start()` (`tone`) | Starts the thread `faders-tone`: a look once a second, and at once (within 0.1 s) after a change of a source or an insert (`REVISION`). |
| `const TRACKS: usize = 32` | The number of track busses: TRACK 1 … 32. |
| `const TRACK_FLOW: &str = "wbs-faders-track"` | The flow that carries all the tracks, one channel each. |
| `struct TrackSet(u128)` | A set of tracks. |
| `fn has(self, track_index: usize) -> bool` (`TrackSet`) | Tells if track `track_index` (from 0) is in the set. |
| `fn put(&mut self, track_index: usize, on: bool)` (`TrackSet`) | Puts track `track_index` (from 0) in the set, or takes it out. |
| `fn numbers(self) -> Vec<usize>` (`TrackSet`) | Gives the tracks of the set by number, from 1. |
| `struct TrackSend` | The track assigns of one channel, and the gain of each track now (ramped). |
| `fn targets(&self, post_gain: f64, pan: f64) -> [f64; TRACKS]` (`TrackSend`) | Gives the gain that each track takes of a channel with the gain `post_gain` after its fader and the PAN `pan`. |
| `struct Auxiliary` (`types`) | One auxiliary send of a strip or a sub-group. |
| `struct FaderChannel` (`types`) | One M470F channel. |
| `struct Group` (`types`) | One M473 sub-group: a flow of any width, its level and ON onto M1 / M2 (folded to stereo) and the four auxiliary sends. |
| `struct AuxiliaryMaster` (`types`) | An auxiliary master (M479). |
| `struct Bus` (`types`) | One transmitter of the bucket and its levels. |
| `struct Buses` (`types`) | The three transmitters of the bucket. |
| `enum OutBus` (`types`) | The bus of a summing output. |
| `struct SumOut` (`types`) | A summing output that the bucket made on demand (wbs-faders-s&lt;n>, wbs-faders-a&lt;n>). |
| `struct Gca` (`types`) | A GCA master (M470G): one fader over every strip assigned to it. |
| `struct Faders` (`types`) | The GET /api/faders reply. |
| `struct Track` (`types`) | One track bus (multitrack out). |
| `struct TrackFeed` (`types`) | One direct track feed: a flow at unity gain onto tracks. |
| `enum SubsSet` (`body`) | The SUB assigns of a strip in a POST. |
| `struct ListenPointSet` (`body`) | The choice of the place that PFL (pre-fader listen) takes: `pfl_point`. |
| `struct SoloModeSet` (`body`) | The mode of SOLO for the console: `solo_in_place`. |
| `struct ListenClearSet` (`body`) | SOLO CLEAR: `listen_clear`. |
| `struct ToneOffSet` (`body`) | TONE OFF: `tone_off`. |
| `struct ChannelSet` (`body`) | A change to one M470F strip: `ch` and the keys that change. |
| `struct ChannelAuxiliarySet` (`body`) | A change to one auxiliary send of a strip: `ch`, `aux` and the keys that change. |
| `struct GroupSet` (`body`) | A change to one M473 sub-group: `group` and the keys that change. |
| `struct GroupAuxiliarySet` (`body`) | A change to one auxiliary send of a sub-group: `group`, `aux` and the keys that change. |
| `struct AuxiliaryMasterSet` (`body`) | A change to one auxiliary master (M479): `aux_master` 1 … 8 and the keys that change. |
| `struct GcaSet` (`body`) | A change to one GCA master (M470G): `gca` 1 … 8 and the keys that change. |
| `struct TrackOutputSet` (`body`) | A change to the output of one track: `track` 1 … 32. |
| `struct TrackFeedSet` (`body`) | A change to one direct track feed: `feed` 1 … 8. |
| `enum FadersPost` (`body`) | The POST /api/faders body: one strip, one send of a strip, one sub-group, one send of a sub-group or one auxiliary master. |
| `fn parse(body: &Map<String, Value>) -> Result<FadersPost, String>` (`body`) | Reads a POST /api/faders body into its typed form, with the errors that `post` gives. |
| `fn applied(&self, mut current: [bool; SUBS]) -> [bool; SUBS]` (`body`, `SubsSet`) | Gives the SUB assigns `cur` with this change. |
| `const SOLO_IN_PLACE_AT_START: bool = false` | The mode of SOLO on a console that nobody set: false, SOLO only feeds the monitor; true, solo in place. |
| `const STRIPS: usize = 128` | The number of channels of the console: 1 … 24 are the placement's, 25 … 128 are the user's own (not placed). |
| `const WIDE: usize = 48` | The console's width before 2026-12-13 (48). |
| `const PLACED: usize = 24` | The number of channels that a placement fills. |
| `const FADER_RANGE: [f64; 2] = [-80.0, 15.0]` | The fader range as gain, decibels: off at the bottom, +15 at the top. |
| `const AUXILIARY_RANGE: [f64; 2] = [-60.0, 10.0]` | The range of an AUXILIARY send and an AUXILIARY master, decibels (the bottom is off). |
| `const AUXILIARIES: usize = 8` | The AUXILIARY buses: eight, each with its M479 master. |
| `const SENSITIVITY_RANGE: [f64; 2] = [-20.0, 20.0]` | The SENSITIVITY range, decibels. |
| `const INSERTS: [&str; 2] = ["filt", "comp"]` | The keys of the two inserts, in the order of the signal. |
| `const OUTPUTS: [(&str, &str, usize); 3] =` | The three transmitters: flow id, label, channels. |
| `const SUBS: usize = 8` | The number of SUB buses (SUB 1 … 8). |
| `const GROUP_CONTROL_AMPLIFIERS: usize = 8` | The number of GCA masters (M470G). |
| `struct AuxiliarySend` | One AUXILIARY send of a strip or a sub-group: its level, PRE-FADER (before the fader) and ON. |
| `fn live(&self) -> bool` (`AuxiliarySend`) | Tells if the send reaches its AUXILIARY bus (`send_live`). |
| `struct Strip` | The settings and the meter of one strip (one M470F channel). |
| `fn new() -> Strip` (`Strip`) | Makes a strip with the defaults: no flow, 0 decibels, pan centre, CHANNEL ON, M1 and M2, EQUALISER in, COMPRESSOR out. |
| `fn post(&self) -> f64` (`Strip`) | Gives the gain after the fader: the fader × CHANNEL ON. |
| `fn coefficients(&self) -> [f64; COEFFICIENT_COUNT]` (`Strip`) | Gives the coefficient of each bus when no strip is soloed. |
| `fn coefficients_with(&self, any_solo: bool) -> [f64; COEFFICIENT_COUNT]` (`Strip`) | Gives the coefficient of each bus: [0, 1] master L / R from the left / right shares, [2 … 9] sub 1 … 8, [10 … 17] auxiliary 1 … 8 (from the mono sum). |
| `fn coefficients_with_amplifier(&self, any_solo: bool, amplifier_gain: f64) -> [f64; COEFFICIENT_COUNT]` (`Strip`) | The same as `coefficients_with`, with the gain `amplifier_gain` of the strip's GCA master on the fader: MASTER, SUB and the post-fader sends follow it; the … |
| `fn coefficients_with_rules(&self, any_solo: bool, amplifier_gain: f64, rules: &[BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT]` (`Strip`) | The same as `coefficients_with_amplifier`, with the PRE rule of each AUXILIARY master (before_fader_rule.rs): a PRE-FADER send is × CHANNEL ON, and by its rule … |
| `const GROUPS: usize = 8` | The number of sub-groups (M473): eight summing points. |
| `struct Group` | The settings and the meter of one sub-group (one M473). |
| `fn new() -> Group` (`Group`) | Makes a sub-group with the defaults: no flow, 0 decibels, ON, M1 and M2, EQUALISER and COMPRESSOR in. |
| `fn post(&self) -> f64` (`Group`) | Gives the gain after the level: the level × ON. |
| `fn coefficients(&self) -> [f64; COEFFICIENT_COUNT]` (`Group`) | Gives the coefficient of each bus: the masters from the left / right of the fold at the level (no pan), the auxes from its mono sum. |
| `fn coefficients_with_rules(&self, rules: &[BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT]` (`Group`) | The same as `coefficients`, with the PRE rule of each AUXILIARY master (before_fader_rule.rs); the level of the group is its fader. |
| `struct AuxiliaryMaster` | An AUXILIARY master (M479): its level, ON and the PRE rule of the sends into its bus. |
| `fn gain(&self) -> f64` (`AuxiliaryMaster`) | Gives the gain of the AUXILIARY master: the level × ON. |
| `struct GroupControlAmplifier` | A GCA master (M470G): its level and ON, a gain on the fader of each strip assigned to it. |
| `fn gain(&self) -> f64` (`GroupControlAmplifier`) | Gives the gain of the GCA: the level × ON (−80 decibels is off). |
| `fn status() -> Value` | Gives the GET /api/faders reply: the channels, the groups, the AUXILIARY masters, the buses, the summing outputs and the error. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the devices of the bucket (GET /api/plugins): the 128 M470F channels, the eight M473 sub-groups, then the buses MASTER, PFL, AFL, SUB 1 … 8, AUXILIARY 1 … |
| `fn post(body: &Map<String, Value>) -> Result<Value, String>` | Applies POST /api/faders: one sub-group (`group`), one AUXILIARY master (`aux_master`), or one strip (`ch`) or one of its AUXILIARY sends (`ch` + `aux`). |
| `fn start()` | Starts the bucket: it restores the saved settings, starts the worker thread, and wires the saved inserts again. |

</details>

### Face

<details>
<summary>175 exports</summary>

| Export | File | What it is |
|---|---|---|
| `const faderCapPosition` | [web/M470F.ts](web/M470F.ts) | Gives the position of the cap for a level (faders.ts faderPos). |
| `const auxiliarySilk` | [web/M470F.ts](web/M470F.ts) | The silk round an auxiliary level knob: the halo, an arc from the bottom stop to the top one, eleven lines out from it (longer at the ends and the middle). |
| `const auxiliaryPage` | [web/M470F.ts](web/M470F.ts) | The auxiliary page the M470R strips show: 0 (A1-A4) or 1 (A5-A8), kept. |
| `setAuxiliaryPage(page)` | [web/M470F.ts](web/M470F.ts) | Shows auxiliary page `page` on every strip. |
| `const SENSITIVITY_TURNS` | [web/M470F.ts](web/M470F.ts) | The turns of the SENS pot, end to end. |
| `const sensitivityRotation` | [web/M470F.ts](web/M470F.ts) | Gives the knob angle of a SENS in decibels: five whole turns from the bottom stop, its pointer at the top at both ends. |
| `const auxiliaryRotation` | [web/M470F.ts](web/M470F.ts) | Gives the knob angle of an auxiliary level in decibels, −135° … +135°. |
| `const sendPosition` | [web/M470F.ts](web/M470F.ts) | Gives the place −1 … +1 of a send's knob. |
| `sendOfPosition(position)` | [web/M470F.ts](web/M470F.ts) | Gives what a place of the knob writes. |
| `const sendTap` | [web/M470F.ts](web/M470F.ts) | Gives the tap a place of the knob shows. |
| `const cutRule` | [web/M470F.ts](web/M470F.ts) | Gives the PRE rule that cuts send `sendIndex` of `owner` now, or undefined. |
| `const sendRotation` | [web/M470F.ts](web/M470F.ts) | Gives the knob angle: 6 o'clock at OFF, the pointer to the left for PRE and to the right for POST. |
| `const BEFORE_FADER_RULES` | [web/M470F.ts](web/M470F.ts) | The words of each PRE rule of an auxiliary master (M479): on its window, and in full for the tooltip and the spoken name. |
| `sendIsCut(send, owner, master)` | [web/M470F.ts](web/M470F.ts) | Tells if the PRE rule of the auxiliary master cuts PRE-FADER send `send` of `owner` (a channel or a sub-group) now (XTM #433). |
| `sendKnob(send, sendIndex, online, cutBy?)` | [web/M470F.ts](web/M470F.ts) | Gives the knob of one auxiliary send with its push switch. |
| `paintSendKnob(slider, held)` | [web/M470F.ts](web/M470F.ts) | Draws a send knob at its slider's place while it turns (the bucket is built again when the hand lets go), and gives that place. |
| `const FADER_SCALE` | [web/M470F.ts](web/M470F.ts) | Gives the scale of the fader (its marks). |
| `const NO_TAP_WHY` | [web/M470F.ts](web/M470F.ts) | Why a mixing key does nothing without the TAP (its title, so its description; the source picker says the same). |
| `const heldWords` | [web/M470F.ts](web/M470F.ts) | Gives why the fader of a held strip does not move: "GCA (Group Control Amplifier) 1 GUESTS is off. |
| `const M460_FIRST_CHANNEL` | [web/M470F.ts](web/M470F.ts) | From this channel on, the ROUTE page has the assign keys of the M460. |
| `faderModuleHtml(channelNumber, route, pinned)` | [web/M470F.ts](web/M470F.ts) | Gives the HTML (HyperText Markup Language) of the module of channel n: the M470F (FADER page) or, with `route`, the M470R (ROUTE page). |
| `const channelIdentifier` | [web/automation-keys.ts](web/automation-keys.ts) | The identifiers of the editor's tracks (AudioAutomation.WBSps.ca/web/sources/console.ts). |
| `const groupIdentifier` | [web/automation-keys.ts](web/automation-keys.ts) | – |
| `automationKeys(identifier)` | [web/automation-keys.ts](web/automation-keys.ts) | – |
| `chooseAutomation(button)` | [web/automation-keys.ts](web/automation-keys.ts) | A press of one of the keys. |
| `openAuxiliaryPan(channel, auxiliary)` | [web/aux-pan.ts](web/aux-pan.ts) | Opens the panel of send `auxiliary` (1 … 8) of channel `channel`. |
| `const AUXILIARY_PICK_KEY` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | The sessionStorage key of the pick: {"auxiliary": 3}. |
| `const AUXILIARY_PICKED_EVENT` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | The window event after the pick changed. |
| `const AUXILIARY_SENDS_EVENT` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | The window event that asks the switcher for the auxiliary sends bucket: { from?, bank?, auxiliary?, anchor? }. |
| `const AUXILIARY_BUSES` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | The auxiliary buses of the console. |
| `auxiliaryOf(stored, count)` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | Gives a whole auxiliary number 1 … `count` from a stored value, else 1. |
| `pickedAuxiliary(count)` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | Gives the auxiliary bus this window shows on its send faders: 1 at the start, and 1 where `count` sends do not reach the kept one. |
| `pickAuxiliary(auxiliary)` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | Picks the auxiliary bus of this window, keeps it for a reload, and tells the bucket. |
| `wireAuxiliaryOpen()` | [web/auxiliary-pick.ts](web/auxiliary-pick.ts) | Wires the printed auxiliary numbers (`data-auxiliary-open`: the `A3` of an M470R, the `auxiliary 3` of an M479): a touch, or Enter on it, asks the switcher for … |
| `const sendCount` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | Gives how many auxiliary sends the strips of this Audio Tap have: eight, or four on an older one. |
| `const shownAuxiliary` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | Gives the auxiliary bus that the bucket shows now: the pick of this window, or 1 where this Audio Tap does not have it. |
| `sendBlocked(channel, auxiliary)` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | Gives why a send that is on does not reach its bus, or '': the channel is off, or the send is after the fader and the fader is shut. |
| `sendStripHtml(channelNumber, auxiliary)` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | Gives the HTML (HyperText Markup Language) of the M470S of a channel: the screen of the auxiliary bus, SEND and PRE, the send fader, and the channel's tape. |
| `sendBusModuleHtml(bank, auxiliary)` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | Gives the HTML of the M479S of the row that starts at bank `bank`: the keys auxiliary 1-8 with their tape names, then ON, the level and the meter of the master … |
| `class AuxiliarySendsView` | [web/auxiliary-sends.ts](web/auxiliary-sends.ts) | The auxiliary sends bucket. |
| `openBeforeFaderRule(masterNumber, changed)` | [web/before-fader-rule.ts](web/before-fader-rule.ts) | Opens the panel of auxiliary master `masterNumber` (1 … 8). |
| `const groupEqualiserId` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the equaliser id of sub-group `groupNumber`. |
| `const groupCompressorId` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the compressor id of sub-group `g`. |
| `const consoleEqualiserFaces` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the faces of the CONSOLE equaliser buckets: sixteen banks of eight EQs, `per` banks a row (a wide bucket), each row's EQs then its CHANNELS module beside … |
| `const CONSOLE_EQUALISER_FACES` | [web/console-inserts.ts](web/console-inserts.ts) | The faces of the CONSOLE equaliser buckets at one bank a row (a strip turned to its equaliser takes its face from here). |
| `const SUMMING_EFFECTS_FACES` | [web/console-inserts.ts](web/console-inserts.ts) | The faces of the SUMMING effects bucket: for each sub-group, four modules in signal order: M462B equaliser, M466 compressor, M466M meter, then its M473 bus. |
| `class ConsoleEqualiserView` | [web/console-inserts.ts](web/console-inserts.ts) | The CONSOLE equaliser view. |
| `class SummingEffectsView` | [web/console-inserts.ts](web/console-inserts.ts) | The SUMMING effects view. |
| `const CHANNELS` | [web/faders.ts](web/faders.ts) | The number of channels: 128, sixteen banks of eight. |
| `const PLACED` | [web/faders.ts](web/faders.ts) | The number of channels that a placement fills (25 … 128 are the user's own). |
| `const GROUPS` | [web/faders.ts](web/faders.ts) | The number of M473 sub-groups. |
| `const SUBS` | [web/faders.ts](web/faders.ts) | The number of SUB buses, SUB 1-8. |
| `const SENSITIVITY_MINIMUM` | [web/faders.ts](web/faders.ts) | The range of SENSITIVITY, the input trim: ±20 decibels. |
| `const equaliserId` | [web/faders.ts](web/faders.ts) | Gives the equaliser module of channel n, between the router and the fader: M462B.11 … .18 for channel 1-8, M462A.11 … .18 for 9-16, M462.11 … .18 for 17-24 … |
| `const compressorId` | [web/faders.ts](web/faders.ts) | Gives the COMPRESSOR module of channel n: M466, M466.2 … .24, then M466.51 … .74 for 25-48 (.31 … .48 are the sub-groups' and the INTERCOM's), M466.149 … .228 for 49-128. |
| `const FADER_OFF` | [web/faders.ts](web/faders.ts) | The ranges of the fader and the auxiliary sends, decibels. |
| `const FADER_TAPER` | [web/faders.ts](web/faders.ts) | The taper of the P&G fader: 0 at the top, then the attenuation 5 10 15 20 30 40 50 60 70, down to ∞ (off, FADER_OFF). |
| `const faderMark` | [web/faders.ts](web/faders.ts) | Gives the level as the scale of the fader reads it: 0 at the top, −15 at unity. |
| `faderPosition(decibels)` | [web/faders.ts](web/faders.ts) | Gives the position of the cap for a level in decibels: 0 bottom … 1 top. |
| `faderDecibels(position)` | [web/faders.ts](web/faders.ts) | Gives the level in decibels for a position of the cap, to 0.5 decibels (the bottom is off). |
| `const OWN` | [web/faders.ts](web/faders.ts) | The transmitters of the bucket. |
| `const faders` | [web/faders.ts](web/faders.ts) | The one client of the console. |
| `const GROUP_CONTROL_AMPLIFIERS` | [web/gca.ts](web/gca.ts) | The number of GCA masters (the TAP's group control amplifiers). |
| `m470gHtml(amplifierNumber)` | [web/gca.ts](web/gca.ts) | Gives the HTML (HyperText Markup Language) of the M470G of GCA n. |
| `class GcaView` | [web/gca.ts](web/gca.ts) | The GCA bucket view. |
| `const gcaNames` | [web/group-names.ts](web/group-names.ts) | The names of the group control amplifiers on their tapes, kept in this browser (in the .WBS too). |
| `const gcaName` | [web/group-names.ts](web/group-names.ts) | Gives the name of GCA `n`: its tape, or GCA n. |
| `const gcaSpoken` | [web/group-names.ts](web/group-names.ts) | Gives the full name of GCA `n` for a sentence: "GCA 1 GUESTS" with a tape, else "GCA 1". |
| `const GROUP_SHUT_DECIBELS` | [web/group-state.ts](web/group-state.ts) | At or below this level a group is shut: the last printed mark of the fader, 70 (−55 decibels of gain). |
| `const GROUP_TOP_DECIBELS` | [web/group-state.ts](web/group-state.ts) | The top of a fader, decibels: the same as FADER_MAXIMUM of faders.ts (kept here so that this file imports no page code). |
| `const GROUP_OFF_DECIBELS` | [web/group-state.ts](web/group-state.ts) | The bottom of a fader, decibels: off, the same as FADER_OFF of faders.ts. |
| `groupIsShut(master)` | [web/group-state.ts](web/group-state.ts) | Says whether a group is shut: its ON is off, or its level is at or below GROUP_SHUT_DECIBELS. |
| `groupSum(channel, master)` | [web/group-state.ts](web/group-state.ts) | Gives the sum of the strip's fader and its master, decibels, as the Tap has them (not the level of the map). |
| `groupMark(channel, master)` | [web/group-state.ts](web/group-state.ts) | Gives the sign of a strip. |
| `groupMarkWords(channel, master, groupName)` | [web/group-state.ts](web/group-state.ts) | Gives the words of a sign, with the numbers, for the title of the key that carries it: "On GCA 1 GUESTS: +27 decibels, 12 decibels above the top" (the face … |
| `class FadersView` | [web/index.ts](web/index.ts) | The FADERS or FADER ROUTE bucket view. |
| `const MICROPHONE_KEYS` | [web/input-in-use.ts](web/input-in-use.ts) | The storage key of the microphones picked on each input, by the number of the strip (mic-panel.ts). |
| `const inputInUse` | [web/input-in-use.ts](web/input-in-use.ts) | Gives the input that the strip hears now. |
| `const onPlayback` | [web/input-in-use.ts](web/input-in-use.ts) | Tells if the strip is on playback: it plays the recording, not an input. |
| `const flowInUse` | [web/input-in-use.ts](web/input-in-use.ts) | Gives the flow that the strip hears now ('' for none): the playback flow, else the flow of the input in use. |
| `const labelInUse` | [web/input-in-use.ts](web/input-in-use.ts) | Gives the name of the flow that the strip hears now ('' for none): PLAYBACK for a strip on playback. |
| `microphoneStrips(first, second)` | [web/input-in-use.ts](web/input-in-use.ts) | Gives the strips with a microphone picked on each input, from the two stored texts (null: nothing stored). |
| `const hearsMicrophone` | [web/input-in-use.ts](web/input-in-use.ts) | Tells if the input that the strip hears now has a microphone picked. |
| `linkedTrims(trims, input, value, linked, limits)` | [web/input-in-use.ts](web/input-in-use.ts) | Gives the two trims after input `input` moves to `value`: with LINK, the other trim moves by the same step, and both stop when either reaches an end of … |
| `insertKey(owner, destination)` | [web/insert-return.ts](web/insert-return.ts) | Gives the INSERT key: lit when in. |
| `insertReturnSelect(kind, returnNumber, owner)` | [web/insert-return.ts](web/insert-return.ts) | Gives the INSERT RETURN in the bottom screw of the module, as the receivers of the insert buckets (src/modules/insert-bucket.ts receiverScrew). - A click on … |
| `const CHANNEL_POINTS` | [web/insert-return.ts](web/insert-return.ts) | The three INSERT points of a channel, in the order of the signal. |
| `channelInsertKeys(channel)` | [web/insert-return.ts](web/insert-return.ts) | Gives the three INSERT keys of a channel, one under the other in the order of the signal, each lit when in. |
| `channelInsertReturns(channel)` | [web/insert-return.ts](web/insert-return.ts) | Gives the three INSERT returns of a channel in the bottom screw of its module, in the order of the signal. |
| `shellOf(model)` | [web/lazy-banks.ts](web/lazy-banks.ts) | Gives the empty panel of a module: its own opening tag (classes, data-mf-mod, the bucket break, the label), no inside. |
| `banksNowShown(element, shells, drawn, owed)` | [web/lazy-banks.ts](web/lazy-banks.ts) | Adds to `drawn` the banks whose empty panels are now on the shown tab, and says whether the bucket must be built again. |
| `listenKey(channelNumber, keyName, redraw)` | [web/listen-keys.ts](web/listen-keys.ts) | Gives the held key of listen key `keyName` on channel `channelNumber`, or null when the key can do nothing: no TAP, or a TAP without the bus of that key. |
| `listenKeyAt(target, redraw)` | [web/listen-keys.ts](web/listen-keys.ts) | Gives the held key of the strip key under `target` (`data-mf-key` inside `data-mf-mod`), or null. |
| `sourceName(flow, label)` | [web/lost-source.ts](web/lost-source.ts) | Gives the name of flow `flow`: `label` (the last one that the TAP knew), else its name in the list, else ''. |
| `const sourceGone` | [web/lost-source.ts](web/lost-source.ts) | Tells if the list of flows is here and `flow` is not in it. |
| `lostSource(flow, label, columns)` | [web/lost-source.ts](web/lost-source.ts) | Gives the option of a picked flow that the list does not have, and the tooltip of the selector ('' and '' when the list has it). |
| `loadMicrophones(then)` | [web/mic-panel.ts](web/mic-panel.ts) | Gets the catalogue once, and calls `then` when it is in. |
| `setMicrophone(channelNumber, chosen, input)` | [web/mic-panel.ts](web/mic-panel.ts) | Sets the microphone of channel n from another place (the channel editor of the placement, src/modules/venue/editor.ts). |
| `const chosenOf` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the microphone of channel n (maker, model, pattern), also before the catalogue is in. |
| `const microphoneCatalogue` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the whole catalogue after loadMicrophones ([] before). |
| `const anyMicrophone` | [web/mic-panel.ts](web/mic-panel.ts) | Tells if a channel has a microphone. |
| `microphoneOf(channelNumber, input)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the microphone of channel n from the catalogue, with its pattern (cardioid or the first one by default), or null. |
| `const patternName` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the screen name of a polar pattern. |
| `microphoneTape(channelNumber, input)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives a sketch of the microphone of the channel in ballpoint on its scribble strip: its body and its pattern, small, at the right of the tape. |
| `microphoneExtra(channelNumber, inputShown)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives what the M470R of channel n adds to its circuit board: the drawing of the microphone on CIRCUIT, its rings on SETTINGS. |
| `rowsOfEight(text)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives a name on the two rows of eight of a screen: whole words where they fit, a longer word with a hyphen (CONDENSER → CONDEN- / SER, SENNHEISER → SENNHEI- / SER). |
| `paintMicrophonePanel(element, channelNumber, input)` | [web/mic-panel.ts](web/mic-panel.ts) | Paints the screens with the microphone of the channel. |
| `microphoneClick(clickEvent, channelNumber, redraw, input)` | [web/mic-panel.ts](web/mic-panel.ts) | Handles a click on the microphone boards: a ring step or the list of a screen. |
| `const nameChannelControls` | [web/parameter-names.ts](web/parameter-names.ts) | Names the controls of the M470F, M470R or M460 strip of a channel. |
| `const nameGroupControls` | [web/parameter-names.ts](web/parameter-names.ts) | Names the controls of the M473 of a sub-group: its level, ON, the masters and INSERT. |
| `const nameMasterControls` | [web/parameter-names.ts](web/parameter-names.ts) | Names the level knob and ON of the auxiliary masters in a markup (`am3`: master 3). |
| `const nameSendControls` | [web/parameter-names.ts](web/parameter-names.ts) | Names the controls of the M470S of a channel: the send fader, SEND and PRE of one auxiliary bus. |
| `const PIN_MENU_EVENT` | [web/pin-menu.ts](web/pin-menu.ts) | The event a PIN key sends: its key, the first bank of its module and the banks the module shows. |
| `pinChoices(bank, per)` | [web/pin-menu.ts](web/pin-menu.ts) | Gives the lines of the list: the pinned strips first (a touch lets go), then the channels of the bank or banks. |
| `const pinnedHere` | [web/pinned-strips.ts](web/pinned-strips.ts) | Gives the pinned channels that this console has, in the order they were pinned. |
| `pinnedStripsHtml(channels)` | [web/pinned-strips.ts](web/pinned-strips.ts) | Gives the modules of the PINS bucket: one M470F for each pinned channel, with the pinned foot keys. |
| `class PinnedStripsView` | [web/pinned-strips.ts](web/pinned-strips.ts) | The PINS bucket view. |
| `const placedLive` | [web/placed.ts](web/placed.ts) | Gives the live placement if channel n is one of its channels (25 … 48 are the user's own, never placed). |
| `const placed` | [web/placed.ts](web/placed.ts) | Gives the placement if channel n is one of its channels. |
| `positionOf(channelNumber)` | [web/placed.ts](web/placed.ts) | The position of the placement that channel n is, or 0 for none. |
| `const movingAtTap` | [web/placed.ts](web/placed.ts) | True while the channel is being moved at the Tap. |
| `followTap(channel)` | [web/placed.ts](web/placed.ts) | Follows a channel's fader, PAN, PUSH and PICK at the Tap (automation playback, a snapshot recall, a control protocol, another window). |
| `levelOf(channel)` | [web/placed.ts](web/placed.ts) | Gives the level of the channel as the fader shows it: the level of position n of the placement (−60 off … +10, the top of the fader is +15), else the level of … |
| `panOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PAN from position n of the placement (its x), else the PAN of the channel. |
| `pullOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PICK from position n of the placement (its height, the 3D STAGE), else the PICK of the channel. |
| `pushOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PUSH from position n of the placement (its depth, closer … away as −1 … +1), else the PUSH of the channel. |
| `const depthOf` | [web/placed.ts](web/placed.ts) | Gives the depth on the placement for a PUSH (−1 closer … +1 away). |
| `const channelName` | [web/placed.ts](web/placed.ts) | Gives the name of channel n: the name of position n of the placement, else channel n. |
| `const PAIR_EQUALISER_EVENT` | [web/rack-pair.ts](web/rack-pair.ts) | The event that asks the router bucket to turn one strip to its equaliser, or back. |
| `paired(element, rack)` | [web/rack-pair.ts](web/rack-pair.ts) | True when the bucket of stage `element` shows together with its other half. |
| `routingExtra(channelNumber)` | [web/routing-circuit.ts](web/routing-circuit.ts) | Gives what a strip adds to its circuit board: its routing on CIRCUIT and its tracks on SETTINGS. |
| `withMicrophone(routing, microphone, asked, taken)` | [web/routing-circuit.ts](web/routing-circuit.ts) | Gives the board of a route face, which has a microphone too: the routing, or the microphone when TRANSDUCER opened it. |
| `secondInputExtra(channelNumber)` | [web/second-input-board.ts](web/second-input-board.ts) | Gives what the second input of channel `channelNumber` adds to the board of its strip: INPUT 2 on SETTINGS. |
| `withParts(base, more)` | [web/second-input-board.ts](web/second-input-board.ts) | Gives the board of a strip with the parts of `more` before its own: both draw, both listen, both paint. |
| `const hasSecondInput` | [web/second-input.ts](web/second-input.ts) | Tells if the TAP of this channel has the second input. |
| `const shownInput` | [web/second-input.ts](web/second-input.ts) | Gives the input that is heard, which the key names: 2 when it is picked, or when the strip fell back to it. |
| `const shownFlow` | [web/second-input.ts](web/second-input.ts) | Gives the flow that the source window stands for: the playback flow of a strip on playback, else the flow of the input that the key names. |
| `const shownLabel` | [web/second-input.ts](web/second-input.ts) | Gives the last known name and the SENSITIVITY of the input that the key names. |
| `const shownSensitivity` | [web/second-input.ts](web/second-input.ts) | – |
| `const fellBack` | [web/second-input.ts](web/second-input.ts) | Tells if the strip fell back to input 2: input 1 is picked, and input 2 is heard. |
| `inputKey(channel)` | [web/second-input.ts](web/second-input.ts) | Gives the key IN 1 / IN 2 of a strip ('' with a TAP from before the second input, and '' before a TAP answers: the channel has no `second` then, so the launch … |
| `pressInputKey(channelNumber, openBoard)` | [web/second-input.ts](web/second-input.ts) | Handles a press of the key of channel `channelNumber`: picks the other input, or opens the board when input 2 has no source (`openBoard`). |
| `setShownSource(channelNumber, flow)` | [web/second-input.ts](web/second-input.ts) | Sets the source of the input that the key of the channel names. |
| `setSensitivity(channelNumber, value, input?)` | [web/second-input.ts](web/second-input.ts) | Sets the SENSITIVITY of input `input` of a channel (the input that its key names when none is given), with LINK. |
| `taperPosition(taper, decibels)` | [web/send-taper.ts](web/send-taper.ts) | Gives the place of the cap for a level on a taper: 0 bottom … 1 top. |
| `taperDecibels(taper, position)` | [web/send-taper.ts](web/send-taper.ts) | Gives the level for a place of the cap on a taper, to 0.5 decibels. |
| `const SEND_OFF` | [web/send-taper.ts](web/send-taper.ts) | The range of a send, decibels: the same as AUXILIARY_OFF and AUXILIARY_MAXIMUM of faders.ts (kept here so that this file imports no page code). |
| `const SEND_TAPER` | [web/send-taper.ts](web/send-taper.ts) | The taper of a send fader: +10 at the top, 0 three quarters up, then closer marks down to off at the bottom. |
| `const SEND_MARKS` | [web/send-taper.ts](web/send-taper.ts) | The marks printed beside a send fader: true decibels, and off at the bottom. |
| `sendFaderPosition(decibels)` | [web/send-taper.ts](web/send-taper.ts) | Gives the place of the cap of a send fader for a level: 0 bottom (off) … 1 top (+10). |
| `sendFaderDecibels(position)` | [web/send-taper.ts](web/send-taper.ts) | Gives the level of a send for a place of its cap, to 0.5 decibels. |
| `const sendFeeds` | [web/send-taper.ts](web/send-taper.ts) | Says whether a send feeds its bus: it is ON and above off. |
| `const sendCapPosition` | [web/send-taper.ts](web/send-taper.ts) | Gives where the cap of a send stands: at its level while it feeds, at the bottom while it is off or at off. |
| `sendOfCap(position, send)` | [web/send-taper.ts](web/send-taper.ts) | Gives what a move of a send's cap writes. |
| `const sendMark` | [web/send-taper.ts](web/send-taper.ts) | Gives a send level as its scale reads it: "+4.5 decibels", "0 decibels", "−12 decibels", "OFF". |
| `const decibelsText` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a level as text: OFF at or below `off`, else ±n.n decibels. |
| `const key` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a square lamp key. |
| `const winkKey` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a wink key with its name on the lens, in place of a lamp key: Insert, microphone, ON and PRE / PST of each auxiliary. |
| `const wink` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a wink key (as the INPUT SELECTOR keys of the XTM-4): dark behind its shutter, open and green with its name when on. |
| `const winkRow` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a row of two wink keys with their printed names on the left and the right. |
| `const stripBars` | [web/strip-meter.ts](web/strip-meter.ts) | Gives the slots of the bars, one for each channel (`cls`: the classes of the host). |
| `const stripVu` | [web/strip-meter.ts](web/strip-meter.ts) | Gives the vertical VU. |
| `const toneOf` | [web/strip-meter.ts](web/strip-meter.ts) | Gives the tone of a channel or a sub-group of the TAP's answer, null for none. |
| `class StripMeters` | [web/strip-meter.ts](web/strip-meter.ts) | The meters of each strip below a root, after a render: `[data-strip-meter="<key>"]` holds `.strip-bars` and `.strip-vu`. |
| `const auxiliaryNames` | [web/summing.ts](web/summing.ts) | The auxiliary tapes of the M479. |
| `m473Html(groupNumber)` | [web/summing.ts](web/summing.ts) | Gives the HTML (HyperText Markup Language) of the M473 of sub-group n. |
| `auxiliaryMasterRow(masterNumber)` | [web/summing.ts](web/summing.ts) | Gives one row of an M479: the square meter, ON, the level knob, the printed name and the tape of auxiliary master `masterNumber`. |
| `m479Html(top)` | [web/summing.ts](web/summing.ts) | `top`: the highest auxiliary of the module, auxiliary top … top − 3 from the top down: two M479s hold the eight. |
| `class SummingView` | [web/summing.ts](web/summing.ts) | The SUMMING bucket view. |
| `const names` | [web/tape-stack.ts](web/tape-stack.ts) | The names of the channels on their tapes, kept in this browser (both FADERS buckets share them). |
| `const STACK_MAXIMUM` | [web/tape-stack.ts](web/tape-stack.ts) | The maximum number of tapes kept below the top tape. |
| `const tapeStack` | [web/tape-stack.ts](web/tape-stack.ts) | Gives the stack of old tapes of channel n. |
| `setTapeStack(channelNumber, stack)` | [web/tape-stack.ts](web/tape-stack.ts) | Sets the stack of old tapes of channel n (at most `STACK_MAXIMUM`; empty removes it). |
| `stackSource(channel)` | [web/tape-stack.ts](web/tape-stack.ts) | Records the source of channel `c` now. |
| `stackedTapes(channelNumber, name)` | [web/tape-stack.ts](web/tape-stack.ts) | Gives the strips of the old tapes on the left (the oldest at the far left), then the top tape and the microphone sketch. |

</details>

`data-*` handles (the code looks for them): `data-am-name`, `data-am-rule`, `data-am-vu`, `data-automation`, `data-auxiliary-open`, `data-ceq-ch`, `data-ceq-to`, `data-close`, `data-dm-ink`, `data-follow`, `data-gca`, `data-gca-key`, `data-gca-mod`, `data-gca-off`, `data-ir-face`, `data-ir-rx-screw`, `data-meter-ch`, `data-mf`, `data-mf-automation`, `data-mf-auxpage`, `data-mf-back`, `data-mf-back-flow`, `data-mf-bank`, `data-mf-ch`, `data-mf-eq`, `data-mf-eq-up`, `data-mf-insret`, `data-mf-key`, `data-mf-mod`, `data-mf-name`, `data-mf-returns`, `data-mf-send`, `data-mf-shell`, `data-mic-step`, `data-mic-val`, `data-mtape`, `data-pan`, `data-pan-says`, `data-rack-across`, `data-rack-to`, `data-rb-turn`, `data-rear`, `data-rule`, `data-sends`, `data-sends-auxiliary`, `data-sends-pick`, `data-sg-group`, `data-si`, `data-si-board`, `data-si-level`, `data-si-sens`, `data-step`, `data-stereo`, `data-strip-meter`, `data-tap`, `data-vu-w`, `data-wink-at`, `data-writing`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-cut`, `data-detents`, `data-dm-cols`, `data-dm-rows`, `data-dm-split`, `data-flow-pick`, `data-gca-name`, `data-group-held`, `data-group-mark`, `data-input`, `data-on`, `data-parameter`, `data-rack-break`, `data-rack-seen`, `data-replay`, `data-second`, `data-sends-master`, `data-sends-why`, `data-sg-name`, `data-state`, `data-title`, `data-turns`, `data-view-key`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-faders` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/SUB MODULE - Faders.WBSps.ca`. It builds there, and alone in a clone of this repository. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-faders = { path = "../../SUB MODULE - Faders.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
use wbs_faders::{fader_gain, pan_law, sensitivity_to_gain, Strip};

fn main() {
    // the laws of one strip
    let (left, right) = pan_law(0.0);
    let gain = sensitivity_to_gain(6.0) * fader_gain(-10.0);
    println!("SENS +6, fader -10, pan centre: left {:.3}, right {:.3}", gain * left, gain * right);
    // a strip with its defaults: the gain to each bus (master L R, SUB 1-8, auxiliary 1-4)
    let strip = Strip::new();
    println!("{:?}", strip.coefficients());
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-faders
cargo run -p wbs-faders --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-faders` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `SUB MODULE - Faders.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(fadersStageElement, () => import('../SUB MODULE - Faders.WBSps.ca/web'), (loaded, element) => new loaded.FadersView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

The laws of the mix are plain functions with no audio card and no network: the fader, SENS, PAN, the AUX level, the fold
of any width to stereo, and the sum onto the buses (`rust/src/mix.rs`). `Strip`, `Group`, `AuxMaster` and `Gca` hold the
settings of one module each. `Strip::coefs` gives the gain of a channel onto each bus. Use these for your own mixer.
`plug()` is for the Audio Tap: it adds the whole console with its API.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Faders.WBSps.ca
```
<!-- /made:test -->

## MIDI 2.0

MIDI (Musical Instrument Digital Interface) 2.0: see [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). The profile is a draft. It has the same parameters as the registry.

## Install and deploy

1. Put this repository in the two checkouts: `Faders.WBSps.ca/` in the XTM, and `modules/Faders.WBSps.ca/` in the Tap.
2. Build the Tap with `cargo build --release`.
3. Install the Tap on Linux with `bash linux/install.sh`, on macOS with `bash macos/install.sh`.
4. Build the XTM face with `npm install` and then `npm run build`.

## The channels

- Channels 1 … 128 are mono: the first channel of an MXL flow. Channel n is position n of the placement: its name,
  level, PAN, PUSH and PICK follow the map.
- Channels 25 … 128 are not placed (user, 2026-12-12: "channel 25-48 … not placed. just wild user specific usages").
- A channel costs nothing until a flow is assigned to it: the Tap wires its inserts and runs its DSP only while it has a
  flow.
- The signal path of a channel: SENSITIVITY → EQ → COMPRESSOR → INSERT → fader → the buses.
- The EQ of CH 1-8 is M462B.11 … .18, of 9-16 M462A.11 … .18, of 17-24 M462.11 … .18. CH 25-48 use the same models at
  .51 … .58. The COMPRESSOR of CH n is M466.n (CH 25-48: M466.51 … .74).
- CH 49-128 use copy 100 + n of both, and the EQ model goes round by bank: M462B.149, M462A.157, M462.165 and on.
- SOLO has one mode for the console, set on the circuit board of the Cue/HP monitor module. MONITOR ONLY (the start):
  SOLO feeds the AFL bus, and MASTER and SUB do not change. SOLO IN PLACE: MASTER and SUB carry only the soloed and the
  SOLO SAFE strips. The AUX sends do not change.
- PFL and AFL are two busses (`wbs-faders-pfl`, `wbs-faders-afl`). The monitor controller plays the one that is asked
  for in place of its source. PFL takes each strip at one place for the whole console: INPUT, PRE EQ, POST EQ or PRE
  FADER (the start). No programme output changes. PFL and AFL are not saved.

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The state of the rack (strips, sub-groups, AUX masters), `GET`/`POST /api/faders`, the devices list and the start |
| `rust/src/names.rs` | The names of the insert modules and of the send and return flows |
| `rust/src/mix.rs` | The gain laws, the pan law, the fold to stereo and the sum onto the buses |
| `rust/src/inserts.rs` | The wiring of the inserts to the FILTERS and COMPRESSOR racks (over `/api/racks`) and to the ROUTER |
| `rust/src/worker.rs` | The worker thread: it reads the inputs and the returns, mixes, and writes the buses |
| `rust/src/clerk.rs` | The work around the inputs on the opener thread: the names, the error text, the save, and the summing outputs that come and go |
| `rust/src/store.rs` | The settings in `faders.json`, with the loads of older files |
| `rust/src/on_air.rs` | "On air" for each channel, each group and the console, from the gains of the mix; the thread `faders-on-air` sets the tallies |
| `rust/src/tone.rs` | Line-up tone: the thread `faders-tone` finds the marked flows upstream of each channel and group; TONE OFF closes them |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route, the signal path and the parameters |
| `rust/build.rs` | Writes the endpoint catalogue of the plugin |
| `web/index.ts` | The FADERS and FADER ROUTE racks: the draw, the clicks, the drags and the paint |
| `web/M470F.ts` | The M470F / M470R module and its two pages |
| `web/strip-keys.ts` | The keys (lamp and wink) and the text helpers of the modules |
| `web/placed.ts` | The values that a placed channel takes from the placement |
| `web/insert-return.ts` | The INSERT key and the INSERT RETURN screw |
| `web/lost-source.ts` | What a selector shows when its flow is gone: the last name and GONE, the id in the tooltip |
| `web/tape-stack.ts` | The name tapes and their stack |
| `web/summing.ts` | The SUMMING rack: the M473 sub-groups and the M479 |
| `web/gca.ts` | The GCA bucket: the eight M470G |
| `module.json` | The cards of the modules: their names, their guides and where their code is |
| `rust/examples/use_it.rs` | The shortest use of the crate |
| `web/console-inserts.ts` | The CONSOLE EQ and SUMMING FX racks |
| `web/strip-meter.ts` | The meter of a strip, by theme |
| `web/mic-panel.ts` | The microphone of the M470R: the catalogue, the mic of each channel, the MIC and SET boards |
| `web/faders.ts` | The state of the face: the poll of `GET /api/faders`, the INSERT returns of the router, and the `POST`s |
| `web/faders.css` | The styles of the face |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |
| `test/golden/` | The snapshots of the face for `tools/module-test.mjs --golden` (one file per view) |
| `rust/tests/golden.rs` | The golden-file test of the sound (see [TEST.md](TEST.md)) |
| `rust/tests/golden/` | The stored responses of `golden.rs` (one file per case) |

The XTM mounts `web/` as `Faders.WBSps.ca/`, and the Tap mounts the repo as `modules/Faders.WBSps.ca/`. The face
imports other modules only through the XTM shell: `src/modules/elma-knob.ts` (WebRouter),
`src/modules/insert-faces.ts` (Filters, Compressor), `src/modules/channels-bank.ts` (Channels), `src/meters/pod22.ts`
(POD22) and `src/modules/mic-drawings.ts` (microphones/).

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
