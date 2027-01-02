// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The FADERS rack (the M470F modules of the XTM (Ward-Beck XTM console)): the faders of the console, with the Penny & Giles fader of the
//! AMS-81, the four AUXILIARY sends of the M470A and the assigns of the M470C (MASTER 1 / 2, SUB 1 … 8), onto the buses
//! of the console.
//!
//! Why: the console needs channels that mix the MXL (Media eXchange Layer) flows onto buses, with the controls of the Ward-Beck modules.
//!
//! This file holds the state of the rack, its API (Application Programming Interface) and its start. Other files:
//! - names.rs: the names of the insert modules and of the send and return flows.
//! - tracks.rs: the track busses (multitrack outputs), TRACK 1 … 32: assigns, levels, mix and outputs.
//! - mix.rs: the gain laws, the fold to stereo and the sum onto the buses.
//! - inserts.rs: the wiring of the inserts to the FILTERS and COMPRESSOR racks and to the ROUTER.
//! - worker.rs: the thread that reads the inputs, mixes them and writes the buses.
//! - store.rs: the settings in faders.json.
//! - plugin.rs: the plugin that connects the crate to the Tap host (the route, the signal path, the parameters).
//! - types.rs: the typed GET /api/faders reply. Its JSON Schema is schema/faders.schema.json; the XTM makes the
//!   TypeScript types of the face from it (XTM.WBSps.ca#22).
//!
//! ## The channels
//!
//! Channels 1 … 128 are mono: the first channel of an MXL flow (user, 2026-12-09: "so i think we need to make 16 mono
//! channels and routers"; before: 1-8 mono + ST 9-12). Channel n is position n of the placement in the XTM.
//! Channels 25 … 128 are not placed (user, 2026-12-12: "channel 25-48 … not placed. just wild user specific usages"; 49-128 since 2026-12-13).
//! A channel costs nothing until a flow is assigned to it ("it should grow ONLY if there is something assigned"): the
//! rack wires its inserts, makes their sends and runs its DSP (Digital Signal Processing) only while it has a flow.
//!
//! Each strip has these controls:
//! - The fader: −80 decibels (OFF) … +15 decibels (`FADER_RANGE`); 0 decibels (unity) is at the −15 mark of its scale.
//! - PAN: constant power, −3 decibels at the centre. On a stereo strip, PAN is the balance.
//! - CHANNEL ON.
//! - The assigns M1 (left) and M2 (right).
//! - SUB 1 … 8, in pairs 1/2 … 7/8: odd = the left share, even = the right share, after the fader.
//! - AUXILIARY 1 … 8: the strip summed to mono (stereo: (L+R)/2) × the send level (−60 = OFF … +10 decibels), with its ON key
//!   (as on the M520; off = silent). PRE-FADER is before the fader, but still × CHANNEL ON. Else the send is after the fader.
//!   The M479 of each AUXILIARY has a PRE rule (before_fader_rule.rs): its PRE-FADER sends can also be cut while the fader
//!   is closed, or while it is open.
//!
//! ## The inserts
//!
//! Before the fader, in this order: SENSITIVITY (the input trim, −20 … +20 decibels), the EQUALISER insert and the COMPRESSOR
//! insert. Each insert has its own switch (`filt`, `comp`) and is wired over MXL to the FILTERS and COMPRESSOR racks:
//! - EQUALISER: CHANNEL 1 … 8 → M462B.11 … M462B.18, CHANNEL 9 … 16 → M462A.11 … M462A.18, CHANNEL 17 … 24 → M462.11 … M462.18. CHANNEL 25 … 48
//!   use the same models at copies .51 … .58. (.31 … .38 are the sub-groups', .41 … .48 are the INTERCOM's.) Each
//!   rack has a bank of eight: copy 11 / 51 + the place of the strip in its bank.
//! - COMPRESSOR: CHANNEL 1 … 24 → M466, M466.2 … M466.24. CHANNEL 25 … 48 → M466.51 … M466.74.
//! - CHANNEL 49 … 128: copy 100 + n of both (M462B.149 …, M466.149 … M466.228), the EQUALISER model going round by bank.
//!
//! When an insert is in, the rack sends the signal as its own flow (wbs-faders-filt-<n>, wbs-faders-comp-<n>; the
//! width of the channel). It sets the source of the module to that flow (POST /api/racks), and takes the channel back
//! from the output of the module (wbs-rack-<id>). When the insert goes out, the rack clears the source of the module
//! only if it is still the send of the rack. A module whose output does not run passes the dry signal. Thus a channel
//! never goes silent.
//!
//! The EQUALISER is in from the start (a new strip, or an older file without `filt`). The rack wires it at the start, so
//! that it is in the path between the router and the fader (user, 2026-12-10). The IN key of the module is its
//! bypass. The COMPRESSOR is out at the start (M466 … M466.4 are also in the COMPRESSOR rack).
//!
//! Then the INSERT point (user, 2026-12-10: "each M470A needs this patchable thing as well"), still before the fader:
//! EQUALISER → COMPRESSOR → INSERT → fader. When it is in (`ins`), the signal goes out on wbs-faders-ins-<n> (the width of
//! the strip; "M470F CH n INSERT SEND"). It comes back from the insert return of the channel in the ROUTER,
//! wbs-router-ins-ch-<n> ("INS CH n", a destination in the INPUTS router: "if it's routed there to that input in the
//! input section, this is the way"; its first channel). When nothing is routed there, there is no return flow: only
//! the send, and the signal stays dry. When it is out, there is no send.
//!
//! A strip (not a sub-group) has two more INSERT points, wired in the same way (user, 2026-12-31: "an insert before and
//! after the EQUALISER on the channel", and one after the fader). The signal of a strip, in order:
//! SENSITIVITY → `PRE EQ INSERT` (`ins_pre_eq`, wbs-faders-preeqins-<n>, back from wbs-router-ins-preeq-ch-<n>) → EQUALISER →
//! COMPRESSOR → INSERT (`ins`, the point before the fader) → fader, CHANNEL ON and GCA → POST FADER INSERT (`ins_post`,
//! wbs-faders-postins-<n>, back from wbs-router-ins-post-ch-<n>) → PAN, MASTER and SUB.
//! PRE-FADER auxiliary sends take the signal after the INSERT point before the fader. Post-fader auxiliary sends, MASTER,
//! SUB and the meter take what comes back from the POST FADER INSERT.
//!
//! SOLO (of the M470A) has one mode for the console, `solo_in_place` (at the start: `SOLO_IN_PLACE_AT_START`):
//! - off: SOLO only feeds the monitor. The strip goes onto the AFL bus (after the fader, PAN kept); MASTER, SUB and
//!   AUXILIARY do not change.
//! - on: solo in place. While a strip is soloed, MASTER and SUB carry only the soloed strips and the solo safe strips.
//!   The AUXILIARY sends do not change (PRE-FADER and POST as before). A strip that is solo safe (`solo_safe`) is never
//!   muted by the SOLO of another strip.
//!
//! PFL (pre-fader listen) and AFL (after-fader listen) are two listen keys of each strip (listen.rs). They put the strip
//! on their own buses and change no other bus. SOLO, PFL and AFL are not saved: after a restart no key is in.
//!
//! ## The outputs
//!
//! Three transmitters: wbs-faders-master (2 channels, "FADERS MASTER"), wbs-faders-sub (8 channels, "FADERS SUB 1-8"),
//! wbs-faders-aux (8 channels, "FADERS AUX 1-8"). Two listen transmitters beside them: wbs-faders-pfl (2 channels,
//! "FADERS PFL") and wbs-faders-afl ("FADERS AFL"). Each gain moves on a 10 milliseconds ramp, so that a fader move never clicks.
//!
//! Each SUB and each AUXILIARY also has its own summing output. The rack makes it while a signal is routed to it (user,
//! 2026-12-06: "these all need to go to a summing out", "all the S1- and Auxes should be created dynamically"):
//! - wbs-faders-s<n> ("FADERS SUB n", 1 channel) while the SUB n key of a strip is in.
//! - wbs-faders-a<n> ("FADERS AUX n") while a strip sends to AUXILIARY n (its ON in, its level above off).
//!
//! The rack closes the output when the last one lets go. GET lists them in `outs`.
//!
//! ## The sub-groups
//!
//! The SUB-GROUPS (M473, the SUMMING tab; user, 2026-12-09: "this is a sub group module summing point", "busses can
//! be however big into a sub group", "it can route to the masters and auxes") are eight summing points:
//! - M473 n takes SUB n of the console directly, in the mix of the rack (user, 2026-12-09: "the M473 should be getting
//!   their inputs from the console busses", "as direct as possible": never out to a flow and back).
//! - A flow of any width can be added beside it (the 2.0 / 4.0 / 5.1 mix of the placement, a PRE-MIX bus …; never an
//!   output of the rack).
//! - LEVEL (the range of the fader) and ON.
//! - M1 / M2 onto the masters (folded to stereo: mono to both, 4.0 and 5.1 by the ITU (International Telecommunication Union) fold, more by odd / even).
//! - AUXILIARY 1 … 8 (its mono sum, PRE-FADER / POST, ON), as on a strip.
//!
//! Each sub-group has the two inserts of a strip, EQUALISER then COMPRESSOR (`filt`, `comp`), on its folded stereo, before
//! its LEVEL / ON go onto the masters and the auxes: SUB-GROUP 1 … 8 → EQUALISER M462B.31 … M462B.38, COMPRESSOR
//! M466.31 … M466.38. The sends are 2-channel flows wbs-faders-gfilt-<n>, wbs-faders-gcomp-<n>
//! ("M473 SUB-GROUP n EQ SEND"), wired and dry as on a strip. Both are in from the start (their modules are the groups' own), and the rack
//! wires them at the start.
//!
//! Then the INSERT point of the group (user, 2026-12-10: "the sub groups need an insert point",
//! "and that should be compression pre fader"), as on a strip: EQUALISER → COMPRESSOR → INSERT → level. The send is
//! wbs-faders-gins-<n> (2 channels, "M473 SUB-GROUP n INSERT SEND"). The return is "INS SG n" of the ROUTER, wbs-router-ins-sg-<n> (1 channel goes to both
//! sides; with more, the first two).
//!
//! The AUXILIARY MASTERS (M479; user, 2026-12-09: "aux 1234 need an M479 aux summing module"): AUXILIARY 1 … 8 each have a LEVEL
//! (−60 off … +10 decibels) and ON, after the sum, before the transmitters (wbs-faders-aux, wbs-faders-a<n>).
//!
//! The INTERCOM talks into AUXILIARY n through its matrix (COMS wbs-coms-aux<n>). The rack adds it before the M479 of the AUXILIARY.
//!
//! ## API
//!
//! The bodies, as their JSON (JavaScript Object Notation) keys are written on the wire:
//! - GET  /api/faders:
//!   `{channels: [{ch, stereo, flow, label, sens_db, filt, comp, filt_module, comp_module, ins,`
//!   `ins_send, ins_ret, ins_label, level_db, pan, on, solo, solo_safe, pfl, afl, m1, m2, subs: [8], aux: [{level_db, pre, on}] ×8, dbfs}] ×128,`
//!   `groups, aux_masters, buses: {master|sub|aux: {flow, dbfs}} (the auxiliaries also have `channel_dbfs: [[left, right]] ×8`), outs: [{flow, label, bus: "sub"|"aux", n}], error}`
//!   (`ins_label` is the label of the return, "" while nothing comes back; `outs` are the summing outputs now)
//! - … `groups: [{group, flow, label, channels, filt, comp, filt_module, comp_module, ins, ins_send, ins_ret,`
//!   `ins_label, level_db, on, m1, m2, aux: [{level_db, pre, on}] ×8, dbfs: [channels]}] ×8`
//! - … `aux_masters: [{level_db, on, talk, channels, pre_rule}] ×8` (`talk`: the INTERCOM talk wbs-coms-aux<n> is read;
//!   `pre_rule`: "channel_on" | "cut_when_closed" | "cut_when_open"). Each channel and each group has `fader_open`.
//! - POST /api/faders: `{ch: 1…128, flow?, sens_db?, filt?, comp?, ins?, level_db?, pan?, push?, pull?, on?, solo?, solo_safe?, pfl?, afl?, m1?,`
//!   `m2?, subs?: [bool ×8] | {"n": bool}}`
//! - POST /api/faders: `{ch: 1…128, aux: 1…4, level_db?, pre?, on?}`
//! - POST /api/faders: `{group: 1…8, flow?, filt?, comp?, ins?, level_db?, on?, m1?, m2?}`
//! - POST /api/faders: `{group: 1…8, aux: 1…4, level_db?, pre?, on?}`
//! - POST /api/faders: `{aux_master: 1…8, level_db?, on?, pre_rule?}`
//! - POST /api/faders: `{ch: 1…128, second?: {flow?, sens_db?}, input?: 1|2, trims_linked?, fall_back?}` (the second input
//!   of a strip, second_input.rs; input 2 with no source is an error). GET gives on each channel `input`, `input_in_use`,
//!   `second: {flow, label, sens_db}`, `trims_linked`, `fall_back`, `input_dbfs: [[…], […]]` and `inputs_on_air: [bool ×2]`;
//!   `flow`, `label` and `sens_db` stay input 1
//! - POST /api/faders: `{replay: bool}` (REPLAY, replay.rs: the strips of the set go to the playback of the recorder, or
//!   all go back to their inputs; on is refused with its reason until the mix can play the playback flows) and
//!   `{ch: 1…128, replay_set: bool}` (the strip is in the set). GET gives `replay: {on, strips, live}` and on each
//!   channel `replay_set`, `replay` and `replay_flow`
//! - POST /api/faders: `{pfl_point: "input"|"pre_eq"|"post_eq"|"pre_fader"}` (where PFL takes each strip; listen.rs);
//!   GET gives `pfl_point`
//! - POST /api/faders: `{solo_in_place: bool}` (the mode of SOLO; a change puts every SOLO key out); GET gives `solo_in_place`
//! - POST /api/faders: `{listen_clear: true}` (SOLO CLEAR: every SOLO, PFL and AFL key out; SOLO SAFE and the mode stay); GET
//!   gives `listen_clear`: true while one of those keys is in
//! - GET gives `listen`: {`pfl`, `afl`, `active`, `solo_in_place`}: the triggers of the listen buses (listen.rs). Each is
//!   true while a key holds that bus active. They are read-only.
//! - POST /api/faders: `{gca: 1…8, level_db?, on?}` (a GCA (Group Control Amplifier) master, M470G); `{ch, gca: 0…8}`
//!   puts a strip on a GCA
//! - … `gcas: [{gca, level_db, on, strips: [ch]}] ×8`; each channel has `gca`: 0 (none) … 8
//! - … `tracks: [{track, level_db, on, dbfs, channels: [ch]}] ×32`, `track_feeds: [{feed, flow, tracks: [n]}] ×8`; each
//!   channel has `tracks: [n]` and `track_pan` (tracks.rs)
//! - POST /api/faders: `{ch, tracks?: {"n": bool}, track_pan?}`, `{track: 1…32, level_db?, on?}` (on false: CUT),
//!   `{feed: 1…8, flow?, tracks?: {"n": bool}}`
//!
//! `ins_ret` is fixed. The ROUTER patches it: POST /api/router {ins_ch | ins_sg | ins_pre_eq | ins_post: n, inputs: [flow]}.
//! Each channel also has `ins_pre_eq`, `ins_pre_eq_send`, `ins_pre_eq_ret`, `ins_pre_eq_label` and the same four for
//! `ins_post`; POST takes `{ch, ins_pre_eq?, ins_post?}`.
//!
//! The Tap keeps the settings in faders.json beside the log.

