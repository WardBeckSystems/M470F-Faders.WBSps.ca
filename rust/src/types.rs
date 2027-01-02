// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed GET /api/faders reply (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the face (web/faders.ts) reads this reply. These structs give its JSON (JavaScript Object Notation) Schema (`schema/faders.schema.json`,
//! written by the test `schema_is_current`), and the XTM (Ward-Beck XTM console) makes the TypeScript types of the face from that file
//! (XTM tools/gen-types.mjs → web/api-types.ts). A field renamed here then fails `npx tsc --noEmit` in the XTM.
//!
//! The JSON is the same as the `json!` reply before: the same keys in the same order (serde_json preserve_order).
//! The test `same_json_as_before` checks it.
//!
//! The names of the structs are the names of the TypeScript types.

use schemars::JsonSchema;
use serde::Serialize;

/// One auxiliary send of a strip or a sub-group. Why: the auxiliary keys and knobs of the M470A and the M473 draw from it.
#[derive(Serialize, JsonSchema)]
#[serde(rename = "Aux")]
pub struct Auxiliary {
    /// The send level, decibels (−60 = OFF … +10).
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    /// PRE: before the fader (still × channel ON).
    #[serde(rename = "pre")]
    pub before_fader: bool,
    /// The ON key of the send (off = silent).
    pub on: bool,
    /// The send's own PAN (−1 … +1), or null: the send follows the channel PAN.
    pub pan: Option<f64>,
    /// In a 5.1 bus: 0 front … 1 surrounds.
    pub rear: f64,
}

