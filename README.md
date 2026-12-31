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
| **M470R Assignment Module** | THE BUSES AND AUX SENDS OF ONE CHANNEL | [#fadersroute](https://xtm.wbsps.ca/#fadersroute) | new; from [M470](https://github.com/WardBeckSystems/MODULES.INPUT-PRE-AMPS.M470-Input-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M473 Submaster Module** | ONE SUB GROUP TO THE MASTERS AND AUXES | [#summing](https://xtm.wbsps.ca/#summing) | [M473](https://github.com/WardBeckSystems/MODULES.SUMMING.M473-Submaster-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
| **M479 AUX Summing Module** | THE FOUR AUX MASTERS, EACH WITH A VU | [#summing](https://xtm.wbsps.ca/#summing) | [M479](https://github.com/WardBeckSystems/MODULES.SUMMING.M479-Dual-Auxiliary-Module) | [wbs-faders](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src) |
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
Open the XTM at [#faders](https://xtm.wbsps.ca/#faders), [#fadersroute](https://xtm.wbsps.ca/#fadersroute), [#summing](https://xtm.wbsps.ca/#summing) and [#gca](https://xtm.wbsps.ca/#gca). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

**M470F Fader Module**

1. PICK the source at the top screen.
2. PUSH CH ON until the key lights.
3. PUSH the fader twice, fast, for unity.
4. TURN PAN to place it left or right.
5. PUSH ROUTE to pick its buses.
6. WATCH the meter move with the sound.

**M470R Assignment Module**

1. PICK the source at the screen.
2. PUSH M1 and M2 until both keys light.
3. PUSH 1 to 8 for the sub groups.
4. TURN SENS to trim the input.
5. PUSH the middle of the A1 knob.
6. TURN the A1 knob for its level.
7. WATCH the meter move with the sound.

**M473 Submaster Module**

1. PICK a source, or leave the SUB alone.
2. PUSH ON until the key lights.
3. PUSH M1 and M2 until both keys light.
4. PUSH the fader twice, fast, for unity.
5. TURN AUX left or right of centre.
6. PUSH its middle: send off or on.
7. WATCH the meter move with the sound.

**M479 AUX Summing Module**

1. PUSH ON at AUX 1 until it lights.
2. TURN the AUX 1 knob for the level.
3. PUSH the tape to write a name.
4. WATCH the VU above the knob move.

**M470G GCA Master Module**

1. PUSH GCA – once at an M470F.
2. WATCH its number light on this module.
3. PUSH ON until the key lights.
4. PUSH the fader twice, fast, for unity.
5. LISTEN. The fader moves all its channels.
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
| CH ON | Turns the channel on and off (also the PRE sends). |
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
M479 (SUMMING): ON, the level knob (double-click: 0 dB), the VU meter and the name tape for each AUX master. CHANNELS (M470B, from Channels.WBSps.ca) banks the console.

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
| M470R | in | the MXL flow that you pick, `wbs-rack-m462b-<n>` | – | – |
| M470R | out | `wbs-faders-filt-<n>` | – | – |
| M473 | in | `wbs-rack-m462b-<n>`, `wbs-rack-m466-<n>` | – | – |
| M473 | out | `wbs-faders-gfilt-<n>`, `wbs-faders-gcomp-<n>` | – | – |
| M479 | in | `wbs-coms-aux1`, `wbs-coms-aux2`, `wbs-coms-aux3`, `wbs-coms-aux4` | – | – |
| M479 | out | `wbs-faders-aux` | – | – |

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
GET  /api/faders   {channels: [...] ×128, groups: [...] ×8, aux_masters: [...] ×8, gcas: [...] ×8, buses: {master, sub, aux}, outs: [...], error}
POST /api/faders   {"ch": 1…128, "flow"?, "sens_db"?, "filt"?, "comp"?, "ins"?, "level_db"?, "pan"?, "push"?, "pull"?, "on"?, "solo"?, "solo_safe"?, "pfl"?, "afl"?, "m1"?, "m2"?, "subs"?, "gca"?: 0…8}
POST /api/faders   {"ch": 1…128, "aux": 1…8, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"group": 1…8, "flow"?, "filt"?, "comp"?, "ins"?, "level_db"?, "on"?, "m1"?, "m2"?}
POST /api/faders   {"group": 1…8, "aux": 1…8, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"aux_master": 1…8, "level_db"?, "on"?}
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

The Tap transmits `wbs-faders-master` (2 channels), `wbs-faders-sub` (8 channels) and `wbs-faders-aux` (8 channels) as
MXL (Media eXchange Layer) flows. It also makes `wbs-faders-s<n>` and `wbs-faders-a<n>` (1 channel) while a strip is
routed to SUB n or AUX n. The insert sends are `wbs-faders-filt-<n>`, `-comp-<n>`, `-ins-<n>`, `-gfilt-<n>`,
`-gcomp-<n>` and `-gins-<n>`. The INTERCOM talks into AUX n through `wbs-coms-aux<n>`.

The Tap keeps the settings in `faders.json` beside its log. The strip, group and AUX 1-4 settings are also parameters of
the Tap registry (`rust/src/plugin.rs` `params()`, `GET /api/params?module=faders`), for example `faders/3/level`,
`faders/3/aux/2/on`, `faders/group/1/level` and `faders/aux/4/on`. Each is an NMOS IS-07 tally and an IS-12 object with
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

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-faders`](https://github.com/WardBeckSystems/M470F-Faders.WBSps.ca/tree/main/rust/src)

<details>
<summary>72 public items</summary>

| Public item | What it does |
|---|---|
| `fn sensitivity_to_gain(decibels: f64) -> f64` | Gives the gain of SENSITIVITY (the input trim), clamped to `SENSITIVITY_RANGE`. |
| `fn fader_gain(decibels: f64) -> f64` | Gives the gain of the fader. |
| `fn auxiliary_gain(decibels: f64) -> f64` | Gives the gain of an auxiliary send or auxiliary master. |
| `fn send_live(on: bool, level_decibels: f64) -> bool` | Tells if an auxiliary send is live: its ON key is on and its level is above the bottom of `AUXILIARY_RANGE` (off). |
| `fn pan_law(pan: f64) -> (f64, f64)` | Gives the constant-power pan law: (left, right), −3 decibels each at the centre. |
| `fn fold(bus: &[Vec<f64>], frame_count: usize) -> (Vec<f64>, Vec<f64>)` | Folds a bus of any width to stereo (left, right) for `n` samples. - Mono goes to both sides. |
| `fn apply(left: &[f64], right: &[f64], coefficients: &[[f64; COEFFICIENT_COUNT]], buses: &mut [Vec<Vec<f64>>; 3])` | Adds one block of a strip (left, right; the same for mono) into the buses (master 2, sub 8, auxiliary 4), with the coefficients `c[i][k]` of each sample … |
| `fn insert_module(strip_index: usize, which: usize) -> String` | Gives the bucket module of insert `which` (0 equaliser, 1 COMPRESSOR) of strip `k` (0-based). - The equaliser, by bank of eight: channel 1-8 the M462Bs, 9-16 … |
| `fn group_insert_module(group_index: usize, which: usize) -> String` | Gives the bucket module of insert `which` of sub-group `g` (0-based): M462B.31 … .38, M466.31 … .38. |
| `fn insert_send_flow(strip_index: usize) -> String` | Gives the flow of the INSERT point send of strip `k`. |
| `fn group_insert_send_flow(group_index: usize) -> String` | Gives the flow of the INSERT point send of sub-group `g`. |
| `fn insert_return_flow(strip_index: usize) -> String` | Gives the INSERT point return of strip `k`: the insert return destination of the ROUTER. |
| `fn group_insert_return_flow(group_index: usize) -> String` | Gives the INSERT point return of sub-group `g` in the ROUTER. |
| `fn group_send_flow(group_index: usize, which: usize) -> String` | Gives the flow that sub-group `g` sends to its insert `which` (2 channels). |
| `fn rack_out(id: &str) -> String` | Gives the output flow of a bucket module, with the same name as apps/racks gives it. |
| `fn send_flow(strip_index: usize, which: usize) -> String` | Gives the flow that strip `k` sends to its insert `which`. |
| `fn after_inserts(strip_index: usize, flow: &str, inserts: [bool; 2]) -> String` | Gives the flow that carries the signal of strip `k` after its inserts (`flow`: its input). |
| `fn insert_feed(strip_index: usize, flow: &str, inserts: [bool; 2], which: usize) -> String` | Gives the flow that feeds insert `which` of strip `k`: the input, or the output of the equaliser when both inserts are in. |
| `fn plug()` | Plugs the faders into the host: the route, the signal path, the parameters and the start. |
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
| `enum SubsSet` (`body`) | The SUB assigns of a strip in a POST. |
| `struct ChannelSet` (`body`) | A change to one M470F strip: `ch` and the keys that change. |
| `struct ChannelAuxiliarySet` (`body`) | A change to one auxiliary send of a strip: `ch`, `aux` and the keys that change. |
| `struct GroupSet` (`body`) | A change to one M473 sub-group: `group` and the keys that change. |
| `struct GroupAuxiliarySet` (`body`) | A change to one auxiliary send of a sub-group: `group`, `aux` and the keys that change. |
| `struct AuxiliaryMasterSet` (`body`) | A change to one auxiliary master (M479): `aux_master` 1 … 8 and the keys that change. |
| `struct GcaSet` (`body`) | A change to one GCA master (M470G): `gca` 1 … 8 and the keys that change. |
| `enum FadersPost` (`body`) | The POST /api/faders body: one strip, one send of a strip, one sub-group, one send of a sub-group or one auxiliary master. |
| `fn parse(body: &Map<String, Value>) -> Result<FadersPost, String>` (`body`) | Reads a POST /api/faders body into its typed form, with the errors that `post` gives. |
| `fn applied(&self, mut current: [bool; SUBS]) -> [bool; SUBS]` (`body`, `SubsSet`) | Gives the SUB assigns `cur` with this change. |
| `const STRIPS: usize = 128` | The number of channels of the console: 1 … 24 are the placement's, 25 … 128 are the user's own (not placed). |
| `const WIDE: usize = 48` | The console's width before 2026-12-13 (48). |
| `const PLACED: usize = 24` | The number of channels that a placement fills. |
| `fn stereo(_strip_index: usize) -> bool` | Tells if strip `_strip_index` is stereo. |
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
| `const GROUPS: usize = 8` | The number of sub-groups (M473): eight summing points. |
| `struct Group` | The settings and the meter of one sub-group (one M473). |
| `fn new() -> Group` (`Group`) | Makes a sub-group with the defaults: no flow, 0 decibels, ON, M1 and M2, EQUALISER and COMPRESSOR in. |
| `fn post(&self) -> f64` (`Group`) | Gives the gain after the level: the level × ON. |
| `fn coefficients(&self) -> [f64; COEFFICIENT_COUNT]` (`Group`) | Gives the coefficient of each bus: the masters from the left / right of the fold at the level (no pan), the auxes from its mono sum. |
| `struct AuxiliaryMaster` | An AUXILIARY master (M479): its level and ON. |
| `fn gain(&self) -> f64` (`AuxiliaryMaster`) | Gives the gain of the AUXILIARY master: the level × ON. |
| `struct GroupControlAmplifier` | A GCA master (M470G): its level and ON, a gain on the fader of each strip assigned to it. |
| `fn gain(&self) -> f64` (`GroupControlAmplifier`) | Gives the gain of the GCA: the level × ON (−80 decibels is off). |
| `fn status() -> Value` | Gives the GET /api/faders reply: the channels, the groups, the AUXILIARY masters, the buses, the summing outputs and the error. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the devices of the bucket (GET /api/plugins): the 128 M470F channels, the eight M473 sub-groups, then the buses MASTER, SUB 1 … 8, AUXILIARY 1 … 8 (with … |
| `fn post(body: &Map<String, Value>) -> Result<Value, String>` | Applies POST /api/faders: one sub-group (`group`), one AUXILIARY master (`aux_master`), or one strip (`ch`) or one of its AUXILIARY sends (`ch` + `aux`). |
| `fn start()` | Starts the bucket: it restores the saved settings, starts the worker thread, and wires the saved inserts again. |

</details>

### Face

<details>
<summary>87 exports</summary>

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
| `const sendRotation` | [web/M470F.ts](web/M470F.ts) | Gives the knob angle: 6 o'clock at OFF, the pointer to the left for PRE and to the right for POST. |
| `sendKnob(send, sendIndex, online)` | [web/M470F.ts](web/M470F.ts) | Gives the knob of one auxiliary send with its push switch. |
| `paintSendKnob(slider, held)` | [web/M470F.ts](web/M470F.ts) | Draws a send knob at its slider's place while it turns (the bucket is built again when the hand lets go), and gives that place. |
| `const FADER_SCALE` | [web/M470F.ts](web/M470F.ts) | Gives the scale of the fader (its marks). |
| `const NO_TAP_WHY` | [web/M470F.ts](web/M470F.ts) | Why a mixing key does nothing without the TAP (its title, so its description; the source picker says the same). |
| `const M460_FIRST_CHANNEL` | [web/M470F.ts](web/M470F.ts) | From this channel on, the ROUTE page has the assign keys of the M460. |
| `faderModuleHtml(channelNumber, route)` | [web/M470F.ts](web/M470F.ts) | Gives the HTML (HyperText Markup Language) of the module of channel n: the M470F (FADER page) or, with `route`, the M470R (ROUTE page). |
| `const groupEqualiserId` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the equaliser id of sub-group `groupNumber`. |
| `const groupCompressorId` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the compressor id of sub-group `g`. |
| `const consoleEqualiserFaces` | [web/console-inserts.ts](web/console-inserts.ts) | Gives the faces of the CONSOLE equaliser buckets: sixteen banks of eight EQs, `per` banks a row (a wide bucket), each row's EQs then one blank and its CHANNELS … |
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
| `const gcaNames` | [web/gca.ts](web/gca.ts) | The names of the group control amplifiers on their tapes, kept in this browser (in the .WBS too). |
| `const gcaName` | [web/gca.ts](web/gca.ts) | Gives the name of GCA `n`: its tape, or GCA n. |
| `m470gHtml(amplifierNumber)` | [web/gca.ts](web/gca.ts) | Gives the HTML (HyperText Markup Language) of the M470G of GCA n. |
| `class GcaView` | [web/gca.ts](web/gca.ts) | The GCA bucket view. |
| `class FadersView` | [web/index.ts](web/index.ts) | The FADERS or FADER ROUTE bucket view. |
| `insertKey(owner, destination)` | [web/insert-return.ts](web/insert-return.ts) | Gives the INSERT key: lit when in. |
| `insertReturnSelect(kind, returnNumber, owner)` | [web/insert-return.ts](web/insert-return.ts) | Gives the INSERT RETURN in the bottom screw of the module, as the receivers of the insert buckets (src/modules/insert-bucket.ts receiverScrew). - A click on … |
| `sourceName(flow, label)` | [web/lost-source.ts](web/lost-source.ts) | Gives the name of flow `flow`: `label` (the last one that the TAP knew), else its name in the list, else ''. |
| `const sourceGone` | [web/lost-source.ts](web/lost-source.ts) | Tells if the list of flows is here and `flow` is not in it. |
| `lostSource(flow, label, columns)` | [web/lost-source.ts](web/lost-source.ts) | Gives the option of a picked flow that the list does not have, and the tooltip of the selector ('' and '' when the list has it). |
| `loadMicrophones(then)` | [web/mic-panel.ts](web/mic-panel.ts) | Gets the catalogue once, and calls `then` when it is in. |
| `setMicrophone(channelNumber, chosen)` | [web/mic-panel.ts](web/mic-panel.ts) | Sets the microphone of channel n from another place (the channel editor of the placement, src/modules/venue/editor.ts). |
| `const chosenOf` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the microphone of channel n (maker, model, pattern), also before the catalogue is in. |
| `const microphoneCatalogue` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the whole catalogue after loadMicrophones ([] before). |
| `const anyMicrophone` | [web/mic-panel.ts](web/mic-panel.ts) | Tells if a channel has a microphone. |
| `microphoneOf(channelNumber)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the microphone of channel n from the catalogue, with its pattern (cardioid or the first one by default), or null. |
| `const patternName` | [web/mic-panel.ts](web/mic-panel.ts) | Gives the screen name of a polar pattern. |
| `microphoneTape(channelNumber)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives a sketch of the microphone of the channel in ballpoint on its scribble strip: its body and its pattern, small, at the right of the tape. |
| `microphoneExtra(channelNumber)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives what the M470R of channel n adds to its circuit board: the drawing of the microphone on CIRCUIT, its rings on SETTINGS. |
| `rowsOfEight(text)` | [web/mic-panel.ts](web/mic-panel.ts) | Gives a name on the two rows of eight of a screen: whole words where they fit, a longer word with a hyphen (CONDENSER → CONDEN- / SER, SENNHEISER → SENNHEI- / SER). |
| `paintMicrophonePanel(element, channelNumber)` | [web/mic-panel.ts](web/mic-panel.ts) | Paints the screens with the microphone of the channel. |
| `microphoneClick(clickEvent, channelNumber, redraw)` | [web/mic-panel.ts](web/mic-panel.ts) | Handles a click on the microphone boards: a ring step or the list of a screen. |
| `const placedLive` | [web/placed.ts](web/placed.ts) | Gives the live placement if channel n is one of its channels (25 … 48 are the user's own, never placed). |
| `const placed` | [web/placed.ts](web/placed.ts) | Gives the placement if channel n is one of its channels. |
| `levelOf(channel)` | [web/placed.ts](web/placed.ts) | Gives the level of the channel as the fader shows it: the level of position n of the placement (−60 off … +10, the top of the fader is +15), else the level of … |
| `panOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PAN from position n of the placement (its x), else the PAN of the channel. |
| `pullOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PICK from position n of the placement (its height, the 3D STAGE), else the PICK of the channel. |
| `pushOf(channel)` | [web/placed.ts](web/placed.ts) | Gives PUSH from position n of the placement (its depth, closer … away as −1 … +1), else the PUSH of the channel. |
| `const depthOf` | [web/placed.ts](web/placed.ts) | Gives the depth on the placement for a PUSH (−1 closer … +1 away). |
| `const channelName` | [web/placed.ts](web/placed.ts) | Gives the name of channel n: the name of position n of the placement, else channel n. |
| `const escapeHtml` | [web/strip-keys.ts](web/strip-keys.ts) | Escapes text for HTML. |
| `const decibelsText` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a level as text: OFF at or below `off`, else ±n.n decibels. |
| `const key` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a square lamp key. |
| `const winkKey` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a wink key with its name on the lens, in place of a lamp key: Insert, microphone, ON and PRE / PST of each auxiliary. |
| `const wink` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a wink key (as the INPUT SELECTOR keys of the XTM-4): dark behind its shutter, open and green with its name when on. |
| `const winkRow` | [web/strip-keys.ts](web/strip-keys.ts) | Gives a row of two wink keys with their printed names on the left and the right. |
| `const stripBars` | [web/strip-meter.ts](web/strip-meter.ts) | Gives the slots of the bars, one for each channel (`cls`: the classes of the host). |
| `const stripVu` | [web/strip-meter.ts](web/strip-meter.ts) | Gives the vertical VU. |
| `class StripMeters` | [web/strip-meter.ts](web/strip-meter.ts) | The meters of each strip below a root, after a render: `[data-strip-meter="<key>"]` holds `.strip-bars` and `.strip-vu`. |
| `m473Html(groupNumber)` | [web/summing.ts](web/summing.ts) | Gives the HTML (HyperText Markup Language) of the M473 of sub-group n. |
| `m479Html(top)` | [web/summing.ts](web/summing.ts) | `top`: the highest auxiliary of the module, auxiliary top … top − 3 from the top down: two M479s hold the eight. |
| `class SummingView` | [web/summing.ts](web/summing.ts) | The SUMMING bucket view. |
| `const names` | [web/tape-stack.ts](web/tape-stack.ts) | The names of the channels on their tapes, kept in this browser (both FADERS buckets share them). |
| `const STACK_MAXIMUM` | [web/tape-stack.ts](web/tape-stack.ts) | The maximum number of tapes kept below the top tape. |
| `const tapeStack` | [web/tape-stack.ts](web/tape-stack.ts) | Gives the stack of old tapes of channel n. |
| `setTapeStack(channelNumber, stack)` | [web/tape-stack.ts](web/tape-stack.ts) | Sets the stack of old tapes of channel n (at most `STACK_MAXIMUM`; empty removes it). |
| `stackSource(channel)` | [web/tape-stack.ts](web/tape-stack.ts) | Records the source of channel `c` now. |
| `stackedTapes(channelNumber, name)` | [web/tape-stack.ts](web/tape-stack.ts) | Gives the strips of the old tapes on the left (the oldest at the far left), then the top tape and the microphone sketch. |

</details>

`data-*` handles (the code looks for them): `data-am-name`, `data-am-vu`, `data-ceq-ch`, `data-ceq-to`, `data-gca`, `data-gca-key`, `data-gca-mod`, `data-gca-off`, `data-ir-rx-screw`, `data-meter-ch`, `data-mf`, `data-mf-auxpage`, `data-mf-back`, `data-mf-back-flow`, `data-mf-bank`, `data-mf-ch`, `data-mf-eq`, `data-mf-eq-up`, `data-mf-insret`, `data-mf-key`, `data-mf-mod`, `data-mf-name`, `data-mf-shell`, `data-mic-step`, `data-mic-val`, `data-mtape`, `data-rack-across`, `data-sg-group`, `data-step`, `data-strip-meter`, `data-tap`, `data-vu-w`, `data-wink-at`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-detents`, `data-dm-cols`, `data-dm-rows`, `data-dm-split`, `data-gca-name`, `data-on`, `data-rack-break`, `data-rack-seen`, `data-sg-name`, `data-title`, `data-turns`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-faders` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Faders.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-faders = { path = "../../Faders.WBSps.ca/rust" }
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
- **As a face**: the XTM mounts this repo as `Faders.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(fadersStageElement, () => import('../Faders.WBSps.ca/web'), (loaded, element) => new loaded.FadersView(element).build());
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
