# MIDI 2.0 profile: Faders.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## faders (bucket CONSOLE, 3)

Profile `7D 00 00 03 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/faders/auxN-read-N/source` | text |
| `inputs/faders/auxN-read-N/state` | enum |
| `inputs/faders/auxN-read-N/level_db` | number |
| `inputs/faders/chN-read-N/source` | text |
| `inputs/faders/chN-read-N/state` | enum |
| `inputs/faders/chN-read-N/level_db` | number |
| `inputs/faders/sgN-read-N/source` | text |
| `inputs/faders/sgN-read-N/state` | enum |
| `inputs/faders/sgN-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `faders/N/afl` | bool |
| `faders/N/aux/N/level` | number |
| `faders/N/aux/N/on` | bool |
| `faders/N/aux/N/pan` | number |
| `faders/N/aux/N/pre` | bool |
| `faders/N/aux/N/rear` | number |
| `faders/N/comp` | bool |
| `faders/N/filt` | bool |
| `faders/N/input` | text |
| `faders/N/ins` | bool |
| `faders/N/ins_post` | bool |
| `faders/N/ins_pre_eq` | bool |
| `faders/N/level` | number |
| `faders/N/m1` | bool |
| `faders/N/m2` | bool |
| `faders/N/on` | bool |
| `faders/N/pan` | number |
| `faders/N/pfl` | bool |
| `faders/N/pick` | number |
| `faders/N/push` | number |
| `faders/N/sens` | number |
| `faders/N/solo` | bool |
| `faders/N/solo_safe` | bool |
| `faders/N/stereo` | bool |
| `faders/N/sub/N` | bool |
| `faders/aux/N/level` | number |
| `faders/aux/N/on` | bool |
| `faders/group/N/comp` | bool |
| `faders/group/N/filt` | bool |
| `faders/group/N/ins` | bool |
| `faders/group/N/level` | number |
| `faders/group/N/m1` | bool |
| `faders/group/N/m2` | bool |
| `faders/group/N/on` | bool |
| `faders/listen_clear` | bool |
| `faders/pfl_point` | enum |
| `faders/solo_in_place` | bool |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.