mod mix_manifest;
mod input;
mod inserts;
mod auxiliary;
pub mod before_fader_rule;
mod clerk;
mod listen;
mod mix;
mod names;
pub mod on_air;
mod plugin;
pub mod replay;
pub mod second_input;
mod store;
pub mod tone;
mod tracks;
pub mod types;
mod worker;
#[cfg(test)]
mod api_tests;
#[cfg(test)]
mod own_process;
pub mod body;
pub use mix::{apply, auxiliary_gain, fader_gain, fold, pan_law, send_live, sensitivity_to_gain};
pub use names::{after_fader_return_flow, after_fader_send_flow, before_equaliser_return_flow, before_equaliser_send_flow, after_inserts, group_insert_return_flow, group_insert_send_flow, group_insert_module, group_send_flow, insert_return_flow, insert_send_flow, insert_feed, insert_module, rack_out, send_flow};
pub use plugin::plug;
pub use before_fader_rule::{before_fader_gain, BeforeFaderRule};
pub use listen::{active_buses, listening_flow, ListenPoint, LISTEN_OUTPUTS};
pub use tracks::{TrackSend, TrackSet, TRACKS, TRACK_FLOW};

use body::{ChannelSet, FadersPost, GroupSet};
use inserts::{link, Slot};
use listen::ListenGains;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use store::{restore, save};
use wbs_mxl::MxlFlow;
use wbs_rackio::lock;
use worker::worker;