/// One M470F channel. Why: the M470F draws itself from it.
#[derive(Serialize, JsonSchema)]
#[serde(rename = "FaderCh")]
pub struct FaderChannel {
    /// The channel number, 1 … 128.
    #[serde(rename = "ch")]
    pub channel: usize,
    pub stereo: bool,
    /// The MXL (Media eXchange Layer) flow of the channel ("" for none).
    pub flow: String,
    pub label: String,
    /// The SENSITIVITY trim of the input, decibels (−20 … +20).
    #[serde(rename = "sens_db")]
    pub sensitivity_decibels: f64,
    /// The equaliser insert is in.
    #[serde(rename = "filt")]
    pub equaliser: bool,
    /// The COMPRESSOR insert is in.
    #[serde(rename = "comp")]
    pub compressor: bool,
    /// The equaliser module of the channel (M462B.11 …).
    #[serde(rename = "filt_module")]
    pub equaliser_module: String,
    /// The COMPRESSOR module of the channel (M466 …).
    #[serde(rename = "comp_module")]
    pub compressor_module: String,
    /// The INSERT point is in (after the COMPRESSOR, before the fader).
    #[serde(rename = "ins")]
    pub insert: bool,
    /// The flow of the INSERT send.
    #[serde(rename = "ins_send")]
    pub insert_send: String,
    /// The ROUTER return of the INSERT point (`INS CH n`).
    #[serde(rename = "ins_ret")]
    pub insert_return: String,
    /// What comes back on the INSERT return ("" for nothing).
    #[serde(rename = "ins_label")]
    pub insert_label: String,
    /// The `PRE EQ INSERT` point is in (after SENSITIVITY, before the EQUALISER).
    #[serde(rename = "ins_pre_eq")]
    pub before_equaliser_insert: bool,
    /// The flow of the `PRE EQ INSERT` send.
    #[serde(rename = "ins_pre_eq_send")]
    pub before_equaliser_send: String,
    /// The ROUTER return of the `PRE EQ INSERT` point (`PRE EQ INS CH n`).
    #[serde(rename = "ins_pre_eq_ret")]
    pub before_equaliser_return: String,
    /// What comes back on the `PRE EQ INSERT` return ("" for nothing).
    #[serde(rename = "ins_pre_eq_label")]
    pub before_equaliser_label: String,
    /// The POST FADER INSERT point is in (after the fader, before the PAN and the assigns).
    #[serde(rename = "ins_post")]
    pub after_fader_insert: bool,
    /// The flow of the POST FADER INSERT send.
    #[serde(rename = "ins_post_send")]
    pub after_fader_send: String,
    /// The ROUTER return of the POST FADER INSERT point (`POST INS CH n`).
    #[serde(rename = "ins_post_ret")]
    pub after_fader_return: String,
    /// What comes back on the POST FADER INSERT return ("" for nothing).
    #[serde(rename = "ins_post_label")]
    pub after_fader_label: String,
    /// The fader, decibels (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    /// PAN: −1 left … +1 right.
    pub pan: f64,
    /// PUSH, the depth: −1 closer … +1 away.
    pub push: f64,
    /// PICK, the height (the field is still `pull`): −1 down … +1 up.
    pub pull: f64,
    /// Channel ON.
    pub on: bool,
    /// SOLO in place.
    pub solo: bool,
    /// SOLO SAFE: solo in place does not mute the channel.
    pub solo_safe: bool,
    /// PFL (pre-fader listen): the strip is on the PFL bus.
    #[serde(rename = "pfl")]
    pub before_fader_listen: bool,
    /// AFL (after-fader listen): the strip is on the AFL bus.
    #[serde(rename = "afl")]
    pub after_fader_listen: bool,
    /// The assign to MASTER 1 (left).
    #[serde(rename = "m1")]
    pub master_1: bool,
    /// The assign to MASTER 2 (right).
    #[serde(rename = "m2")]
    pub master_2: bool,
    /// SUB 1 … 8.
    pub subs: Vec<bool>,
    /// The GCA (Group Control Amplifier) the strip is on: 1 … 8, 0 for none.
    pub gca: usize,
    /// Auxiliary 1 … 4.
    #[serde(rename = "aux")]
    pub auxiliary_sends: Vec<Auxiliary>,
    /// The peak of each channel of the strip, dBFS (−120 for silence).
    pub dbfs: Vec<f64>,
    /// The track busses (multitrack outputs) of the channel, 1 … 32.
    pub tracks: Vec<usize>,
    /// PAN TO TRACK: the channel PAN shares the signal between the odd and the even tracks.
    pub track_pan: bool,
    /// The fader with its GCA is open (open from −75 decibels, closed below −78): the PRE rule of an M479 reads it.
    pub fader_open: bool,
    /// The two inputs: `input`, `input_in_use`, `second`, `trims_linked`, `fall_back`, `input_dbfs`, `inputs_on_air`.
    #[serde(flatten)]
    pub inputs: crate::second_input::InputsReply,
    /// REPLAY of the channel: `replay_set`, `replay`, `replay_flow`.
    #[serde(flatten)]
    pub playback: crate::replay::PlaybackReply,
    /// On air: the channel has a source and its gain reaches MASTER, straight or through a sub-group (on_air.rs).
    pub on_air: bool,
    /// Line-up tone is upstream of the strip (tone.rs, XTM issue 403).
    pub tone: bool,
    /// The generator of that tone ("": none).
    pub tone_from: String,
}

