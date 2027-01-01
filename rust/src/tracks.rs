// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The track busses of the rack: the multitrack outputs (tape outputs), TRACK 1 … 32. Their assigns, the direct feeds, the
//! output level and cut of each track, the mix onto them, their output flows and their settings in faders.json.
//!
//! Why a separate file: the console had no track busses. All of them is here, so that the other busses do not change.
//!
//! ## What a track takes
//!
//! - A channel (M470F) on a track is heard after its fader, with CHANNEL ON and its GCA (Group Control Amplifier), and
//!   after its POST FADER INSERT when that is in. SOLO
//!   does not change a track: a recording must not change when the operator listens.
//! - PAN TO TRACK off: a mono channel goes at its level to each of its tracks. A stereo channel gives its left to the
//!   odd tracks and its right to the even tracks.
//! - PAN TO TRACK on: the odd tracks take the left share of the channel PAN, the even tracks the right share (as SUB).
//! - A direct feed (eight of them, for the strips of the M460 rack) is a flow of its own at unity gain: its first
//!   channel to the odd tracks, its second (when it has one) to the even tracks. No SENSITIVITY, inserts or fader.
//!
//! ## The outputs
//!
//! `wbs-faders-track` ("FADERS TRACK 1-32", channel n is TRACK n) and `wbs-faders-t<n>` ("FADERS TRACK n", 1 channel)
//! run while something is assigned: the 32-channel flow while any track is, the single one while TRACK n is.
//!
//! ## Banks
//!
//! `TRACKS` is one bank of 32. An assign is a set of 128 bits (`TrackSet`), so banks 33-64 and 65-96 need only a larger
//! `TRACKS`.

use crate::{pan_law, rack, AuxiliaryMaster, Rack, Strip, AUXILIARY_RANGE, RATE, STRIPS};
use serde_json::{json, Value};
use std::sync::Arc;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, MAXIMUM_BLOCK, RING_SECONDS};

/// The number of track busses: TRACK 1 … 32.
pub const TRACKS: usize = 32;
/// The number of direct feeds: one for each strip of the M460 rack.
pub const FEEDS: usize = 8;
/// The flow that carries all the tracks, one channel each.
pub const TRACK_FLOW: &str = "wbs-faders-track";

/// Gives the flow id and the label of the single output of track `track_index` (from 0).
pub(crate) fn single_output(track_index: usize) -> (String, String) {
    (format!("wbs-faders-t{}", track_index + 1), format!("FADERS TRACK {}", track_index + 1))
}

/// Tells if `flow` is a track output. Why: a channel or a feed must not take one (a loop).
pub(crate) fn is_track_output(flow: &str) -> bool {
    flow == TRACK_FLOW || (0..TRACKS).any(|track_index| single_output(track_index).0 == flow)
}

/// A set of tracks. Bit 0 is TRACK 1.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct TrackSet(u128);

impl TrackSet {
    /// Tells if track `track_index` (from 0) is in the set.
    pub fn has(self, track_index: usize) -> bool {
        self.0 & (1 << track_index) != 0
    }
    /// Puts track `track_index` (from 0) in the set, or takes it out.
    pub fn put(&mut self, track_index: usize, on: bool) {
        if on { self.0 |= 1 << track_index } else { self.0 &= !(1 << track_index) }
    }
    /// Gives the tracks of the set by number, from 1.
    pub fn numbers(self) -> Vec<usize> {
        (0..TRACKS).filter(|track_index| self.has(*track_index)).map(|track_index| track_index + 1).collect()
    }
    /// Makes a set from track numbers (from 1). A number that is not a track is left out.
    fn of(numbers: impl Iterator<Item = usize>) -> TrackSet {
        let mut set = TrackSet::default();
        numbers.filter(|number| (1..=TRACKS).contains(number)).for_each(|number| set.put(number - 1, true));
        set
    }
}

/// The track assigns of one channel, and the gain of each track now (ramped).
#[derive(Clone)]
pub struct TrackSend {
    /// The tracks that the channel is assigned to.
    pub assigned: TrackSet,
    /// PAN TO TRACK: the channel PAN shares the signal between the odd and the even tracks.
    pub pan: bool,
    gains: [f64; TRACKS],
}

impl Default for TrackSend {
    fn default() -> TrackSend {
        TrackSend { assigned: TrackSet::default(), pan: false, gains: [0.0; TRACKS] }
    }
}