/// The mode of SOLO on a console that nobody set: false, SOLO only feeds the monitor; true, solo in place.
///
/// Why off: the user decided it (2026-12-31), also for a saved console that does not name the mode.
pub const SOLO_IN_PLACE_AT_START: bool = false;
/// The number of channels of the console: 1 … 24 are the placement's, 25 … 128 are the user's own (not placed). 128 =
/// 16 banks of eight (user, 2026-12-13: "Make the console 128 channels wide").
///
/// Why: the API, the parameters, the devices and the face count to this number. A strip without a flow costs no
/// DSP, no reader, no send and no insert module (the worker skips it; `Slot::wired`): only its settings (~0.3 kilobytes).
pub const STRIPS: usize = 128;
/// The console's width before 2026-12-13 (48). Why: CHANNEL 49 on take insert module copies 100 + n (names.rs).
pub const WIDE: usize = 48;
/// The number of channels that a placement fills. Why: the inserts of 25 … 128 use other module copies.
pub const PLACED: usize = 24;
/// The fader range as gain, decibels: off at the bottom, +15 at the top. The scale on the face is 0 at the top and its −15
/// mark is unity (0 decibels of gain), where a fader starts (user, 2026-12-16: "across all things 0 is the top and -15 is unity and
/// the starting point").
/// So a level saved before the change keeps its gain. Why: POST, the save, the parameters and `fader_gain` use it.
pub const FADER_RANGE: [f64; 2] = [-80.0, 15.0];
/// The range of an AUXILIARY send and an AUXILIARY master, decibels (the bottom is off). Why: POST, the save and `aux_gain` use it.
pub const AUXILIARY_RANGE: [f64; 2] = [-60.0, 10.0];
/// The AUXILIARY buses: eight (user, 2026-12-17: "we need to now make 8 auxiliaries"), each with its M479 master.
pub const AUXILIARIES: usize = 8;
/// The SENSITIVITY range, decibels. Why: POST, the save and `sens_gain` clamp the trim to it.
pub const SENSITIVITY_RANGE: [f64; 2] = [-20.0, 20.0];
/// The keys of the two inserts, in the order of the signal. Why: the API, the send names and the signal path use them.
pub const INSERTS: [&str; 2] = ["filt", "comp"];
/// The names of the sends and returns, by slot. "INSERT" is the point before the fader (its name from when it was the only
/// one). Why: labels and logs.
const INSERT_NAME: [&str; INSERT_SLOTS] = ["EQ", "COMPRESSOR", "INSERT", "PRE EQ INSERT", "POST FADER INSERT"];
/// The number of sends and returns of each strip and each group: EQUALISER, COMPRESSOR, then the INSERT points before the
/// fader, before the EQUALISER and after the fader. The number of a slot is not its place in the signal (`BEFORE_FADER_ORDER`).
const INSERT_SLOTS: usize = 5;
/// The slot of the INSERT point before the fader (after the EQUALISER and the COMPRESSOR). The slots from here on are
/// INSERT points: no rack module, a ROUTER return.
const BEFORE_FADER_SLOT: usize = 2;
/// The first slot that is an INSERT point.
const FIRST_ROUTER_POINT: usize = BEFORE_FADER_SLOT;
/// The slot of the `PRE EQ INSERT` point of a strip.
const BEFORE_EQUALISER_SLOT: usize = 3;
/// The slot of the POST FADER INSERT point of a strip.
const AFTER_FADER_SLOT: usize = 4;
/// The slots before the fader, in the order of the signal: `PRE EQ INSERT` → EQUALISER → COMPRESSOR → INSERT.
const BEFORE_FADER_ORDER: [usize; 4] = [BEFORE_EQUALISER_SLOT, 0, 1, BEFORE_FADER_SLOT];

/// The sample rate of the rack, hertz.
const RATE: u32 = 48000;
/// The time constant of the gain ramps, in seconds. Why: a fader move must not click.
const RAMP_SECONDS: f64 = 0.01;
/// The three transmitters: flow id, label, channels. Why: the worker writes them, and GET and the devices list them.
pub const OUTPUTS: [(&str, &str, usize); 3] =
    [("wbs-faders-master", "FADERS MASTER", 2), ("wbs-faders-sub", "FADERS SUB 1-8", 8), ("wbs-faders-aux", "FADERS AUX 1-8", AUXILIARIES)];
/// The number of SUB buses (SUB 1 … 8).
pub const SUBS: usize = 8;
/// The number of GCA masters (M470G; user, 2026-12-13: "there should be 8 GCA to start").
pub const GROUP_CONTROL_AMPLIFIERS: usize = 8;
/// The number of summing outputs that the rack makes on demand: SUB 1 … 8, then AUXILIARY 1 … 8.
const SUMMING_OUTPUTS: usize = SUBS + AUXILIARIES;
/// Gives the flow id and the label of summing output `output_index`. Why: the worker makes it, and GET and the devices list it.
fn summing_output(output_index: usize) -> (String, String) {
    if output_index < SUBS { (format!("wbs-faders-s{}", output_index + 1), format!("FADERS SUB {}", output_index + 1)) } else { (format!("wbs-faders-a{}", output_index - SUBS + 1), format!("FADERS AUX {}", output_index - SUBS + 1)) }
}
/// Tells which summing outputs have a signal routed to them now.
///
/// Why: the user asked for outputs that the rack makes only on demand (user, 2026-12-06: "all the S1- and Auxes should
/// be created dynamically").
fn summing_outputs_wanted(strips: &[Strip], groups: &[Group]) -> [bool; SUMMING_OUTPUTS] {
    let mut wanted = [false; SUMMING_OUTPUTS];
    for group in groups {
        for (auxiliary_index, send) in group.auxiliary_sends.iter().enumerate() {
            wanted[SUBS + auxiliary_index] |= send.live();
        }
    }
    for strip in strips {
        for (sub_index, on) in strip.subs.iter().enumerate() {
            wanted[sub_index] |= *on;
        }
        for (auxiliary_index, send) in strip.auxiliary_sends.iter().enumerate() {
            wanted[SUBS + auxiliary_index] |= send.live();
        }
    }
    wanted
}
/// Gives the width of each AUXILIARY bus: 5.1 when a sub-group with a flow wider than stereo sends to it, else stereo.
fn auxiliary_widths(groups: &[Group]) -> [usize; AUXILIARIES] {
    std::array::from_fn(|auxiliary_index| {
        let widest = groups.iter().filter(|group| !group.flow.is_empty() && group.auxiliary_sends[auxiliary_index].live()).map(|group| group.channels).max().unwrap_or(0);
        auxiliary::bus_width(widest)
    })
}
/// The number of coefficients of a strip: master L, R, sub 1 … 8, auxiliary 1 … 8.
const COEFFICIENT_COUNT: usize = 2 + SUBS + AUXILIARIES;
/// The index of the coefficient of AUXILIARY 1.
const FIRST_AUXILIARY_COEFFICIENT: usize = 2 + SUBS;

/// One AUXILIARY send of a strip or a sub-group: its level, PRE-FADER (before the fader) and ON.
#[derive(Clone, Copy)]
pub struct AuxiliarySend {
    /// The send level, decibels (`AUXILIARY_RANGE`; the bottom is off).
    pub level_decibels: f64,
    /// PRE-FADER: the send is before the fader.
    pub before_fader: bool,
    /// The ON key of the send.
    pub on: bool,
    /// The send's own PAN (−1 … +1). None: the send follows the PAN of its strip (a sub-group: centre).
    pub pan: Option<f64>,
    /// In a 5.1 bus: 0 front … 1 surrounds.
    pub rear: f64,
}

impl AuxiliarySend {
    /// Tells if the send reaches its AUXILIARY bus (`send_live`). Why: the mix and the summing outputs ask it.
    pub fn live(&self) -> bool {
        send_live(self.on, self.level_decibels)
    }
}

/// The settings and the meter of one strip (one M470F channel).
///
/// Why: POST changes it, the save keeps it, and the worker mixes it in each block.
#[derive(Clone)]
pub struct Strip {
    /// The id of the input flow ("": none).
    pub flow: String,
    /// STEREO: the strip takes two channels of its flow (user, 2026-12-29: a stereo effect return). Off: mono.
    pub stereo: bool,
    /// The last known name of the input flow.
    pub label: String,
    /// SENS, the input trim, decibels (`SENSITIVITY_RANGE`).
    pub sensitivity_decibels: f64,
    /// EQUALISER, COMPRESSOR switched in.
    pub inserts: [bool; 2],
    /// The INSERT point is in (after the COMPRESSOR, before the fader).
    pub point: bool,
    /// The label of the return while a signal comes back ("" if not).
    pub insert_label: String,
    /// The `PRE EQ INSERT` point is in (after SENSITIVITY, before the EQUALISER).
    pub before_equaliser: bool,
    /// The label of its return while a signal comes back ("" if not).
    pub before_equaliser_label: String,
    /// The POST FADER INSERT point is in (after the fader and CHANNEL ON, before the PAN and the assigns).
    pub after_fader: bool,
    /// The label of its return while a signal comes back ("" if not).
    pub after_fader_label: String,
    /// While the POST FADER INSERT is in: the fader gain now (ramped), put on the signal before the send. None while it
    /// is out: then the fader is part of `coefficients`.
    after_fader_gain: Option<f64>,
    /// The fader, decibels (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_decibels: f64,
    /// PAN: −1 left … +1 right.
    pub pan: f64,
    /// PUSH, the depth: −1 closer … +1 away. PULL, the height: −1 pull down … +1 pull up (user, 2026-12-09: "we need push
    /// that is depth far and near", "PAN PUSH and not lift PULL", "pull up and pull down", "closer and away"). The rack
    /// keeps them for the placement and an immersive mix. They do not change a gain here.
    pub push: f64,
    /// PICK on the face: the height (see `push`).
    pub pull: f64,
    /// CHANNEL ON.
    pub on: bool,
    /// SOLO. What it does is the console's mode (`solo_in_place`).
    pub solo: bool,
    /// SOLO SAFE: solo in place does not mute this strip.
    pub solo_safe: bool,
    /// PFL (pre-fader listen): the strip is on the PFL bus.
    pub before_fader_listen: bool,
    /// AFL (after-fader listen): the strip is on the AFL bus.
    pub after_fader_listen: bool,
    /// The gains onto the listen buses now (ramped).
    listen_gains: ListenGains,
    /// Assigned to MASTER 1 (left).
    pub master_1: bool,
    /// Assigned to MASTER 2 (right).
    pub master_2: bool,
    /// Assigned to SUB 1 … 8 (odd: the left share, even: the right share).
    pub subs: [bool; SUBS],
    /// The GCA the strip is on: 1 … 8, 0 for none (user, 2026-12-13: "this is assigning it to a GCA").
    pub group_control_amplifier: usize,
    /// The sends to AUXILIARY 1 … 8.
    pub auxiliary_sends: [AuxiliarySend; AUXILIARIES],
    /// The track busses (multitrack outputs) that the strip is assigned to.
    pub tracks: TrackSend,
    /// Where each send sits now: (pan, rear). The worker ramps from here.
    auxiliary_places: [(f64, f64); AUXILIARIES],
    /// The peak of each channel after the fader, for the meter.
    peak: Vec<f32>,
    /// The coefficients now (ramped to their targets).
    coefficients: [f64; COEFFICIENT_COUNT],
    /// The gain of SENSITIVITY now (ramped).
    sensitivity_gain: f64,
    /// Its second input, the pick between the two, and the fall back (second_input.rs).
    pub inputs: second_input::Inputs,
    /// REPLAY: in the set, and on playback now (replay.rs).
    pub playback: replay::Playback,
    /// The fader with its GCA is open (on_air.rs `stays_open`; `before_fader_rule::update_open_faders` sets it).
    pub fader_is_open: bool,
}

