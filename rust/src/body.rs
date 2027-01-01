// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed POST /api/faders body and its parse (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the face (web/faders.ts `set`) sends these bodies. Their JSON (JavaScript Object Notation) Schema (`schema/faders-post.schema.json`, written
//! by the test `post_schema_is_current`) gives the face its TypeScript types (XTM (Ward-Beck XTM console) tools/gen-types.mjs →
//! web/api-types.ts), so a key renamed here fails `npx tsc --noEmit` in the XTM.
//!
//! `parse` reads a body as loosely as `post` read it before: a switch takes any value (`wbs_values::is_switched_on`: the
//! parameters of IS-07, IS-12 and LOGIC send 1 / 0 and "on"), a number is clamped to its range, and `subs` is
//! `[bool ×8]` or `{"n": true or false}`. The schema gives the strict form that the face sends. The test
//! `typed_bodies_parse_back` sends each typed body through `parse`, so a key of the schema that `parse` does not read
//! fails it.
//!
//! The names of the structs are the names of the TypeScript types.

use crate::before_fader_rule::{BeforeFaderRule, RULE_WORDS};
use crate::second_input::{InputKeys, SecondInputSet};
use crate::{own_out, ListenPoint, AUXILIARY_RANGE, FADER_RANGE, GROUP_CONTROL_AMPLIFIERS, GROUPS, INSERTS, SENSITIVITY_RANGE, STRIPS, SUBS};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The SUB assigns of a strip in a POST. Why: the face sends all eight; the parameter registry sets one at a time.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum SubsSet {
    /// SUB 1 … 8 (more are ignored).
    All(Vec<bool>),
    /// SUB n only: {"n": Boolean}, n 1 … 8.
    Some(BTreeMap<String, bool>),
}

/// The choice of the place that PFL (pre-fader listen) takes: `pfl_point`. Why: the monitor module's circuit board sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ListenPointSet {
    /// Where PFL takes each strip.
    #[serde(rename = "pfl_point")]
    pub listen_point: ListenPoint,
}

/// The mode of SOLO for the console: `solo_in_place`. Why: the monitor module's circuit board sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct SoloModeSet {
    /// true: solo in place. false: SOLO only feeds the monitor.
    pub solo_in_place: bool,
}

/// SOLO CLEAR: `listen_clear`. Why: the SOLO CLEAR key of each monitor module sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ListenClearSet {
    /// true: put every SOLO, PFL and AFL key out. false: nothing.
    pub listen_clear: bool,
}

/// TONE OFF: `tone_off`. Why: the TONE OFF key of the console sends it (XTM (Ward-Beck XTM console) issue 403).
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ToneOffSet {
    /// true: close every channel and sub-group input that carries line-up tone. false: nothing.
    pub tone_off: bool,
}

/// A change to one M470F strip: `ch` and the keys that change. Why: the M470F keys, knobs and fader send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "ChSet")]
pub struct ChannelSet {
    /// The channel number, 1 … 128.
    #[serde(rename = "ch")]
    pub channel: usize,
    /// The MXL (Media eXchange Layer) flow of the channel ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// The fader, decibels (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    /// PAN: −1 left … +1 right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pan: Option<f64>,
    /// PUSH, the depth: −1 closer … +1 away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push: Option<f64>,
    /// PICK, the height (the key is still `pull`): −1 down … +1 up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull: Option<f64>,
    /// STEREO: the channel takes two channels of its flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stereo: Option<bool>,
    /// The SENSITIVITY trim, decibels (−20 … +20).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "sens_db")]
    pub sensitivity_decibels: Option<f64>,
    /// The equaliser insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "filt")]
    pub equaliser: Option<bool>,
    /// The COMPRESSOR insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "comp")]
    pub compressor: Option<bool>,
    /// The INSERT point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ins")]
    pub insert: Option<bool>,
    /// The `PRE EQ INSERT` point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ins_pre_eq")]
    pub before_equaliser_insert: Option<bool>,
    /// The POST FADER INSERT point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ins_post")]
    pub after_fader_insert: Option<bool>,
    /// Channel ON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// SOLO in place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solo: Option<bool>,
    /// SOLO SAFE: solo in place does not mute the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solo_safe: Option<bool>,
    /// PFL (pre-fader listen).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "pfl")]
    pub before_fader_listen: Option<bool>,
    /// AFL (after-fader listen).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "afl")]
    pub after_fader_listen: Option<bool>,
    /// The assign to MASTER 1 (left).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "m1")]
    pub master_1: Option<bool>,
    /// The assign to MASTER 2 (right).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "m2")]
    pub master_2: Option<bool>,
    /// The SUB assigns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subs: Option<SubsSet>,
    /// The GCA (Group Control Amplifier) of the strip: 1 … 8, 0 for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gca: Option<usize>,
    /// Track assigns to change: {"n": true or false}, n 1 … 32.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracks: Option<BTreeMap<String, bool>>,
    /// PAN TO TRACK.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_pan: Option<bool>,
    /// The second input, the pick between the two inputs, the link of the trims and the fall back (second_input.rs).
    #[serde(flatten)]
    pub inputs: InputKeys,
    /// The channel is in the set that REPLAY flips (replay.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_set: Option<bool>,
}

