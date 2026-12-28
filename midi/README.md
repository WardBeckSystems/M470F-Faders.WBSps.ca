# MIDI 2.0 profile: Faders.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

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

Profile `7D 00 00 03 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `faders/N/aux/N/level` | number |
| `faders/N/aux/N/on` | bool |
| `faders/N/aux/N/pre` | bool |
| `faders/N/comp` | bool |
| `faders/N/filt` | bool |
| `faders/N/input` | text |
| `faders/N/ins` | bool |
| `faders/N/level` | number |
| `faders/N/m1` | bool |
| `faders/N/m2` | bool |
| `faders/N/on` | bool |
| `faders/N/pan` | number |
| `faders/N/pick` | number |
| `faders/N/push` | number |
| `faders/N/sens` | number |
| `faders/N/solo` | bool |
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