/// One M473 sub-group: a flow of any width, its level and ON onto M1 / M2 (folded to stereo) and the four auxiliary sends. Why:
/// the SUMMING tab draws it.
#[derive(Serialize, JsonSchema)]
pub struct Group {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// The SUB bus that the sub-group takes (the same number).
    pub sub: usize,
    /// The flow added beside the SUB bus ("" for none).
    pub flow: String,
    pub label: String,
    /// The number of channels of the flow (1 without a flow).
    pub channels: usize,
    /// The equaliser insert is in (M462B.31 …).
    #[serde(rename = "filt")]
    pub equaliser: bool,
    /// The COMPRESSOR insert is in (M466.31 …).
    #[serde(rename = "comp")]
    pub compressor: bool,
    #[serde(rename = "filt_module")]
    pub equaliser_module: String,
    #[serde(rename = "comp_module")]
    pub compressor_module: String,
    /// The INSERT point is in.
    #[serde(rename = "ins")]
    pub insert: bool,
    #[serde(rename = "ins_send")]
    pub insert_send: String,
    /// The ROUTER return of the INSERT point (`INS SG n`).
    #[serde(rename = "ins_ret")]
    pub insert_return: String,
    /// What comes back on the INSERT return ("" for nothing).
    #[serde(rename = "ins_label")]
    pub insert_label: String,
    /// The LEVEL, decibels.
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    pub on: bool,
    #[serde(rename = "m1")]
    pub master_1: bool,
    #[serde(rename = "m2")]
    pub master_2: bool,
    /// Auxiliary 1 … 4.
    #[serde(rename = "aux")]
    pub auxiliary_sends: Vec<Auxiliary>,
    /// The peak of each channel, dBFS.
    pub dbfs: Vec<f64>,
    /// The LEVEL is open (open from −75 decibels, closed below −78): the PRE rule of an M479 reads it.
    pub fader_open: bool,
    /// On air: its signal reaches MASTER (on_air.rs).
    pub on_air: bool,
    /// Line-up tone is on the flow of its own or on its INSERT return (tone.rs).
    pub tone: bool,
    /// The generator of that tone ("": none).
    pub tone_from: String,
}

/// An auxiliary master (M479). Why: the M479 face draws from it.
#[derive(Serialize, JsonSchema)]
#[serde(rename = "AuxMaster")]
pub struct AuxiliaryMaster {
    /// The level, decibels (−60 = OFF … +10).
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    pub on: bool,
    /// The INTERCOM talk into this auxiliary (wbs-coms-aux<n>) is read now.
    pub talk: bool,
    /// The width of the bus now: 2 (stereo) or 6 (5.1).
    pub channels: usize,
    /// The PRE rule, when the PRE-FADER sends into this bus are cut: "channel_on" (CHANNEL ON alone), "cut_when_closed"
    /// (also while the fader is closed) or "cut_when_open" (also while the fader is open).
    #[serde(rename = "pre_rule")]
    pub before_fader_rule: crate::before_fader_rule::BeforeFaderRule,
}

/// One transmitter of the rack and its levels. Why: the bus meters read it.
#[derive(Serialize, JsonSchema)]
pub struct Bus {
    pub flow: String,
    /// The peak of each channel, dBFS.
    pub dbfs: Vec<f64>,
    /// Of the auxiliaries alone: the peaks of the channels of each bus, dBFS. Two levels (left, right), or six (5.1).
    /// `dbfs` has one level for each bus, of its mono fold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_dbfs: Option<Vec<Vec<f64>>>,
}

/// The three transmitters of the rack. Why: GET gives MASTER, SUB and auxiliary by name.
#[derive(Serialize, JsonSchema)]
pub struct Buses {
    /// wbs-faders-master, 2 channels.
    pub master: Bus,
    /// wbs-faders-sub, 8 channels.
    pub sub: Bus,
    /// wbs-faders-aux, 4 channels.
    #[serde(rename = "aux")]
    pub auxiliary: Bus,
    /// wbs-faders-pfl, 2 channels: PFL (pre-fader listen). Absent until its flow is there.
    #[serde(rename = "pfl", skip_serializing_if = "Option::is_none")]
    pub before_fader_listen: Option<Bus>,
    /// wbs-faders-afl, 2 channels: AFL (after-fader listen). Absent until its flow is there.
    #[serde(rename = "afl", skip_serializing_if = "Option::is_none")]
    pub after_fader_listen: Option<Bus>,
}

/// The bus of a summing output. Why: the face tells SUB n from auxiliary n.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OutBus {
    Sub,
    Aux,
}

/// A summing output that the rack made on demand (wbs-faders-s<n>, wbs-faders-a<n>). Why: the face lists the outputs
/// that run now.
#[derive(Serialize, JsonSchema)]
pub struct SumOut {
    pub flow: String,
    pub label: String,
    pub bus: OutBus,
    /// SUB n or auxiliary n.
    #[serde(rename = "n")]
    pub number: usize,
}