/// A change to one auxiliary send of a strip: `ch`, `aux` and the keys that change. Why: the M470A of the strip sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "ChAuxSet")]
pub struct ChannelAuxiliarySet {
    /// The channel number, 1 … 128.
    #[serde(rename = "ch")]
    pub channel: usize,
    /// Auxiliary 1 … 8.
    #[serde(rename = "aux")]
    pub auxiliary: usize,
    /// The send level, decibels (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    /// PRE: before the fader.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "pre")]
    pub before_fader: Option<bool>,
    /// The ON key of the send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The send's own PAN (−1 … +1). Until one is set, the send follows the channel PAN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pan: Option<f64>,
    /// true: drop the send's own PAN, so that it follows the channel PAN again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<bool>,
    /// In a 5.1 bus: 0 front … 1 surrounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rear: Option<f64>,
}

/// A change to one M473 sub-group: `group` and the keys that change. Why: the SUMMING tab sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct GroupSet {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// The flow added beside the SUB bus ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// The LEVEL, decibels (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "m1")]
    pub master_1: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "m2")]
    pub master_2: Option<bool>,
    /// The equaliser insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "filt")]
    pub equaliser: Option<bool>,
    /// The COMPRESSOR insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "comp")]
    pub compressor: Option<bool>,
    /// The INSERT point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ins")]
    pub insert: Option<bool>,
}

/// A change to one auxiliary send of a sub-group: `group`, `aux` and the keys that change. Why: the M473 auxiliary keys send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "GroupAuxSet")]
pub struct GroupAuxiliarySet {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// Auxiliary 1 … 8.
    #[serde(rename = "aux")]
    pub auxiliary: usize,
    /// The send level, decibels (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    /// PRE: before the fader.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "pre")]
    pub before_fader: Option<bool>,
    /// The ON key of the send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The send's own PAN (−1 … +1). Until one is set, the send follows the channel PAN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pan: Option<f64>,
    /// true: drop the send's own PAN, so that it follows the channel PAN again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<bool>,
    /// In a 5.1 bus: 0 front … 1 surrounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rear: Option<f64>,
}

/// A change to one auxiliary master (M479): `aux_master` 1 … 8 and the keys that change. Why: the M479 face sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "AuxMasterSet")]
pub struct AuxiliaryMasterSet {
    /// Auxiliary 1 … 8.
    #[serde(rename = "aux_master")]
    pub auxiliary_master: usize,
    /// The level, decibels (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The PRE rule: when the PRE-FADER sends into this bus are cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "pre_rule")]
    pub before_fader_rule: Option<BeforeFaderRule>,
}

/// Reads the PRE rule `pre_rule` from a POST body. Why: a word that is not a rule is an error, and changes nothing.
fn before_fader_rule(body: &Map<String, Value>) -> Result<Option<BeforeFaderRule>, String> {
    let Some(value) = body.get("pre_rule") else { return Ok(None) };
    let words: Vec<&str> = RULE_WORDS.iter().map(|(_, word)| *word).collect();
    value.as_str().and_then(BeforeFaderRule::from_word).map(Some).ok_or_else(|| format!("pre_rule is one of {}", words.join(", ")))
}

/// A change to one GCA master (M470G): `gca` 1 … 8 and the keys that change. Why: the GCA rack sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct GcaSet {
    /// GCA 1 … 8.
    pub gca: usize,
    /// The level, decibels (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// A change to the output of one track: `track` 1 … 32. Why: the track output level and CUT send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "TrackSet")]