impl TrackSend {
    /// Gives the gain that each track takes of a channel with the gain `post_gain` after its fader and the PAN `pan`.
    pub fn targets(&self, post_gain: f64, pan: f64) -> [f64; TRACKS] {
        let (gain_left, gain_right) = if self.pan { pan_law(pan) } else { (1.0, 1.0) };
        std::array::from_fn(|track_index| if !self.assigned.has(track_index) { 0.0 } else if track_index % 2 == 0 { gain_left * post_gain } else { gain_right * post_gain })
    }
}

impl TrackSend {
    /// Puts each gain that is not silent at its target at once. Why: when the fader moves onto the signal or off it (POST
    /// FADER INSERT in or out), a ramp would put the fader on the signal twice for its 10 milliseconds.
    pub(crate) fn snap(&mut self, post_gain: f64, pan: f64) {
        let targets = self.targets(post_gain, pan);
        for (gain, target) in self.gains.iter_mut().zip(targets).filter(|(gain, _)| **gain != 0.0) {
            *gain = target;
        }
    }
    /// Puts every gain at its target at once. Why: a test wants a block with no ramp.
    #[cfg(test)]
    pub(crate) fn settle(&mut self, post_gain: f64, pan: f64) {
        self.gains = self.targets(post_gain, pan);
    }
}

/// One direct feed: a flow at unity gain onto its tracks.
#[derive(Clone)]
pub(crate) struct Feed {
    /// The id of the flow ("": none).
    pub flow: String,
    pub assigned: TrackSet,
    gains: [f64; TRACKS],
}

/// The track side of the rack: the level and cut of each track, the feeds, the meters and the output flows.
#[derive(Clone)]
pub(crate) struct TrackDesk {
    /// The output level and ON (off = CUT) of each track.
    pub masters: [AuxiliaryMaster; TRACKS],
    /// The gains of the masters now (ramped).
    gains: [f64; TRACKS],
    pub feeds: [Feed; FEEDS],
    /// The peak of each track, for the meters.
    pub peak: Vec<f32>,
    /// The 32-channel output, while any track is assigned.
    pub output: Option<Arc<MxlFlow>>,
    /// The single output of each assigned track.
    pub singles: [Option<Arc<MxlFlow>>; TRACKS],
}

/// The level and ON of a new track output: 0 decibels, ON.
const TRACK_START: AuxiliaryMaster = AuxiliaryMaster { level_decibels: 0.0, on: true, before_fader_rule: crate::BeforeFaderRule::ChannelOn };

impl TrackDesk {
    pub(crate) fn new() -> TrackDesk {
        TrackDesk { masters: [TRACK_START; TRACKS], gains: [1.0; TRACKS], feeds: std::array::from_fn(|_| Feed { flow: String::new(), assigned: TrackSet::default(), gains: [0.0; TRACKS] }), peak: Vec::new(), output: None, singles: std::array::from_fn(|_| None) }
    }
}

/// The track busses of one block: 32 mono channels. It allocates only when it is made.
pub(crate) struct TrackBusses(Vec<Vec<f64>>);