impl Strip {
    /// Makes a strip with the defaults: no flow, 0 decibels, pan centre, CHANNEL ON, M1 and M2, EQUALISER in, COMPRESSOR out.
    ///
    /// Why: the rack starts with STRIPS (128) new strips, and an older file leaves the rest new.
    pub fn new() -> Strip {
        Strip {
            flow: String::new(),
            stereo: false,
            label: String::new(),
            sensitivity_decibels: 0.0,
            // The EQUALISER is in from the start, between the router and the fader (user, 2026-12-10: "the EQs are inserted
            // between the router and the fader"). The IN key of the module is the bypass. The COMPRESSOR is out
            // (M466 … M466.4 are also in the COMPRESSOR rack).
            inserts: [true, false],
            point: false,
            insert_label: String::new(),
            before_equaliser: false,
            before_equaliser_label: String::new(),
            after_fader: false,
            after_fader_label: String::new(),
            after_fader_gain: None,
            level_decibels: 0.0,
            pan: 0.0,
            push: 0.0,
            pull: 0.0,
            on: true,
            solo: false,
            solo_safe: false,
            before_fader_listen: false,
            after_fader_listen: false,
            listen_gains: [0.0; 3],
            master_1: true,
            master_2: true,
            subs: [false; SUBS],
            group_control_amplifier: 0,
            auxiliary_sends: [AuxiliarySend { level_decibels: AUXILIARY_RANGE[0], before_fader: false, on: true, pan: None, rear: 0.0 }; AUXILIARIES],
            tracks: TrackSend::default(),
            auxiliary_places: [(0.0, 0.0); AUXILIARIES],
            peak: Vec::new(),
            coefficients: [0.0; COEFFICIENT_COUNT],
            sensitivity_gain: 1.0,
            inputs: second_input::Inputs::new(),
            playback: replay::Playback::default(),
            fader_is_open: true,
        }
    }
    /// Gives the gain after the fader: the fader × CHANNEL ON. Why: the bus coefficients and the meter use it.
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_decibels) } else { 0.0 }
    }
    /// Gives the coefficient of each bus when no strip is soloed. Why: the tests and callers without SOLO use it.
    pub fn coefficients(&self) -> [f64; COEFFICIENT_COUNT] {
        self.coefficients_with(false)
    }
    /// Gives the coefficient of each bus: [0, 1] master L / R from the left / right shares, [2 … 9] sub 1 … 8,
    /// [10 … 17] auxiliary 1 … 8 (from the mono sum).
    ///
    /// `any_solo`: a strip is soloed in place. Then a strip that is neither soloed nor solo safe is muted on MASTER and
    /// SUB. Its AUXILIARY sends stay.
    ///
    /// Why: the worker ramps each coefficient to this target.
    pub fn coefficients_with(&self, any_solo: bool) -> [f64; COEFFICIENT_COUNT] {
        self.coefficients_with_amplifier(any_solo, 1.0)
    }
    /// The same as `coefficients_with`, with the gain `amplifier_gain` of the strip's GCA master on the fader: MASTER, SUB and the
    /// post-fader sends follow it; the pre-fader sends do not (as a VCA (Voltage Controlled Amplifier)). Why: the worker mixes with it.
    pub fn coefficients_with_amplifier(&self, any_solo: bool, amplifier_gain: f64) -> [f64; COEFFICIENT_COUNT] {
        self.coefficients_after_fader(any_solo, self.post() * amplifier_gain, &before_fader_rule::RULES_AT_THE_START)
    }
    /// The same as `coefficients_with_amplifier`, with the PRE rule of each AUXILIARY master (before_fader_rule.rs): a PRE-FADER
    /// send is × CHANNEL ON, and by its rule also cut while the fader is closed or open. Why: the tests of the rule use it.
    pub fn coefficients_with_rules(&self, any_solo: bool, amplifier_gain: f64, rules: &[BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT] {
        self.coefficients_after_fader(any_solo, self.post() * amplifier_gain, rules)
    }
    /// Gives the coefficients with `post_fader_gain` for what is after the fader, and the PRE rule of each AUXILIARY
    /// master for the PRE-FADER sends. Why: with the POST FADER INSERT in, the fader is already on the signal that comes
    /// back, so the worker asks with 1.
    fn coefficients_after_fader(&self, any_solo: bool, post_fader_gain: f64, rules: &[BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT] {
        let bus = if any_solo && !self.solo && !self.solo_safe { 0.0 } else { post_fader_gain };
        let (gain_left, gain_right) = pan_law(self.pan);
        let mut coefficients = [0.0; COEFFICIENT_COUNT];
        coefficients[0] = if self.master_1 { gain_left * bus } else { 0.0 };
        coefficients[1] = if self.master_2 { gain_right * bus } else { 0.0 };
        for (sub_index, on) in self.subs.iter().enumerate() {
            coefficients[2 + sub_index] = if *on { if sub_index % 2 == 0 { gain_left * bus } else { gain_right * bus } } else { 0.0 };
        }
        for (auxiliary_index, send) in self.auxiliary_sends.iter().enumerate() {
            let send_point_gain = if send.before_fader { before_fader_gain(rules[auxiliary_index], self.on, self.fader_is_open) } else { post_fader_gain };
            coefficients[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index] = if send.live() { auxiliary_gain(send.level_decibels) * send_point_gain } else { 0.0 };
        }
        coefficients
    }
    /// Tells which of its sends and returns are switched in, by slot. Why: the wiring and the worker ask it.
    fn switches(&self) -> [bool; INSERT_SLOTS] {
        [self.inserts[0], self.inserts[1], self.point, self.before_equaliser, self.after_fader]
    }
}

/// The number of sub-groups (M473): eight summing points.
pub const GROUPS: usize = 8;

/// The settings and the meter of one sub-group (one M473).
///
/// Why: POST changes it, the save keeps it, and the worker mixes it in each block.
#[derive(Clone)]
pub struct Group {
    /// The id of the flow added beside SUB n ("": SUB n only).
    pub flow: String,
    /// The last known name of that flow.
    pub label: String,
    /// The number of channels of the flow when it opened (0: not open).
    pub channels: usize,
    /// EQUALISER, COMPRESSOR switched in (on the folded stereo). Both are in from the start (their modules are the groups' own).
    pub inserts: [bool; 2],
    /// The INSERT point is in (after the COMPRESSOR, before the level).
    pub point: bool,
    /// The label of the return while a signal comes back ("" if not).
    pub insert_label: String,
    /// The fader, decibels (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_decibels: f64,
    /// The ON key.
    pub on: bool,
    /// Assigned to MASTER 1 (left).
    pub master_1: bool,
    /// Assigned to MASTER 2 (right).
    pub master_2: bool,
    /// The sends to AUXILIARY 1 … 8.
    pub auxiliary_sends: [AuxiliarySend; AUXILIARIES],
    /// Where each send sits now: (pan, rear). The worker ramps from here.
    auxiliary_places: [(f64, f64); AUXILIARIES],
    /// The peak of each channel after the level, for the meter.
    peak: Vec<f32>,
    /// The coefficients now (ramped to their targets).
    coefficients: [f64; COEFFICIENT_COUNT],
    /// The level is open (on_air.rs `stays_open`; `before_fader_rule::update_open_faders` sets it).
    pub fader_is_open: bool,
}

impl Group {
    /// Makes a sub-group with the defaults: no flow, 0 decibels, ON, M1 and M2, EQUALISER and COMPRESSOR in. Why: the rack starts so.
    pub fn new() -> Group {
        Group { flow: String::new(), label: String::new(), channels: 0, inserts: [true; 2], point: false, insert_label: String::new(), level_decibels: 0.0, on: true, master_1: true, master_2: true,
            auxiliary_sends: [AuxiliarySend { level_decibels: AUXILIARY_RANGE[0], before_fader: false, on: true, pan: None, rear: 0.0 }; AUXILIARIES], auxiliary_places: [(0.0, 0.0); AUXILIARIES], peak: Vec::new(), coefficients: [0.0; COEFFICIENT_COUNT], fader_is_open: true }
    }
    /// Gives the gain after the level: the level × ON. Why: the bus coefficients and the meter use it.
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_decibels) } else { 0.0 }
    }
    /// Gives the coefficient of each bus: the masters from the left / right of the fold at the level (no pan), the auxes
    /// from its mono sum. A group never goes onto the subs. Why: the worker ramps each coefficient to this target.
    pub fn coefficients(&self) -> [f64; COEFFICIENT_COUNT] {
        self.coefficients_with_rules(&before_fader_rule::RULES_AT_THE_START)
    }
    /// The same as `coefficients`, with the PRE rule of each AUXILIARY master (before_fader_rule.rs); the level of the group
    /// is its fader. Why: the worker mixes with it.
    pub fn coefficients_with_rules(&self, rules: &[BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT] {
        let post_level_gain = self.post();
        let mut coefficients = [0.0; COEFFICIENT_COUNT];
        coefficients[0] = if self.master_1 { post_level_gain } else { 0.0 };
        coefficients[1] = if self.master_2 { post_level_gain } else { 0.0 };
        for (auxiliary_index, send) in self.auxiliary_sends.iter().enumerate() {
            let send_point_gain = if send.before_fader { before_fader_gain(rules[auxiliary_index], self.on, self.fader_is_open) } else { post_level_gain };
            coefficients[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index] = if send.live() { auxiliary_gain(send.level_decibels) * send_point_gain } else { 0.0 };
        }
        coefficients
    }
}