pub struct TrackOutputSet {
    pub track: usize,
    /// The output level, decibels (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    pub level_decibels: Option<f64>,
    /// false: CUT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// A change to one direct track feed: `feed` 1 … 8. Why: the track keys of the M460 rack send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[serde(rename = "TrackFeedSet")]
pub struct TrackFeedSet {
    pub feed: usize,
    /// The flow of the feed ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// Track assigns to change: {"n": true or false}, n 1 … 32.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracks: Option<BTreeMap<String, bool>>,
}

/// The POST /api/faders body: one strip, one send of a strip, one sub-group, one send of a sub-group or one auxiliary
/// master. Why: `post` applies exactly one of them; `group` wins over `aux_master`, and that over `ch`.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum FadersPost {
    #[serde(rename = "Ch")]
    Channel(ChannelSet),
    #[serde(rename = "ChAux")]
    ChannelAuxiliary(ChannelAuxiliarySet),
    Group(GroupSet),
    #[serde(rename = "GroupAux")]
    GroupAuxiliary(GroupAuxiliarySet),
    #[serde(rename = "AuxMaster")]
    AuxiliaryMaster(AuxiliaryMasterSet),
    Gca(GcaSet),
    ListenPoint(ListenPointSet),
    SoloMode(SoloModeSet),
    ListenClear(ListenClearSet),
    ToneOff(ToneOffSet),
    Track(TrackOutputSet),
    #[serde(rename = "TrackFeed")]
    TrackFeed(TrackFeedSet),
    Replay(crate::replay::ReplaySet),
}

/// Reads the number `k` from a POST body and clamps it to `r`. Gives None when the key is not there.
///
/// Why: each number of a POST has a range, and a value that is not a number is an error.
fn number_at(body: &Map<String, Value>, key: &str, range: [f64; 2]) -> Result<Option<f64>, String> {
    match body.get(key) {
        None => Ok(None),
        Some(value) => value.as_f64().map(|number| Some(number.clamp(range[0], range[1]))).ok_or_else(|| format!("{key} must be a number ({} … {})", range[0], range[1])),
    }
}

/// Reads the switch `k` from a POST body. Why: a switch takes any value (truthy), as the parameters send it.
fn switch(body: &Map<String, Value>, key: &str) -> Option<bool> {
    body.get(key).map(wbs_values::is_switched_on)
}

/// Reads a number 1 … `max` at key `k`, as an error `msg` when it is not. Why: `ch`, `group`, `aux` and `aux_master`.
fn index(body: &Map<String, Value>, key: &str, maximum: usize, error: &str) -> Result<usize, String> {
    body.get(key).and_then(Value::as_u64).filter(|number| (1..=maximum as u64).contains(number)).map(|number| number as usize).ok_or_else(|| error.to_string())
}

/// Reads the flow of a strip or a sub-group (`what`: "channel n" / "sub-group n" in the error). Why: a strip or a
/// sub-group must not take an output of the rack (a loop).
fn flow(body: &Map<String, Value>, what: &str, own: &str) -> Result<Option<String>, String> {
    match body.get("flow") {
        None => Ok(None),
        Some(value) => {
            let flow_id = value.as_str().ok_or("flow must be a flow id or \"\"")?.trim().to_string();
            if own_out(&flow_id) {
                return Err(format!("{what} cannot take the bucket's {own} {flow_id}"));
            }
            Ok(Some(flow_id))
        }
    }
}

/// The keys of an auxiliary send that a POST changes.
pub(crate) struct SendKeys {
    pub level_decibels: Option<f64>,
    pub before_fader: Option<bool>,
    pub on: Option<bool>,
    pub pan: Option<f64>,
    /// true: the send follows the channel PAN again.
    pub follow: Option<bool>,
    pub rear: Option<f64>,
}

/// Reads the keys of an auxiliary send: level_db, pre, on, pan, rear. Why: a strip and a sub-group have the same sends.
fn auxiliary_send_keys(body: &Map<String, Value>) -> Result<SendKeys, String> {
    Ok(SendKeys { level_decibels: number_at(body, "level_db", AUXILIARY_RANGE)?, before_fader: switch(body, "pre"), on: switch(body, "on"), pan: number_at(body, "pan", [-1.0, 1.0])?, follow: switch(body, "follow"), rear: number_at(body, "rear", [0.0, 1.0])? })
}

/// Reads the track assigns {"n": true or false}. Why: a channel and a direct feed have the same.
fn track_assigns(body: &Map<String, Value>) -> Result<Option<BTreeMap<String, bool>>, String> {
    let Some(value) = body.get("tracks") else { return Ok(None) };
    let keyed = value.as_object().ok_or("tracks must be {n: bool}")?;
    let mut assigns = BTreeMap::new();
    for (key, assigned) in keyed {
        key.parse::<usize>().ok().filter(|number| (1..=crate::TRACKS).contains(number)).ok_or("tracks {n: bool}: n is 1 … 32")?;
        assigns.insert(key.clone(), wbs_values::is_switched_on(assigned));
    }
    Ok(Some(assigns))
}

