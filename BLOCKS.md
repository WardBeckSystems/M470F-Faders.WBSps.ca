# Block diagrams: Faders.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M470F Fader Module (128 channels)

Read from: [rust/src/worker.rs](rust/src/worker.rs), [rust/src/lib.rs](rust/src/lib.rs), [rust/src/mix.rs](rust/src/mix.rs), [rust/src/inserts.rs](rust/src/inserts.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | One mono channel per strip; a strip with no flow is skipped | `faders/N/input` |
| SENSITIVITY | gain | Trim -20 to +20 dB, ramped across the block | `faders/N/sens` |
| EQ INSERT | processor | Sends to the rack equaliser and takes its return; dry while the return does not run | `faders/N/filt` |
| COMP INSERT | processor | Sends to the rack compressor and takes its return; dry while the return does not run | `faders/N/comp` |
| INSERT POINT | processor | Send and return through the router, after the compressor, before the fader | `faders/N/ins` |
| STRIP METER | meter | Peak after the inserts at fader x CH ON x GCA gain (before PAN, not changed by SOLO) | – |
| FADER | gain | -80 (off) to +15 dB, times the GCA master | `faders/N/level` |
| CH ON | mute | Off silences MASTER, SUB and every auxiliary send | `faders/N/on` |
| SOLO IN PLACE | mute | While any strip is soloed, the others leave MASTER and SUB; auxiliary sends stay | `faders/N/solo` |
| PAN | processor | Constant power: left cos, right sin of (pan + 1) x 45 degrees | `faders/N/pan` |

## M470R Assignment Module (also the M460 face for channels 57-128)

Read from: [rust/src/lib.rs](rust/src/lib.rs), [rust/src/mix.rs](rust/src/mix.rs), [rust/src/worker.rs](rust/src/worker.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| M1 M2 SUB KEYS | switch | M1 takes the left share, M2 the right; odd SUB the left, even SUB the right; every gain ramps with a 10 ms time constant | `faders/N/m1` `faders/N/m2` `faders/N/sub/N` |
| AUX SENDS | gain | Mono send -60 (off) to +10 dB, before or after the fader; only AUX 1 to 4 are mixed | `faders/N/aux/N/level` `faders/N/aux/N/on` `faders/N/aux/N/pre` |
| MASTER BUS | mixer | Stereo sum of the strips and sub-groups | – |
| SUB 1-8 BUSES | mixer | Eight mono sums of the strips | – |
| BUS METERS | meter | Peak of MASTER, SUB and AUX | – |
| MASTER OUT | output | Flow wbs-faders-master, 2 channels | – |
| SUB OUT | output | Flow wbs-faders-sub (8 channels), and one flow per SUB while a strip is routed to it | – |

## M473 Submaster Module

Read from: [rust/src/worker.rs](rust/src/worker.rs), [rust/src/mix.rs](rust/src/mix.rs), [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| PATCHED FLOW | input | Optional flow added beside SUB n, 1 to many channels | – |
| STEREO FOLD | mixer | Folds the flow to stereo (centre and surrounds at -3 dB) and adds SUB n to both sides | – |
| EQ INSERT | processor | Rack equaliser on the stereo fold; dry while the return does not run | `faders/group/N/filt` |
| COMP INSERT | processor | Rack compressor; dry while the return does not run | `faders/group/N/comp` |
| INSERT POINT | processor | Send and return through the router | `faders/group/N/ins` |
| GROUP METER | meter | Peak before the inserts at the group gain; with a patched flow it reads that flow only | – |
| SUB FADER | gain | -80 (off) to +15 dB; ramp with a 10 ms time constant | `faders/group/N/level` |
| ON | mute | Off silences the masters and every auxiliary send | `faders/group/N/on` |
| M1 / M2 | switch | Left to MASTER 1, right to MASTER 2, no pan | `faders/group/N/m1` `faders/group/N/m2` |
| AUX SENDS | gain | Mono send before or after the level; only AUX 1 to 4 are mixed | – |

## M479 AUX Summing Module

Read from: [rust/src/worker.rs](rust/src/worker.rs), [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INTERCOM TALK | input | Flows wbs-coms-aux1 to 4 | – |
| AUX 1-8 SUM | mixer | Sum of the sends; the talk is added into AUX 1 to 4 | – |
| AUX MASTER | gain | -60 (off) to +10 dB, ramp with a 10 ms time constant; applied to AUX 1 to 4 only | `faders/aux/N/level` |
| ON | mute | Silences the auxiliary | `faders/aux/N/on` |
| AUX METERS | meter | Peak of each auxiliary after its master | – |
| AUX OUT | output | Flow wbs-faders-aux (8 channels), and one flow per auxiliary while it has a send | – |

## M470G GCA Master Module (eight)

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M470G__master[["GCA FADER / ON"]]
    M470G__master -.-> M470F__fader
    M470F__fader["M470F · FADER"]:::outside
    classDef outside stroke-dasharray: 4 4
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| GCA FADER / ON | control | Gain -80 (off) to +15 dB or off, multiplied onto the fader of each assigned channel; pre-fader sends do not follow; no audio passes through | – |

## Parameters in no block

- `faders/N/pick`
- `faders/N/push`