/// The same as `Group::new`.
impl Default for Group {
    fn default() -> Group {
        Group::new()
    }
}

/// The same as `Strip::new`.
impl Default for Strip {
    fn default() -> Strip {
        Strip::new()
    }
}

/// An AUXILIARY master (M479): its level, ON and the PRE rule of the sends into its bus.
///
/// Why: the user asked for it (user, 2026-12-09: "aux 1234 need an M479 aux summing module").
#[derive(Clone, Copy)]
pub struct AuxiliaryMaster {
    /// The level, decibels (`AUXILIARY_RANGE`; the bottom is off).
    pub level_decibels: f64,
    /// The ON key.
    pub on: bool,
    /// When the PRE-FADER sends into this bus are cut (before_fader_rule.rs).
    pub before_fader_rule: BeforeFaderRule,
}
impl AuxiliaryMaster {
    /// Gives the gain of the AUXILIARY master: the level × ON. Why: the worker ramps each AUXILIARY to it.
    pub fn gain(&self) -> f64 {
        if self.on { auxiliary_gain(self.level_decibels) } else { 0.0 }
    }
}
/// The AUXILIARY master at the start: 0 decibels, ON, the PRE-FADER sends cut by CHANNEL ON alone.
pub(crate) const AUXILIARY_MASTER_START: AuxiliaryMaster = AuxiliaryMaster { level_decibels: 0.0, on: true, before_fader_rule: BeforeFaderRule::ChannelOn };

/// A GCA master (M470G): its level and ON, a gain on the fader of each strip assigned to it.
///
/// Why: the user asked for it (user, 2026-12-13: "this is assigning it to a GCA.... there should be 8 GCA to start").
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GroupControlAmplifier {
    /// The fader, decibels (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_decibels: f64,
    /// The ON key. Off mutes each strip on the GCA.
    pub on: bool,
}
impl GroupControlAmplifier {
    /// Gives the gain of the GCA: the level × ON (−80 decibels is off). Why: the worker multiplies the strips' faders by it.
    pub fn gain(&self) -> f64 {
        if self.on { fader_gain(self.level_decibels) } else { 0.0 }
    }
}
/// The GCA master at the start: 0 decibels, ON (a strip on it sounds as before).
pub(crate) const GROUP_CONTROL_AMPLIFIER_START: GroupControlAmplifier = GroupControlAmplifier { level_decibels: 0.0, on: true };
/// Gives the gain of strip `strip`'s GCA (1 for none). Why: the worker and the meter.
pub(crate) fn group_control_amplifier_gain(amplifiers: &[GroupControlAmplifier; GROUP_CONTROL_AMPLIFIERS], strip: &Strip) -> f64 {
    if strip.group_control_amplifier == 0 { 1.0 } else { amplifiers.get(strip.group_control_amplifier - 1).map_or(1.0, GroupControlAmplifier::gain) }
}

/// The state of the whole rack. Why: the API, the save, the inserts and the worker share it under one lock.
#[derive(Clone)]
struct Rack {
    auxiliary_masters: [AuxiliaryMaster; AUXILIARIES],
    /// The GCA masters (M470G).
    group_control_amplifiers: [GroupControlAmplifier; GROUP_CONTROL_AMPLIFIERS],
    /// The gains of the AUXILIARY masters now (ramped).
    auxiliary_gains: [f64; AUXILIARIES],
    strips: Vec<Strip>,
    groups: Vec<Group>,
    bus_peak: [Vec<f32>; 3],
    /// The levels of each channel of AUXILIARY 1 … 8 after its master: two channels, or six. `bus_peak` has their mono fold.
    auxiliary_peak: [Vec<f32>; AUXILIARIES],
    outputs: [Option<Arc<MxlFlow>>; 3],
    /// REPLAY is on (replay.rs). Never saved: after a restart every strip is live.
    replay_on: bool,
    /// The mode of SOLO: solo in place (true), or SOLO only feeds the monitor.
    solo_in_place: bool,
    /// The place of each strip that PFL takes, one choice for the console.
    listen_point: ListenPoint,
    /// The PFL and AFL transmitters, and their levels.
    listen_outputs: [Option<Arc<MxlFlow>>; 2],
    listen_peak: [Vec<f32>; 2],
    /// The summing outputs that the rack made on demand (SUB 1 … 8, AUXILIARY 1 … 8).
    summing_outputs: [Option<Arc<MxlFlow>>; SUMMING_OUTPUTS],
    /// The insert sends of each strip (EQUALISER, COMPRESSOR, INSERT), then of each sub-group (at STRIPS + the group index).
    sends: Vec<[Option<Arc<MxlFlow>>; INSERT_SLOTS]>,
    /// The track busses: their levels, the direct feeds and their outputs (tracks.rs).
    tracks: tracks::TrackDesk,
    /// What is on air now, worked out from the whole path (on_air.rs).
    on_air: on_air::OnAir,
    error: String,
}

/// Gives the state of the rack. Why: one state for the API and the worker thread.
fn rack() -> &'static Mutex<Rack> {
    static RACK: OnceLock<Mutex<Rack>> = OnceLock::new();
    RACK.get_or_init(|| Mutex::new(Rack::new()))
}

impl Rack {
    /// Makes a rack with the defaults: STRIPS (128) new strips, eight new sub-groups, the AUXILIARY masters at 0 decibels, no flows.
    ///
    /// Why: `rack` starts with it, and the tests of the reply build their own rack with it.
    fn new() -> Rack {
        Rack { auxiliary_masters: [AUXILIARY_MASTER_START; AUXILIARIES], group_control_amplifiers: [GROUP_CONTROL_AMPLIFIER_START; GROUP_CONTROL_AMPLIFIERS], auxiliary_gains: [1.0; AUXILIARIES], strips: (0..STRIPS).map(|_| Strip::new()).collect(), groups: (0..GROUPS).map(|_| Group::new()).collect(), bus_peak: Default::default(), auxiliary_peak: Default::default(), outputs: Default::default(), replay_on: false, solo_in_place: SOLO_IN_PLACE_AT_START, listen_point: Default::default(), listen_outputs: Default::default(), listen_peak: Default::default(), summing_outputs: Default::default(), sends: (0..STRIPS + GROUPS).map(|_| Default::default()).collect(), tracks: tracks::TrackDesk::new(), on_air: on_air::OnAir::new(STRIPS), error: String::new() }
    }
}

/// Which INTERCOM talk flows (wbs-coms-aux1 … 4) the worker reads now. Why: the signal path of the AUXILIARY lists only the
/// talk that reaches the bus. The worker sets it; `status` gives it as `aux_masters[k].talk`.
static TALK: [AtomicBool; AUXILIARIES] = [const { AtomicBool::new(false) }; AUXILIARIES];

/// The revision of the flows and the inserts. Why: POST adds 1 at a change, and the worker then opens the new flows.
static REVISION: AtomicU64 = AtomicU64::new(0);

/// Gives each peak in dBFS, to 0.1 decibels (−120 for silence). Why: GET /api/faders shows the levels in dBFS.
fn peaks_in_decibels(peaks: &[f32]) -> Vec<f64> {
    peaks.iter().map(|peak| if *peak > 1e-6 { (20.0 * peak.log10() as f64 * 10.0).round() / 10.0 } else { -120.0 }).collect()
}

/// Gives the GET /api/faders reply: the channels, the groups, the AUXILIARY masters, the buses, the summing outputs and the
/// error.
///
/// Why: the face polls it, and the signal path and the parameters read it.
pub fn status() -> Value {
    // The audio thread waits for this lock: it is held for the copy only, and the text is built after that.
    let state = lock(rack()).clone();
    let reply = reply_with(&state, &tone::found());
    serde_json::to_value(reply).unwrap_or_default()
}

/// Gives the typed reply of rack `state` (types.rs) with no tone marks. Why: the tests check its JSON.
#[cfg(test)]
fn reply(state: &Rack) -> types::Faders {
    reply_with(state, &tone::Found::default())
}