/// A GCA master (M470G): one fader over every strip assigned to it. Why: the GCA rack of the SUMMING tab draws from it.
#[derive(Serialize, JsonSchema)]
pub struct Gca {
    /// The GCA number, 1 … 8.
    pub gca: usize,
    /// The level, decibels (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    pub on: bool,
    /// The strips on it, 1 … 128.
    pub strips: Vec<usize>,
}

/// The GET /api/faders reply. Why: the face polls it ten times a second.
#[derive(Serialize, JsonSchema)]
pub struct Faders {
    /// The 128 M470F channels.
    pub channels: Vec<FaderChannel>,
    /// The eight M473 sub-groups.
    pub groups: Vec<Group>,
    /// The four auxiliary masters (M479).
    #[serde(rename = "aux_masters")]
    pub auxiliary_masters: Vec<AuxiliaryMaster>,
    /// The eight GCA masters (M470G).
    #[serde(rename = "gcas")]
    pub group_control_amplifiers: Vec<Gca>,
    pub buses: Buses,
    /// The summing outputs now.
    #[serde(rename = "outs")]
    pub summing_outputs: Vec<SumOut>,
    pub error: String,
    /// Where PFL (pre-fader listen) takes each strip.
    #[serde(rename = "pfl_point")]
    pub listen_point: crate::ListenPoint,
    /// The mode of SOLO: true, solo in place (MASTER and SUB carry only the soloed and the safe strips); false, SOLO only
    /// feeds the monitor.
    pub solo_in_place: bool,
    /// A SOLO, PFL or AFL key is in on some channel: the lamp of SOLO CLEAR.
    pub listen_clear: bool,
    /// The triggers of the listen buses.
    pub listen: ListenTriggers,
    /// The 32 track busses (multitrack outputs).
    pub tracks: Vec<Track>,
    /// The eight direct track feeds (the strips of the M460 rack).
    pub track_feeds: Vec<TrackFeed>,
    /// REPLAY: on or off, the set, and the strips of the set that stay live.
    pub replay: crate::replay::ReplayReply,
    /// Any channel or sub-group is on air (on_air.rs).
    pub on_air: bool,
    /// A press of TONE OFF would change something, or tone is left on an INTERCOM talk (tone.rs).
    pub tone: bool,
}

/// The triggers of the listen buses: a solo input is the sound of a bus and a control signal that says "this bus is
/// active" (XTM issue 452). Why: the monitor modules, LOGIC and the control protocols act on them.
#[derive(Serialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListenTriggers {
    /// A PFL (pre-fader listen) key is in.
    #[serde(rename = "pfl")]
    pub before_fader: bool,
    /// An AFL (after-fader listen) key is in, or a SOLO key while SOLO only feeds the monitor.
    #[serde(rename = "afl")]
    pub after_fader: bool,
    /// Either bus has a key in.
    pub active: bool,
    /// A SOLO key is in while the console is in the solo in place mode. It moves no monitor.
    pub solo_in_place: bool,
}

/// One track bus (multitrack out). Why: the track keys and the track output controls draw from it.
#[derive(Serialize, JsonSchema)]
pub struct Track {
    /// TRACK 1 … 32.
    pub track: usize,
    /// The output level, decibels (−60 = OFF … +10).
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    /// false: the track output is cut.
    pub on: bool,
    /// The peak of the track, dBFS.
    pub dbfs: f64,
    /// The channels on the track.
    pub channels: Vec<usize>,
}

/// One direct track feed: a flow at unity gain onto tracks. Why: an M460 strip is not a channel of the rack.
#[derive(Serialize, JsonSchema)]
pub struct TrackFeed {
    /// Feed 1 … 8.
    pub feed: usize,
    pub flow: String,
    /// Its tracks, 1 … 32.
    pub tracks: Vec<usize>,
}