impl TrackBusses {
    pub(crate) fn new() -> TrackBusses {
        TrackBusses((0..TRACKS).map(|_| Vec::with_capacity(MAXIMUM_BLOCK)).collect())
    }
    /// Gives the 32 channels.
    pub(crate) fn channels(&self) -> &[Vec<f64>] {
        &self.0
    }
    /// Makes each track silent for a block of `frame_count` frames.
    pub(crate) fn clear(&mut self, frame_count: usize) {
        for channel in &mut self.0 {
            channel.clear();
            channel.resize(frame_count, 0.0);
        }
    }
    /// Adds one source (`left`, `right`: the same for mono) onto the tracks, each gain ramped from `gains` to `targets`
    /// by `step` a frame. A track that is silent and stays silent costs one test.
    pub(crate) fn add<Sample: Copy + Into<f64>>(&mut self, left: &[Sample], right: &[Sample], targets: &[f64; TRACKS], gains: &mut [f64; TRACKS], step: f64) {
        for (track_index, (bus, gain)) in self.0.iter_mut().zip(gains).enumerate() {
            let target = targets[track_index];
            if target == 0.0 && gain.abs() < 1e-9 {
                *gain = 0.0;
                continue;
            }
            let source = if track_index % 2 == 0 { left } else { right };
            for (sum, sample) in bus.iter_mut().zip(source) {
                *gain += (target - *gain) * step;
                *sum += (*sample).into() * *gain;
            }
        }
    }
    /// Adds the signal of a channel (one or two channels) after its fader.
    pub(crate) fn add_strip(&mut self, signal: &[Vec<f64>], send: &mut TrackSend, post_gain: f64, pan: f64, step: f64) {
        let targets = send.targets(post_gain, pan);
        self.add(&signal[0], &signal[signal.len() - 1], &targets, &mut send.gains, step);
    }
    /// Adds the block of direct feed `feed` (no channels: it is not open).
    pub(crate) fn add_feed(&mut self, block: &[Vec<f32>], feed: &mut Feed, step: f64) {
        let Some(left) = block.first() else { return };
        let targets = std::array::from_fn(|track_index| if feed.assigned.has(track_index) { 1.0 } else { 0.0 });
        self.add(left, block.get(1).unwrap_or(left), &targets, &mut feed.gains, step);
    }
    /// Applies the level and CUT of each track, ramped.
    pub(crate) fn apply_masters(&mut self, desk: &mut TrackDesk, step: f64) {
        for ((bus, master), gain) in self.0.iter_mut().zip(&desk.masters).zip(&mut desk.gains) {
            let target = master.gain();
            for sample in bus.iter_mut() {
                *gain += (target - *gain) * step;
                *sample *= *gain;
            }
        }
    }
    /// Writes the output flows that run.
    pub(crate) fn write(&self, desk: &TrackDesk, place: u64) {
        if let Some(flow) = &desk.output {
            wbs_mxl::write_planar_at(flow, place, &self.0);
        }
        for (slot, bus) in desk.singles.iter().zip(&self.0) {
            if let Some(flow) = slot {
                wbs_mxl::write_planar_at(flow, place, std::slice::from_ref(bus));
            }
        }
    }
}

/// Gives every track that something is assigned to now. It allocates nothing.
fn wanted(strips: &[Strip], desk: &TrackDesk) -> TrackSet {
    let feeds = desk.feeds.iter().filter(|feed| !feed.flow.is_empty()).map(|feed| feed.assigned.0);
    TrackSet(strips.iter().map(|strip| strip.tracks.assigned.0).chain(feeds).fold(0, |all, one| all | one))
}

/// Tells if the track outputs that run are the ones that are wanted. It allocates nothing.
pub(crate) fn outputs_are_right(state: &Rack) -> bool {
    let want = wanted(&state.strips, &state.tracks);
    state.tracks.output.is_some() == (want != TrackSet::default()) && state.tracks.singles.iter().enumerate().all(|(track_index, slot)| slot.is_some() == want.has(track_index))
}

/// Makes or closes one output as `is_wanted` says. `slot` finds its place in the rack. The flow is made and closed
/// outside the lock of the rack, which the audio thread takes too.
fn sync_output(identifier: &str, label: &str, channels: usize, is_wanted: impl Fn(&Rack) -> bool, slot: impl Fn(&mut Rack) -> &mut Option<Arc<MxlFlow>>) {
    let (make, old) = {
        let mut state = lock(rack());
        let wanted = is_wanted(&state);
        let present = slot(&mut state);
        let old = present.take_if(|_| !wanted);
        (wanted && present.is_none(), old)
    };
    if let Some(flow) = old {
        wbs_mxl::unregister_flow(&flow.flow_id);
        flow.close();
        wbs_log::information("faders", &format!("track output {identifier} closed (nothing assigned to it)"));
    }
    if make {
        let media_engine = engine();
        let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), identifier, label, RATE, channels, RATE as usize * RING_SECONDS, 256, "rack"));
        wbs_mxl::register_flow(flow.clone());
        wbs_log::information("faders", &format!("track output {identifier} ({label}) made"));
        *slot(&mut lock(rack())) = Some(flow);
    }
}

/// Makes each track output that has something assigned now, and closes each one that has nothing.
pub(crate) fn sync_outputs() {
    sync_output(TRACK_FLOW, &format!("FADERS TRACK 1-{TRACKS}"), TRACKS, |state| wanted(&state.strips, &state.tracks) != TrackSet::default(), |state| &mut state.tracks.output);
    for track_index in 0..TRACKS {
        let (identifier, label) = single_output(track_index);
        sync_output(&identifier, &label, 1, |state| wanted(&state.strips, &state.tracks).has(track_index), |state| &mut state.tracks.singles[track_index]);
    }
}