/// Gives the typed reply of rack `state` with the tone marks `marks` (tone.rs). Why: `status` gives the marks of the
/// last look; the tests give their own.
fn reply_with(state: &Rack, marks: &tone::Found) -> types::Faders {
    let auxiliary_replies = |sends: &[AuxiliarySend; AUXILIARIES]| sends.iter().map(|send| types::Auxiliary { level_decibels: send.level_decibels, before_fader: send.before_fader, on: send.on, pan: send.pan, rear: send.rear }).collect::<Vec<_>>();
    let channels = state
        .strips
        .iter()
        .enumerate()
        .map(|(strip_index, strip)| {
            let width = if strip.stereo { 2 } else { 1 };
            let mut levels = peaks_in_decibels(&strip.peak);
            levels.resize(width, -120.0);
            types::FaderChannel {
                channel: strip_index + 1, stereo: strip.stereo, flow: strip.flow.clone(), label: strip.label.clone(), sensitivity_decibels: strip.sensitivity_decibels, equaliser: strip.inserts[0], compressor: strip.inserts[1],
                equaliser_module: insert_module(strip_index, 0), compressor_module: insert_module(strip_index, 1), insert: strip.point, insert_send: insert_send_flow(strip_index), insert_return: insert_return_flow(strip_index), insert_label: strip.insert_label.clone(),
                before_equaliser_insert: strip.before_equaliser, before_equaliser_send: before_equaliser_send_flow(strip_index), before_equaliser_return: before_equaliser_return_flow(strip_index), before_equaliser_label: strip.before_equaliser_label.clone(),
                after_fader_insert: strip.after_fader, after_fader_send: after_fader_send_flow(strip_index), after_fader_return: after_fader_return_flow(strip_index), after_fader_label: strip.after_fader_label.clone(),
                level_decibels: strip.level_decibels, pan: strip.pan, push: strip.push, pull: strip.pull, on: strip.on, solo: strip.solo, solo_safe: strip.solo_safe, before_fader_listen: strip.before_fader_listen, after_fader_listen: strip.after_fader_listen, master_1: strip.master_1, master_2: strip.master_2, subs: strip.subs.to_vec(), gca: strip.group_control_amplifier, auxiliary_sends: auxiliary_replies(&strip.auxiliary_sends), dbfs: levels, tracks: strip.tracks.assigned.numbers(), track_pan: strip.tracks.pan, fader_open: strip.fader_is_open, inputs: second_input::reply(strip), playback: replay::reply(strip),
                on_air: state.on_air.strips.get(strip_index).copied().unwrap_or(false),
                tone: !marks.strip(strip_index).is_empty(), tone_from: marks.strip(strip_index).to_string(),
            }
        })
        .collect();
    let bus = |bus_index: usize| {
        let mut levels = peaks_in_decibels(&state.bus_peak[bus_index]);
        levels.resize(OUTPUTS[bus_index].2, -120.0);
        types::Bus { flow: OUTPUTS[bus_index].0.to_string(), dbfs: levels, channel_dbfs: None }
    };
    // A listen bus is in the reply only while its flow is there: the face lights no key for a bus that is not.
    let listen_bus = |place: usize| {
        state.listen_outputs[place].as_ref().map(|_| {
            let mut levels = peaks_in_decibels(&state.listen_peak[place]);
            levels.resize(LISTEN_OUTPUTS[place].2, -120.0);
            types::Bus { flow: LISTEN_OUTPUTS[place].0.to_string(), dbfs: levels, channel_dbfs: None }
        })
    };
    let summing_outputs = (0..SUMMING_OUTPUTS)
        .filter(|output_index| state.summing_outputs[*output_index].is_some())
        .map(|output_index| {
            let (flow, label) = summing_output(output_index);
            types::SumOut { flow, label, bus: if output_index < SUBS { types::OutBus::Sub } else { types::OutBus::Aux }, number: if output_index < SUBS { output_index + 1 } else { output_index - SUBS + 1 } }
        })
        .collect();
    let groups = state
        .groups
        .iter()
        .enumerate()
        .map(|(group_index, group)| {
            let mut levels = peaks_in_decibels(&group.peak);
            levels.resize(if group.flow.is_empty() { 1 } else { group.channels.max(1) }, -120.0);
            types::Group {
                group: group_index + 1, sub: group_index + 1, flow: group.flow.clone(), label: if group.flow.is_empty() { format!("SUB {}", group_index + 1) } else { group.label.clone() }, channels: if group.flow.is_empty() { 1 } else { group.channels },
                equaliser: group.inserts[0], compressor: group.inserts[1], equaliser_module: group_insert_module(group_index, 0), compressor_module: group_insert_module(group_index, 1), insert: group.point, insert_send: group_insert_send_flow(group_index), insert_return: group_insert_return_flow(group_index), insert_label: group.insert_label.clone(),
                level_decibels: group.level_decibels, on: group.on, master_1: group.master_1, master_2: group.master_2, auxiliary_sends: auxiliary_replies(&group.auxiliary_sends), dbfs: levels, fader_open: group.fader_is_open, on_air: state.on_air.groups[group_index],
                tone: !marks.group(group_index).is_empty(), tone_from: marks.group(group_index).to_string(),
            }
        })
        .collect();
    let widths = auxiliary_widths(&state.groups);
    let auxiliary_channels = state.auxiliary_peak.iter().zip(widths).map(|(peak, width)| {
        let mut levels = peaks_in_decibels(peak);
        levels.resize(width, -120.0);
        levels
    });
    let auxiliary_bus = types::Bus { channel_dbfs: Some(auxiliary_channels.collect()), ..bus(2) };
    let auxiliary_masters = state.auxiliary_masters.iter().zip(&TALK).zip(widths).map(|((master, talk), channels)| types::AuxiliaryMaster { level_decibels: master.level_decibels, on: master.on, talk: talk.load(Ordering::Relaxed), channels, before_fader_rule: master.before_fader_rule }).collect();
    let group_control_amplifiers = state.group_control_amplifiers.iter().enumerate().map(|(amplifier_index, amplifier)| types::Gca { gca: amplifier_index + 1, level_decibels: amplifier.level_decibels, on: amplifier.on, strips: state.strips.iter().enumerate().filter(|(_, strip)| strip.group_control_amplifier == amplifier_index + 1).map(|(strip_index, _)| strip_index + 1).collect() }).collect();
    types::Faders { channels, groups, auxiliary_masters, group_control_amplifiers, buses: types::Buses { master: bus(0), sub: bus(1), auxiliary: auxiliary_bus, before_fader_listen: listen_bus(listen::BEFORE_FADER), after_fader_listen: listen_bus(listen::AFTER_FADER) }, summing_outputs, error: state.error.clone(), listen_point: state.listen_point, solo_in_place: state.solo_in_place, listen_clear: any_listen_key(&state.strips), listen: listen::triggers(&state.strips, state.solo_in_place), tracks: tracks::replies(state), track_feeds: tracks::feed_replies(state), replay: replay::status(state.replay_on, &state.strips), on_air: state.on_air.any, tone: tone::on_console(&tone::to_close(state, marks)) }
}

/// Gives the devices of the rack (GET /api/plugins): the 128 M470F channels, the eight M473 sub-groups, then the
/// buses MASTER, PFL, AFL, SUB 1 … 8, AUXILIARY 1 … 8 (with its M479), then the eight M470G group control amplifiers.
///
/// Why: the host lists each device of each plugin. It is fast: it only reads a copy of the rack.
pub fn devices() -> Vec<wbs_plugin::Device> {
    // The audio thread waits for this lock: it is held for the copy only.
    let state = lock(rack()).clone();
    devices_of(&state)
}