/// Reads the keys of the two inputs of channel `channel`: `second` {flow, sens_db}, `input` (1 or 2, also as text: an
/// option parameter sends text), `trims_linked` and `fall_back`.
fn input_keys(body: &Map<String, Value>, channel: usize) -> Result<InputKeys, String> {
    let second = match body.get("second") {
        None => None,
        Some(value) => {
            let keys = value.as_object().ok_or("second must be {flow?, sens_db?}")?;
            Some(SecondInputSet { flow: flow(keys, &format!("channel {channel} input 2"), "own output")?, sensitivity_decibels: number_at(keys, "sens_db", SENSITIVITY_RANGE)? })
        }
    };
    let input = match body.get("input") {
        None => None,
        Some(value) => Some(value.as_u64().or_else(|| value.as_str().and_then(|text| text.parse().ok())).filter(|pick| (1..=2).contains(pick)).ok_or("input must be 1 or 2")? as usize),
    };
    Ok(InputKeys { second, input, trims_linked: switch(body, "trims_linked"), fall_back: switch(body, "fall_back") })
}

/// Reads a POST /api/faders body into its typed form, with the errors that `post` gives.
///
/// Why: `post` applies the typed form only, so each key that it reads is a key of the schema (see the module document).
pub fn parse(body: &Map<String, Value>) -> Result<FadersPost, String> {
    if body.contains_key("listen_clear") {
        return Ok(FadersPost::ListenClear(ListenClearSet { listen_clear: switch(body, "listen_clear").unwrap_or_default() }));
    }
    if body.contains_key("tone_off") {
        return Ok(FadersPost::ToneOff(ToneOffSet { tone_off: switch(body, "tone_off").unwrap_or_default() }));
    }
    if body.contains_key("replay") {
        return Ok(FadersPost::Replay(crate::replay::ReplaySet { replay: switch(body, "replay").unwrap_or_default() }));
    }
    if body.contains_key("solo_in_place") {
        return Ok(FadersPost::SoloMode(SoloModeSet { solo_in_place: switch(body, "solo_in_place").unwrap_or_default() }));
    }
    if let Some(value) = body.get("pfl_point") {
        let listen_point = value.as_str().and_then(ListenPoint::from_name).ok_or("pfl_point must be input, pre_eq, post_eq or pre_fader")?;
        return Ok(FadersPost::ListenPoint(ListenPointSet { listen_point }));
    }
    if body.contains_key("track") {
        let track = index(body, "track", crate::TRACKS, "track must be 1 … 32")?;
        return Ok(FadersPost::Track(TrackOutputSet { track, level_decibels: number_at(body, "level_db", AUXILIARY_RANGE)?, on: switch(body, "on") }));
    }
    if body.contains_key("feed") {
        let feed = index(body, "feed", crate::tracks::FEEDS, "feed must be 1 … 8")?;
        let flow = flow(body, &format!("track feed {feed}"), "own output")?;
        return Ok(FadersPost::TrackFeed(TrackFeedSet { feed, flow, tracks: track_assigns(body)? }));
    }
    if body.contains_key("group") {
        let group = index(body, "group", GROUPS, "group must be 1 … 8")?;
        let flow = flow(body, &format!("sub-group {group}"), "own master or aux")?;
        if body.contains_key("aux") {
            let auxiliary = index(body, "aux", crate::AUXILIARIES, "aux must be 1 … 8")?;
            let SendKeys { level_decibels, before_fader, on, pan, follow, rear } = auxiliary_send_keys(body)?;
            return Ok(FadersPost::GroupAuxiliary(GroupAuxiliarySet { group, auxiliary, level_decibels, before_fader, on, pan, follow, rear }));
        }
        return Ok(FadersPost::Group(GroupSet {
            group,
            flow,
            level_decibels: number_at(body, "level_db", FADER_RANGE)?,
            on: switch(body, "on"),
            master_1: switch(body, "m1"),
            master_2: switch(body, "m2"),
            equaliser: switch(body, INSERTS[0]),
            compressor: switch(body, INSERTS[1]),
            insert: switch(body, "ins"),
        }));
    }
    if body.contains_key("aux_master") {
        let auxiliary_master = index(body, "aux_master", crate::AUXILIARIES, "aux_master must be 1 … 8")?;
        return Ok(FadersPost::AuxiliaryMaster(AuxiliaryMasterSet { auxiliary_master, level_decibels: number_at(body, "level_db", AUXILIARY_RANGE)?, on: switch(body, "on"), before_fader_rule: before_fader_rule(body)? }));
    }
    // a GCA master: `gca` without `ch` (with `ch`, `gca` puts the strip on a GCA)
    if body.contains_key("gca") && !body.contains_key("ch") {
        let gca = index(body, "gca", GROUP_CONTROL_AMPLIFIERS, "gca must be 1 … 8")?;
        return Ok(FadersPost::Gca(GcaSet { gca, level_decibels: number_at(body, "level_db", FADER_RANGE)?, on: switch(body, "on") }));
    }
    let channel = index(body, "ch", STRIPS, &format!("ch must be 1 … {STRIPS}"))?;
    let flow = flow(body, &format!("channel {channel}"), "own output")?;
    if body.contains_key("aux") {
        let auxiliary = index(body, "aux", crate::AUXILIARIES, "aux must be 1 … 8")?;
        let SendKeys { level_decibels, before_fader, on, pan, follow, rear } = auxiliary_send_keys(body)?;
        return Ok(FadersPost::ChannelAuxiliary(ChannelAuxiliarySet { channel, auxiliary, level_decibels, before_fader, on, pan, follow, rear }));
    }
    let (level_decibels, pan, push, pull, sensitivity_decibels) = (number_at(body, "level_db", FADER_RANGE)?, number_at(body, "pan", [-1.0, 1.0])?, number_at(body, "push", [-1.0, 1.0])?, number_at(body, "pull", [-1.0, 1.0])?, number_at(body, "sens_db", SENSITIVITY_RANGE)?);
    let subs = match body.get("subs") {
        None => None,
        Some(subs_value) => Some(if let Some(keyed) = subs_value.as_object() {
            let mut assigns = BTreeMap::new();
            for (sub_key, assigned) in keyed {
                sub_key.parse::<usize>().ok().filter(|sub_number| (1..=SUBS).contains(sub_number)).ok_or("subs {n: bool}: n is 1 … 8")?;
                assigns.insert(sub_key.clone(), wbs_values::is_switched_on(assigned));
            }
            SubsSet::Some(assigns)
        } else {
            SubsSet::All(subs_value.as_array().ok_or("subs must be [bool ×8] or {n: bool}")?.iter().map(wbs_values::is_switched_on).collect())
        }),
    };
    let tracks = track_assigns(body)?;
    Ok(FadersPost::Channel(ChannelSet {
        inputs: input_keys(body, channel)?,
        replay_set: switch(body, "replay_set"),
        tracks,
        track_pan: switch(body, "track_pan"),
        channel,
        flow,
        level_decibels,
        pan,
        push,
        pull,
        stereo: switch(body, "stereo"),
        sensitivity_decibels,
        equaliser: switch(body, INSERTS[0]),
        compressor: switch(body, INSERTS[1]),
        insert: switch(body, "ins"),
        before_equaliser_insert: switch(body, "ins_pre_eq"),
        after_fader_insert: switch(body, "ins_post"),
        on: switch(body, "on"),
        solo: switch(body, "solo"),
        solo_safe: switch(body, "solo_safe"),
        before_fader_listen: switch(body, "pfl"),
        after_fader_listen: switch(body, "afl"),
        master_1: switch(body, "m1"),
        master_2: switch(body, "m2"),
        subs,
        gca: match body.get("gca") {
            None => None,
            Some(gca_value) => Some(gca_value.as_u64().map(|amplifier| amplifier as usize).filter(|candidate| *candidate <= GROUP_CONTROL_AMPLIFIERS).ok_or("gca must be 0 … 8")?),
        },
    }))
}

impl SubsSet {
    /// Gives the SUB assigns `cur` with this change. Why: `{"n": true or false}` changes one, the list changes the first eight.
    pub fn applied(&self, mut current: [bool; SUBS]) -> [bool; SUBS] {
        match self {
            SubsSet::All(assigns) => assigns.iter().take(SUBS).enumerate().for_each(|(sub_index, assigned)| current[sub_index] = *assigned),
            // `parse` checked each n.
            SubsSet::Some(assigns) => assigns.iter().filter_map(|(sub_key, assigned)| sub_key.parse::<usize>().ok().map(|sub_number| (sub_number, assigned))).for_each(|(sub_number, assigned)| current[sub_number - 1] = *assigned),
        }
        current
    }
}