/// Gives the track keys of GET /api/faders: each track with its level, ON, meter and the channels on it.
pub(crate) fn replies(state: &Rack) -> Vec<crate::types::Track> {
    let levels = crate::peaks_in_decibels(&state.tracks.peak);
    state.tracks.masters.iter().enumerate().map(|(track_index, master)| crate::types::Track {
        track: track_index + 1,
        level_decibels: master.level_decibels,
        on: master.on,
        dbfs: levels.get(track_index).copied().unwrap_or(-120.0),
        channels: (0..STRIPS).filter(|strip_index| state.strips[*strip_index].tracks.assigned.has(track_index)).map(|strip_index| strip_index + 1).collect(),
    }).collect()
}

/// Gives the direct feeds of GET /api/faders.
pub(crate) fn feed_replies(state: &Rack) -> Vec<crate::types::TrackFeed> {
    state.tracks.feeds.iter().enumerate().map(|(feed_index, feed)| crate::types::TrackFeed { feed: feed_index + 1, flow: feed.flow.clone(), tracks: feed.assigned.numbers() }).collect()
}

/// Applies `{"n": bool}` to a set of tracks.
pub(crate) fn apply_assigns(set: &mut TrackSet, assigns: &std::collections::BTreeMap<String, bool>) {
    for (key, on) in assigns {
        if let Some(number) = key.parse::<usize>().ok().filter(|number| (1..=TRACKS).contains(number)) {
            set.put(number - 1, *on);
        }
    }
}

/// Adds the track keys to the settings that faders.json keeps, only what is not as new, so that a rack without tracks
/// saves the same file as before.
pub(crate) fn save_into(settings: &mut Value, desk: &TrackDesk) {
    if desk.masters.iter().any(|master| master.level_decibels != TRACK_START.level_decibels || master.on != TRACK_START.on) {
        settings["tracks"] = desk.masters.iter().map(|master| json!({"level_db": master.level_decibels, "on": master.on})).collect();
    }
    if desk.feeds.iter().any(|feed| !feed.flow.is_empty() || feed.assigned != TrackSet::default()) {
        settings["track_feeds"] = desk.feeds.iter().map(|feed| json!({"flow": feed.flow, "tracks": feed.assigned.numbers()})).collect();
    }
}

/// Reads a saved list of track numbers.
pub(crate) fn saved_set(saved: &Value, key: &str) -> TrackSet {
    TrackSet::of(saved.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64).map(|number| number as usize))
}

/// Reads the track keys of faders.json into `desk`. An older file has none.
pub(crate) fn load(settings: &Value, desk: &mut TrackDesk) {
    let list = |key: &str| settings.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for (master, saved) in desk.masters.iter_mut().zip(list("tracks")) {
        master.level_decibels = saved.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]);
        master.on = saved.get("on").and_then(Value::as_bool).unwrap_or(true);
    }
    for (feed, saved) in desk.feeds.iter_mut().zip(list("track_feeds")) {
        feed.flow = saved.get("flow").and_then(Value::as_str).filter(|flow| !crate::own_out(flow)).unwrap_or_default().to_string();
        feed.assigned = saved_set(&saved, "tracks");
    }
}

/// Gives the signal path of a track output: each channel and feed on it. None for a flow that is not a track output.
pub(crate) fn path(status: &Value, flow: &str) -> Option<wbs_plugin::path::Hop> {
    if !is_track_output(flow) {
        return None;
    }
    let single = flow.strip_prefix("wbs-faders-t").and_then(|number| number.parse::<u64>().ok());
    let mut hop = wbs_plugin::path::Hop::new();
    for track in status["tracks"].as_array().into_iter().flatten().filter(|track| single.is_none_or(|number| track["track"] == number)) {
        for channel in track["channels"].as_array().into_iter().flatten().filter_map(Value::as_u64) {
            let owner = &status["channels"][channel as usize - 1];
            if !owner.get("flow").and_then(Value::as_str).unwrap_or_default().is_empty() {
                hop = hop.flow(crate::plugin::strip_out(&status["channels"][channel as usize - 1]));
            }
            hop = hop.step(format!("M470F CH {channel} on TRACK {}, after the fader", track["track"]));
        }
    }
    let on_it = |feed: &&Value| feed["tracks"].as_array().is_some_and(|tracks| tracks.iter().any(|number| single.is_none_or(|wanted| *number == wanted)));
    for feed in status["track_feeds"].as_array().into_iter().flatten().filter(on_it) {
        if let Some(source) = feed["flow"].as_str().filter(|source| !source.is_empty()) {
            hop = hop.flow(source).step(format!("TRACK FEED {}: direct, at unity gain", feed["feed"]));
        }
    }
    Some(hop)
}


#[cfg(test)]
#[path = "track_tests.rs"]
mod tests;