/// Gives the devices of the rack `state`. Why: `devices` calls it with a copy.
fn devices_of(state: &Rack) -> Vec<wbs_plugin::Device> {
    use wbs_plugin::Device;
    let sends = |slot: usize| -> Vec<String> { state.sends.get(slot).map(|slot_sends| slot_sends.iter().flatten().map(|flow| flow.flow_id.clone()).collect()).unwrap_or_default() };
    let endpoints_for = |id: &str| vec![format!("/api/faders#{id}")];
    let mut listed = Vec::new();
    for (strip_index, strip) in state.strips.iter().enumerate() {
        let mut reads: Vec<String> = Vec::new();
        if strip.has_source() {
            reads.extend(Some(strip.source().to_string()).filter(|source| !source.is_empty()));
            reads.extend((0..2).filter(|insert_index| strip.inserts[*insert_index]).map(|insert_index| rack_out(&insert_module(strip_index, insert_index))));
        }
        for (switched, slot) in [(strip.before_equaliser, BEFORE_EQUALISER_SLOT), (strip.point, BEFORE_FADER_SLOT), (strip.after_fader, AFTER_FADER_SLOT)] {
            if switched {
                reads.push(Slot::Strip(strip_index).return_flow(slot));
            }
        }
        let id = format!("ch{}", strip_index + 1);
        listed.push(Device {
            label: format!("M470F CH {}", strip_index + 1),
            kind: "channel".into(),
            on: strip.on,
            writes: sends(strip_index),
            reads,
            endpoints: endpoints_for(&id),
            // `input_places`: one input place, listed also while nothing is connected (XTM (Ward-Beck XTM console) issue 260)
            extra: json!({"input_places": 1, "level_db": strip.level_decibels, "pan": strip.pan, "solo": strip.solo, "solo_safe": strip.solo_safe, "pfl": strip.before_fader_listen, "afl": strip.after_fader_listen, "m1": strip.master_1, "m2": strip.master_2, "subs": strip.subs, "filt": strip.inserts[0], "comp": strip.inserts[1], "ins": strip.point, "ins_pre_eq": strip.before_equaliser, "ins_post": strip.after_fader}),
            id,
        });
    }
    for (group_index, group) in state.groups.iter().enumerate() {
        let mut reads: Vec<String> = Vec::new();
        if !group.flow.is_empty() {
            reads.push(group.flow.clone());
        }
        reads.extend((0..2).filter(|insert_index| group.inserts[*insert_index]).map(|insert_index| rack_out(&group_insert_module(group_index, insert_index))));
        if group.point {
            reads.push(group_insert_return_flow(group_index));
        }
        let id = format!("sg{}", group_index + 1);
        listed.push(Device {
            label: format!("M473 SUB-GROUP {}", group_index + 1),
            kind: "bus".into(),
            on: group.on,
            writes: sends(STRIPS + group_index),
            reads,
            endpoints: endpoints_for(&id),
            extra: json!({"level_db": group.level_decibels, "m1": group.master_1, "m2": group.master_2, "channels": group.channels}),
            id,
        });
    }
    listed.push(Device {
        id: "master".into(),
        label: OUTPUTS[0].1.into(),
        kind: "bus".into(),
        on: state.outputs[0].is_some(),
        writes: vec![OUTPUTS[0].0.into()],
        endpoints: endpoints_for("master"),
        extra: json!({"channels": OUTPUTS[0].2}),
        ..Default::default()
    });
    for (place, (flow, label, channels)) in LISTEN_OUTPUTS.iter().enumerate() {
        let id = if place == listen::BEFORE_FADER { "pfl" } else { "afl" };
        listed.push(Device {
            id: id.into(),
            label: (*label).into(),
            kind: "bus".into(),
            on: state.listen_outputs[place].is_some(),
            writes: vec![(*flow).into()],
            endpoints: endpoints_for(id),
            extra: json!({"channels": channels}),
            ..Default::default()
        });
    }
    for output_index in 0..SUMMING_OUTPUTS {
        let (flow, label) = summing_output(output_index);
        let (bus, output_number) = if output_index < SUBS { (1, output_index + 1) } else { (2, output_index - SUBS + 1) };
        let mut writes = vec![OUTPUTS[bus].0.to_string()];
        if state.summing_outputs[output_index].is_some() {
            writes.push(flow.clone());
        }
        let id = if bus == 1 { format!("sub{output_number}") } else { format!("aux{output_number}") };
        let mut device = Device { label, kind: "bus".into(), on: state.outputs[bus].is_some(), writes, endpoints: endpoints_for(&id), extra: json!({"summing_out": flow, "open": state.summing_outputs[output_index].is_some()}), id, ..Default::default() };
        if bus == 2 {
            let master = state.auxiliary_masters[output_number - 1];
            device.on &= master.on;
            device.reads = vec![format!("wbs-coms-aux{output_number}")];
            device.extra["level_db"] = json!(master.level_decibels);
            device.endpoints.push(format!("/api/faders#aux_master{output_number}"));
        }
        listed.push(device);
    }
    // A GCA carries no audio. Its device names what its strips hear and the buses that they feed, so that its board has
    // meters. No strip on it: no flow.
    for (amplifier_index, amplifier) in state.group_control_amplifiers.iter().enumerate() {
        let on: Vec<usize> = (0..STRIPS).filter(|strip_index| state.strips[*strip_index].group_control_amplifier == amplifier_index + 1).collect();
        let mut reads: Vec<String> = Vec::new();
        for source in on.iter().map(|strip_index| state.strips[*strip_index].source().to_string()).filter(|source| !source.is_empty()) {
            if !reads.contains(&source) {
                reads.push(source);
            }
        }
        let feeds = |bus: fn(&Strip) -> bool| on.iter().any(|strip_index| bus(&state.strips[*strip_index]));
        let mut writes: Vec<String> = Vec::new();
        if feeds(|strip| strip.master_1 || strip.master_2) {
            writes.push(OUTPUTS[0].0.into());
        }
        if feeds(|strip| strip.subs.contains(&true)) {
            writes.push(OUTPUTS[1].0.into());
        }
        let id = format!("gca{}", amplifier_index + 1);
        listed.push(Device {
            label: format!("M470G GCA {}", amplifier_index + 1),
            kind: "gca".into(),
            on: amplifier.on && !on.is_empty(),
            writes,
            reads,
            endpoints: endpoints_for(&id),
            extra: json!({"level_db": amplifier.level_decibels, "strips": on.len()}),
            id,
        });
    }
    if state.tracks.output.is_some() {
        let singles = state.tracks.singles.iter().flatten().map(|flow| flow.flow_id.clone());
        let writes = std::iter::once(TRACK_FLOW.to_string()).chain(singles).collect();
        listed.push(Device { id: "tracks".into(), label: format!("FADERS TRACK 1-{TRACKS}"), kind: "bus".into(), on: true, writes, endpoints: endpoints_for("tracks"), extra: json!({"channels": TRACKS}), ..Default::default() });
    }
    listed
}

/// Tells if `flow` is an output of the rack: a transmitter, a summing output or an insert send (wbs-faders-filt-<n>,
/// -comp-<n>, -ins-<n>, -gfilt-<n>, -gcomp-<n>, -gins-<n>).
///
/// Why: a strip or a sub-group must not take one of them (a loop). SUB n goes to M473 n directly, not over a flow.
fn own_out(flow: &str) -> bool {
    OUTPUTS.iter().chain(&LISTEN_OUTPUTS).any(|output| output.0 == flow)
        || (0..SUMMING_OUTPUTS).any(|output_index| summing_output(output_index).0 == flow)
        || tracks::is_track_output(flow)
        || (0..STRIPS).any(|strip_index| (0..INSERT_SLOTS).any(|slot| Slot::Strip(strip_index).send(slot) == flow))
        || (0..GROUPS).any(|group_index| (0..INSERT_SLOTS).any(|slot| !flow.is_empty() && Slot::Group(group_index).send(slot) == flow))
}

/// Applies a change to one send `send` (AUXILIARY n of a strip or a sub-group). Why: both have the same four sends.
fn apply_auxiliary_send(send: &mut AuxiliarySend, keys: body::SendKeys) {
    let body::SendKeys { level_decibels, before_fader, on, pan, follow, rear } = keys;
    if follow == Some(true) {
        send.pan = None;
    }
    if let Some(value) = pan {
        send.pan = Some(value);
    }
    if let Some(value) = rear {
        send.rear = value;
    }
    if let Some(level) = level_decibels {
        send.level_decibels = level;
    }
    if let Some(value) = before_fader {
        send.before_fader = value;
    }
    if let Some(value) = on {
        send.on = value;
    }
}

/// Applies a POST for one sub-group: its flow, level, ON, M1, M2, inserts. A changed insert is wired or let go after
/// the lock.
///
/// Why: `post` sends each `GroupSet` here.
fn post_group(body: GroupSet) {
    let group_index = body.group - 1;
    let mut switched = Vec::new();
    {
        let mut state = lock(rack());
        let group = &mut state.groups[group_index];
        if let Some(level) = body.level_decibels {
            group.level_decibels = level;
        }
        for (value, target) in [(body.on, &mut group.on), (body.master_1, &mut group.master_1), (body.master_2, &mut group.master_2)] {
            if let Some(value) = value {
                *target = value;
            }
        }
        for (insert_index, switch) in [body.equaliser, body.compressor].into_iter().enumerate() {
            if let Some(on) = switch {
                if group.inserts[insert_index] != on {
                    group.inserts[insert_index] = on;
                    switched.push((insert_index, on));
                }
            }
        }
        if let Some(on) = body.insert {
            if group.point != on {
                group.point = on;
                group.insert_label.clear();
                switched.push((2, on));
            }
        }
        if let Some(flow) = body.flow {
            if group.flow != flow {
                group.flow = flow;
                group.label.clear();
                group.channels = 0;
                group.peak.clear();
                REVISION.fetch_add(1, Ordering::AcqRel);
            }
        }
    }
    if !switched.is_empty() {
        REVISION.fetch_add(1, Ordering::AcqRel);
    }
    for (insert_index, on) in switched {
        link(Slot::Group(group_index), insert_index, on);
    }
}

/// Applies a POST for one strip: its flow, fader, PAN / PUSH / PICK, SENS, inserts, keys and SUB assigns. A changed
/// insert is wired or let go after the lock.
///
/// Why: `post` sends each `ChSet` here.
fn post_strip(body: ChannelSet) {
    let strip_index = body.channel - 1;
    let inserts = [body.equaliser, body.compressor, body.insert, body.before_equaliser_insert, body.after_fader_insert];
    let mut state = lock(rack());
    let was: [bool; INSERT_SLOTS] = std::array::from_fn(|insert_index| Slot::Strip(strip_index).wired(&state, insert_index));
    let rewire = body.stereo.is_some_and(|stereo| stereo != state.strips[strip_index].stereo);
    let strip = &mut state.strips[strip_index];
    if let Some(stereo) = body.stereo.filter(|_| rewire) {
        strip.stereo = stereo;
        strip.peak.clear();
        REVISION.fetch_add(1, Ordering::AcqRel);
    }
    if let Some(flow) = body.flow {
        if strip.flow != flow {
            strip.flow = flow;
            strip.label.clear();
            strip.peak.clear();
            REVISION.fetch_add(1, Ordering::AcqRel);
        }
    }
    if second_input::apply(strip, &body.inputs) {
        REVISION.fetch_add(1, Ordering::AcqRel);
    }
    if let Some(level) = body.level_decibels {
        strip.level_decibels = level;
    }
    if let Some(sensitivity) = body.sensitivity_decibels {
        strip.sensitivity_decibels = sensitivity;
    }
    let mut switched = false;
    for (insert_index, switch) in inserts.iter().enumerate() {
        if let Some(on) = *switch {
            let current = match insert_index {
                BEFORE_FADER_SLOT => &mut strip.point,
                BEFORE_EQUALISER_SLOT => &mut strip.before_equaliser,
                AFTER_FADER_SLOT => &mut strip.after_fader,
                _ => &mut strip.inserts[insert_index],
            };
            if *current != on {
                *current = on;
                switched = true;
            }
        }
    }
    for (switch, label) in [(body.insert, &mut strip.insert_label), (body.before_equaliser_insert, &mut strip.before_equaliser_label), (body.after_fader_insert, &mut strip.after_fader_label)] {
        if switch == Some(false) {
            label.clear();
        }
    }
    if switched {
        REVISION.fetch_add(1, Ordering::AcqRel);
    }
    for (value, target) in [(body.pan, &mut strip.pan), (body.push, &mut strip.push), (body.pull, &mut strip.pull)] {
        if let Some(value) = value {
            *target = value;
        }
    }
    for (value, target) in [(body.on, &mut strip.on), (body.solo, &mut strip.solo), (body.solo_safe, &mut strip.solo_safe), (body.before_fader_listen, &mut strip.before_fader_listen), (body.after_fader_listen, &mut strip.after_fader_listen), (body.master_1, &mut strip.master_1), (body.master_2, &mut strip.master_2)] {
        if let Some(value) = value {
            *target = value;
        }
    }
    if let Some(subs) = body.subs {
        strip.subs = subs.applied(strip.subs);
    }
    if let Some(amplifier) = body.gca {
        strip.group_control_amplifier = amplifier;
    }
    if let Some(assigns) = &body.tracks {
        tracks::apply_assigns(&mut strip.tracks.assigned, assigns);
    }
    if let Some(value) = body.track_pan {
        strip.tracks.pan = value;
    }
    // Wire or let go each insert whose switch or assignment changed. A channel that gets a flow takes its inserts.
    // A channel without a flow gives them back.
    let now: [bool; INSERT_SLOTS] = std::array::from_fn(|insert_index| Slot::Strip(strip_index).wired(&state, insert_index));
    drop(state);
    for slot in 0..INSERT_SLOTS {
        // A new width needs the send flows made again.
        if rewire && was[slot] && now[slot] {
            link(Slot::Strip(strip_index), slot, false);
            link(Slot::Strip(strip_index), slot, true);
        } else if was[slot] != now[slot] {
            link(Slot::Strip(strip_index), slot, now[slot]);
        }
    }
}

/// Sets the mode of SOLO. A change of the mode puts every SOLO key out, under the same lock.
///
/// Why: a SOLO that was lit to hear a channel in the monitor would otherwise cut every other channel from MASTER and SUB at
/// the moment solo in place goes on.
fn set_solo_mode(state: &mut Rack, solo_in_place: bool) {
    if state.solo_in_place != solo_in_place {
        state.strips.iter_mut().for_each(|strip| strip.solo = false);
        state.solo_in_place = solo_in_place;
    }
}

/// Tells if a SOLO, PFL or AFL key is in on some strip. Why: the SOLO CLEAR key of each monitor module lights from it.
fn any_listen_key(strips: &[Strip]) -> bool {
    strips.iter().any(|strip| strip.solo || strip.before_fader_listen || strip.after_fader_listen)
}

/// Puts every SOLO, PFL and AFL key out. SOLO SAFE and the SOLO mode stay. Why: SOLO CLEAR is one press, under one lock.
fn clear_listen_keys(strips: &mut [Strip]) {
    for strip in strips {
        (strip.solo, strip.before_fader_listen, strip.after_fader_listen) = (false, false, false);
    }
}

/// Applies POST /api/faders: one sub-group (`group`), one AUXILIARY master (`aux_master`), or one strip (`ch`) or one of its
/// AUXILIARY sends (`ch` + `aux`). Saves, then gives the status.
///
/// Why: the face, the parameters (IS-07, IS-12, the API card, LOGIC) and scripts change the rack through it. The body
/// is read into its typed form first (body.rs), so the schema of the face holds every key that is read.
pub fn post(body: &Map<String, Value>) -> Result<Value, String> {
    match body::parse(body)? {
        FadersPost::ListenPoint(setting) => lock(rack()).listen_point = setting.listen_point,
        FadersPost::SoloMode(setting) => set_solo_mode(&mut lock(rack()), setting.solo_in_place),
        FadersPost::ListenClear(setting) => {
            if setting.listen_clear {
                clear_listen_keys(&mut lock(rack()).strips);
            }
        }
        FadersPost::ToneOff(setting) => tone::tone_off(setting.tone_off),
        FadersPost::Group(setting) => post_group(setting),
        FadersPost::GroupAuxiliary(setting) => apply_auxiliary_send(&mut lock(rack()).groups[setting.group - 1].auxiliary_sends[setting.auxiliary - 1], body::SendKeys { level_decibels: setting.level_decibels, before_fader: setting.before_fader, on: setting.on, pan: setting.pan, follow: setting.follow, rear: setting.rear }),
        FadersPost::AuxiliaryMaster(setting) => {
            let mut state = lock(rack());
            let master = &mut state.auxiliary_masters[setting.auxiliary_master - 1];
            if let Some(level) = setting.level_decibels {
                master.level_decibels = level;
            }
            if let Some(value) = setting.on {
                master.on = value;
            }
            if let Some(rule) = setting.before_fader_rule {
                master.before_fader_rule = rule;
            }
        }
        FadersPost::Gca(setting) => {
            let mut state = lock(rack());
            let amplifier = &mut state.group_control_amplifiers[setting.gca - 1];
            if let Some(level) = setting.level_decibels {
                amplifier.level_decibels = level;
            }
            if let Some(value) = setting.on {
                amplifier.on = value;
            }
        }
        FadersPost::ChannelAuxiliary(setting) => apply_auxiliary_send(&mut lock(rack()).strips[setting.channel - 1].auxiliary_sends[setting.auxiliary - 1], body::SendKeys { level_decibels: setting.level_decibels, before_fader: setting.before_fader, on: setting.on, pan: setting.pan, follow: setting.follow, rear: setting.rear }),
        FadersPost::Channel(setting) => {
            second_input::refuse_empty_pick(&lock(rack()).strips[setting.channel - 1], &setting.inputs)?;
            replay::apply_set(&mut lock(rack()).strips[setting.channel - 1], setting.replay_set);
            post_strip(setting)
        }
        FadersPost::Replay(setting) => replay::switch(&setting)?,
        FadersPost::Track(setting) => {
            let mut state = lock(rack());
            let master = &mut state.tracks.masters[setting.track - 1];
            if let Some(level) = setting.level_decibels {
                master.level_decibels = level;
            }
            if let Some(value) = setting.on {
                master.on = value;
            }
        }
        FadersPost::TrackFeed(setting) => {
            let mut state = lock(rack());
            let feed = &mut state.tracks.feeds[setting.feed - 1];
            if let Some(assigns) = &setting.tracks {
                tracks::apply_assigns(&mut feed.assigned, assigns);
            }
            if let Some(flow) = setting.flow {
                if feed.flow != flow {
                    feed.flow = flow;
                    REVISION.fetch_add(1, Ordering::AcqRel);
                }
            }
        }
    }
    before_fader_rule::update_open_faders(&mut lock(rack()));
    // What is on air follows each change at once; its tallies are set on their own thread, not under the lock.
    on_air::follow(&mut lock(rack()));
    save();
    Ok(status())
}

/// Set when the rack started. Why: `start` must run only once.
static STARTED: OnceLock<()> = OnceLock::new();

/// Starts the rack: it restores the saved settings, starts the worker thread, and wires the saved inserts again.
/// A second call does nothing.
///
/// Why: plugin.rs calls it when the MXL engine is up, so that the rack receives and transmits again as it was saved.
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    restore();
    // The saved rack is on air or not from the start, also with no page open.
    on_air::start_tallies(on_air::set_tally);
    on_air::tell_all(&mut lock(rack()));
    tone::start();
    wbs_rackio::manifest::register("faders", mix_manifest::manifests);
    wbs_rackio::manifest::register_anc("faders", replay::strips_for_the_recorder);
    REVISION.fetch_add(1, Ordering::AcqRel);
    std::thread::Builder::new().name("faders".into()).spawn(worker).ok();
    // Wire the saved inserts (and the sends of the INSERT points) to their modules again, 2 s later, when the racks are up.
    wbs_plugin::spawn_named("faders-inserts", || {
        std::thread::sleep(Duration::from_secs(2));
        let on: Vec<(Slot, usize)> = {
            let state = lock(rack());
            (0..STRIPS).map(Slot::Strip).chain((0..GROUPS).map(Slot::Group)).flat_map(|slot| (0..INSERT_SLOTS).map(move |insert_index| (slot, insert_index))).filter(|&(slot, insert_index)| slot.wired(&state, insert_index)).collect()
        };
        for (slot, insert_index) in on {
            link(slot, insert_index, true);
        }
    });
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
