// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The second input of a strip (XTM (Ward-Beck XTM console) #429): a spare source with its own SENSITIVITY, the pick
//! between the two inputs, and the fall back to input 2 while input 1 is silent.
//!
//! - `flow`, `label` and `sens_db` of a strip stay input 1, so an older page, file or protocol keeps its meaning.
//! - The pick fades between the two inputs in 10 milliseconds, before the inserts: the equaliser, the dynamics, the
//!   fader and the routes stay.
//! - `Strip::source` is the one function for the flow that is heard.
//!
//! Why a separate file: lib.rs and worker.rs are near the limit of one file, and the rule of the fall back is tested here.

use crate::clerk::{keep_name, FIRST_SECOND};
use crate::worker::held_peaks;
use crate::{rack, sensitivity_to_gain, Strip, RATE, SENSITIVITY_RANGE};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use wbs_rackio::opener::Tried;
use wbs_rackio::{lock, MAXIMUM_CHANNELS};

/// The frames of the fade between the two inputs: 10 milliseconds at 48 kilohertz.
pub(crate) const FADE_FRAMES: usize = 480;
/// An input under this peak is silent for the fall back: −60 dBFS (decibels relative to full scale).
pub(crate) const SILENT_BELOW: f32 = 0.001;
/// Input 1 must be silent this long before the strip falls back to input 2.
pub(crate) const FALL_BACK_AFTER: Duration = Duration::from_secs(3);
/// Input 1 must sound this long before the strip comes back to it.
pub(crate) const COME_BACK_AFTER: Duration = Duration::from_secs(1);

/// The second input of a strip: its flow, the last known name of the flow, and its own SENSITIVITY.
#[derive(Clone)]
pub struct SecondInput {
    /// The MXL (Media eXchange Layer) flow ("" for none).
    pub flow: String,
    /// The last known name of the flow.
    pub label: String,
    /// The SENSITIVITY trim of input 2, decibels (`SENSITIVITY_RANGE`).
    pub sensitivity_decibels: f64,
    /// The gain of that SENSITIVITY now (ramped).
    pub(crate) sensitivity_gain: f64,
}

/// What a strip keeps for its two inputs.
#[derive(Clone)]
pub struct Inputs {
    pub second: SecondInput,
    /// The input that the user picked: 1 or 2.
    pub pick: usize,
    /// The face moves both SENSITIVITY trims by the same step (the Tap does not link them: a recall of both would
    /// shift them).
    pub trims_linked: bool,
    /// FALL BACK: input 2 is heard while input 1 is silent. It is off at the start.
    pub fall_back: bool,
    /// The strip fell back to input 2 (the stored pick stays 1).
    pub(crate) fell_back: bool,
    /// A pick by hand ended the fall back: it waits until input 1 sounds again.
    pub(crate) waits_for_first: bool,
    /// The share of input 2 in the signal now: 0 is input 1 alone, 1 is input 2 alone (ramped).
    pub(crate) mix: f64,
    /// The peak of each channel of each input after its SENSITIVITY, while the strip has a second input.
    pub(crate) peaks: [Vec<f32>; 2],
    /// Since when input 1 is silent, and since when it sounds again after a fall back.
    pub(crate) first_silent_since: Option<Instant>,
    pub(crate) first_sounds_since: Option<Instant>,
}

impl Inputs {
    /// Makes the inputs of a new strip: no second source, input 1 picked, no link, no fall back.
    pub fn new() -> Inputs {
        Inputs {
            second: SecondInput { flow: String::new(), label: String::new(), sensitivity_decibels: 0.0, sensitivity_gain: 1.0 },
            pick: 1,
            trims_linked: false,
            fall_back: false,
            fell_back: false,
            waits_for_first: false,
            mix: 0.0,
            peaks: [Vec::new(), Vec::new()],
            first_silent_since: None,
            first_sounds_since: None,
        }
    }
    /// Tells if the strip has only its input 1, and nothing of input 2 is left in its signal. Why: the worker then
    /// keeps the path from before the second input.
    fn only_first(&self) -> bool {
        self.second.flow.is_empty() && self.pick == 1 && !self.fell_back && self.mix == 0.0
    }
    /// Forgets what the fall back counted. Why: a pick by hand, a new source and the switch start it again.
    fn forget_fall_back(&mut self) {
        (self.fell_back, self.first_silent_since, self.first_sounds_since) = (false, None, None);
    }
}

impl Default for Inputs {
    fn default() -> Inputs {
        Inputs::new()
    }
}

impl Strip {
    /// Gives the input that is heard: 2 when it is picked, or when the strip fell back to it; else 1.
    pub fn input_in_use(&self) -> usize {
        if self.inputs.pick == 2 || self.inputs.fell_back { 2 } else { 1 }
    }
    /// Gives the flow that is heard ("" for none): the playback flow of a strip on playback (replay.rs), else the flow of
    /// the input in use. Why: the signal path, the devices, the mix manifest and the on-air tally name this flow, not
    /// always `flow`.
    pub fn source(&self) -> &str {
        if self.playback.on {
            &self.playback.flow
        } else if self.input_in_use() == 2 {
            &self.inputs.second.flow
        } else {
            &self.flow
        }
    }
    /// Tells if one of the two inputs has a flow. Why: the inserts of a strip are wired while it has a source, so a pick
    /// never wires an insert again.
    pub fn has_source(&self) -> bool {
        !self.flow.is_empty() || !self.inputs.second.flow.is_empty()
    }
    /// Tells for each input if it is on air: the input in use of a strip that is on air (on_air.rs).
    pub fn inputs_on_air(&self) -> [bool; 2] {
        let on_air = crate::on_air::strip_is_on_air(self);
        [on_air && self.input_in_use() == 1, on_air && self.input_in_use() == 2]
    }
}

/// Gives the flow that is heard from a channel of the status (GET /api/faders). A status from before the second input
/// has `flow` only. Why: the signal path and the mix manifest read the status.
pub(crate) fn source_of(channel: &Value) -> &str {
    let heard = if channel["replay"].as_bool() == Some(true) {
        &channel["replay_flow"]
    } else if channel["input_in_use"].as_u64() == Some(2) {
        &channel["second"]["flow"]
    } else {
        &channel["flow"]
    };
    heard.as_str().unwrap_or("")
}

/// The second input in a POST: `{"ch": 3, "second": {"flow": "wbs-mic-b", "sens_db": -4}}`.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct SecondInputSet {
    /// The MXL (Media eXchange Layer) flow of input 2 ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// The SENSITIVITY trim of input 2, decibels (−20 … +20).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "sens_db")]
    pub sensitivity_decibels: Option<f64>,
}

/// The keys of the two inputs in a POST for one strip. Why: they are keys of `ChSet` (body.rs), kept here together.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct InputKeys {
    /// Input 2: its flow and its SENSITIVITY.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<SecondInputSet>,
    /// The input to hear: 1 or 2. Input 2 with no source is an error, and changes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<usize>,
    /// The face moves both SENSITIVITY trims together.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trims_linked: Option<bool>,
    /// FALL BACK: input 2 is heard while input 1 is silent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fall_back: Option<bool>,
}

/// Input 2 of a channel in the GET reply.
#[derive(Serialize, JsonSchema)]
pub struct SecondInputReply {
    /// The MXL (Media eXchange Layer) flow of input 2 ("" for none).
    pub flow: String,
    /// The last known name of that flow.
    pub label: String,
    /// The SENSITIVITY trim of input 2, decibels.
    #[serde(rename = "sens_db")]
    pub sensitivity_decibels: f64,
}

/// The two inputs of a channel in the GET reply. Why: they are fields of `FaderCh` (types.rs), kept here together.
#[derive(Serialize, JsonSchema)]
pub struct InputsReply {
    /// The input that is picked: 1 or 2.
    pub input: usize,
    /// The input that is heard: 2 when it is picked, or when the strip fell back to it.
    pub input_in_use: usize,
    pub second: SecondInputReply,
    /// The face moves both SENSITIVITY trims together.
    pub trims_linked: bool,
    /// FALL BACK: input 2 is heard while input 1 is silent.
    pub fall_back: bool,
    /// The peak of each channel of input 1 and of input 2 after its SENSITIVITY, dBFS (empty lists without a second input).
    pub input_dbfs: Vec<Vec<f64>>,
    /// Input 1 and input 2 on air: true only for the input in use of a strip that is on air.
    pub inputs_on_air: Vec<bool>,
}

/// Gives the two inputs of `strip` for the GET reply.
pub(crate) fn reply(strip: &Strip) -> InputsReply {
    let second = &strip.inputs.second;
    InputsReply {
        input: strip.inputs.pick,
        input_in_use: strip.input_in_use(),
        second: SecondInputReply { flow: second.flow.clone(), label: second.label.clone(), sensitivity_decibels: second.sensitivity_decibels },
        trims_linked: strip.inputs.trims_linked,
        fall_back: strip.inputs.fall_back,
        input_dbfs: strip.inputs.peaks.iter().map(|peaks| crate::peaks_in_decibels(peaks)).collect(),
        inputs_on_air: strip.inputs_on_air().to_vec(),
    }
}

/// Refuses a pick of input 2 on a strip that has no second source, also after this body.
///
/// Why: a strip that hears nothing by one press is a fault on air. The rack changes nothing then.
pub(crate) fn refuse_empty_pick(strip: &Strip, keys: &InputKeys) -> Result<(), String> {
    let flow_after = keys.second.as_ref().and_then(|second| second.flow.as_deref()).unwrap_or(&strip.inputs.second.flow);
    if keys.input == Some(2) && flow_after.is_empty() {
        return Err("input 2 has no source".to_string());
    }
    Ok(())
}

/// Applies the keys of a POST to `strip`. Gives true when the flow of input 2 changed (the worker then opens it).
pub(crate) fn apply(strip: &mut Strip, keys: &InputKeys) -> bool {
    let inputs = &mut strip.inputs;
    let mut new_flow = false;
    if let Some(second) = &keys.second {
        if let Some(flow) = second.flow.as_ref().filter(|flow| **flow != inputs.second.flow) {
            inputs.second.flow = flow.clone();
            inputs.second.label.clear();
            inputs.peaks.iter_mut().for_each(Vec::clear);
            inputs.forget_fall_back();
            new_flow = true;
        }
        if let Some(sensitivity) = second.sensitivity_decibels {
            inputs.second.sensitivity_decibels = sensitivity;
        }
    }
    if let Some(pick) = keys.input {
        // A pick by hand ends a fall back until input 1 sounds again.
        inputs.waits_for_first = inputs.fell_back && pick == 1;
        inputs.forget_fall_back();
        inputs.pick = pick;
    }
    if let Some(linked) = keys.trims_linked {
        inputs.trims_linked = linked;
    }
    if let Some(fall_back) = keys.fall_back {
        inputs.fall_back = fall_back;
        inputs.waits_for_first = false;
        inputs.forget_fall_back();
    }
    // Input 2 without a source is never heard.
    if inputs.second.flow.is_empty() {
        inputs.pick = 1;
        inputs.forget_fall_back();
    }
    new_flow
}

/// Gives the two inputs of a strip as faders.json keeps them. Why: `store::strip_json` adds these keys.
pub(crate) fn saved(strip: &Strip) -> [(&'static str, Value); 4] {
    let inputs = &strip.inputs;
    [
        ("second", json!({"flow": inputs.second.flow, "label": inputs.second.label, "sens_db": inputs.second.sensitivity_decibels})),
        ("input", json!(inputs.pick)),
        ("trims_linked", json!(inputs.trims_linked)),
        ("fall_back", json!(inputs.fall_back)),
    ]
}

/// Reads the two inputs of a saved strip. An older file has none of the keys: input 1 only, as before.
pub(crate) fn load(saved_strip: &Value, inputs: &mut Inputs) {
    *inputs = Inputs::new();
    let second = &saved_strip["second"];
    inputs.second.flow = second["flow"].as_str().filter(|flow| !crate::own_out(flow)).unwrap_or_default().to_string();
    if !inputs.second.flow.is_empty() {
        inputs.second.label = second["label"].as_str().unwrap_or_default().to_string();
        inputs.pick = if saved_strip["input"].as_u64() == Some(2) { 2 } else { 1 };
    }
    inputs.second.sensitivity_decibels = second["sens_db"].as_f64().unwrap_or(0.0).clamp(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1]);
    inputs.trims_linked = saved_strip["trims_linked"].as_bool().unwrap_or(false);
    inputs.fall_back = saved_strip["fall_back"].as_bool().unwrap_or(false);
    // The fade starts where the pick is: a restart does not fade from input 1.
    inputs.mix = if inputs.pick == 2 { 1.0 } else { 0.0 };
}

/// Notes the name of the source of a second input, and refuses one that is too wide. Gives what is wrong with it, and
/// true when its name changed. It runs on the opener thread (clerk.rs).
pub(crate) fn settle(entry: &mut Tried) -> (Option<String>, bool) {
    let strip_index = entry.place - FIRST_SECOND;
    let owner_name = format!("CH {} INPUT 2", strip_index + 1);
    let Some(opened) = &entry.reader else {
        return (Some(format!("{owner_name}: {} not found", entry.source)), false);
    };
    let (channels, rate, name) = (opened.channels(), opened.rate(), opened.label());
    if !(1..=MAXIMUM_CHANNELS).contains(&channels) {
        entry.reader = None;
        return (Some(format!("{owner_name}: {channels} channels (1 … {MAXIMUM_CHANNELS})")), false);
    }
    let mut state = lock(rack());
    let second = &mut state.strips[strip_index].inputs.second;
    let named = keep_name(&second.flow, &mut second.label, &entry.source, name);
    ((rate != RATE).then(|| format!("{owner_name}: {rate} Hz (the bucket runs at 48 kHz)")), named)
}

/// Gives the loudest sample of a block (0 for none).
fn loudest(block: &[Vec<f32>]) -> f32 {
    block.iter().flatten().fold(0.0, |peak, sample| peak.max(sample.abs()))
}

/// Judges the fall back of a strip from the levels of its two inputs in this block.
///
/// - Only from input 1 to input 2: input 1 silent for `FALL_BACK_AFTER` while input 2 sounds. A missing source is silent.
/// - Back when input 1 sounds for `COME_BACK_AFTER`. The stored pick does not change.
/// - After a pick by hand it waits until input 1 sounds again.
/// - With input 2 picked by hand it does nothing.
pub(crate) fn fall_back_step(inputs: &mut Inputs, levels: [f32; 2], now: Instant) {
    if !inputs.fall_back || inputs.pick != 1 || inputs.second.flow.is_empty() {
        inputs.forget_fall_back();
        return;
    }
    let (first_sounds, second_sounds) = (levels[0] >= SILENT_BELOW, levels[1] >= SILENT_BELOW);
    if inputs.waits_for_first {
        inputs.waits_for_first = !first_sounds;
        return;
    }
    if inputs.fell_back {
        if !first_sounds {
            inputs.first_sounds_since = None;
        } else if now.saturating_duration_since(*inputs.first_sounds_since.get_or_insert(now)) >= COME_BACK_AFTER {
            inputs.forget_fall_back();
        }
    } else if first_sounds {
        inputs.first_silent_since = None;
    } else if now.saturating_duration_since(*inputs.first_silent_since.get_or_insert(now)) >= FALL_BACK_AFTER && second_sounds {
        (inputs.fell_back, inputs.first_sounds_since) = (true, None);
    }
}

/// Notes the levels of the two inputs of a strip in this block: the meters of the inputs, and the fall back. A strip
/// without a second input has neither.
pub(crate) fn note_levels(strip: &mut Strip, blocks: [&[Vec<f32>]; 2], now: Instant) {
    if strip.inputs.second.flow.is_empty() {
        return;
    }
    let gains = [sensitivity_to_gain(strip.sensitivity_decibels), sensitivity_to_gain(strip.inputs.second.sensitivity_decibels)];
    for ((held, block), gain) in strip.inputs.peaks.iter_mut().zip(blocks).zip(gains) {
        // At most two channels, as the meter of the strip: the opener thread made room for two (clerk.rs).
        held_peaks(held, &block[..block.len().min(2)], gain);
    }
    fall_back_step(&mut strip.inputs, [loudest(blocks[0]), loudest(blocks[1])], now);
}

/// Writes the input of a strip into `signal` with its SENSITIVITY, ramped across the block, at the width of the strip.
fn trim(strip: &mut Strip, input: &[Vec<f32>], signal: &mut [Vec<f64>]) {
    let (gain_before, gain_after) = (strip.sensitivity_gain, sensitivity_to_gain(strip.sensitivity_decibels));
    strip.sensitivity_gain = gain_after;
    for (channel_index, channel) in signal.iter_mut().enumerate() {
        let source_channel = input.get(channel_index).unwrap_or(&input[0]);
        let frame_count = channel.len();
        for (frame_index, (trimmed, sample)) in channel.iter_mut().zip(source_channel).enumerate() {
            *trimmed = f64::from(*sample) * (gain_before + (gain_after - gain_before) * (frame_index + 1) as f64 / frame_count as f64);
        }
    }
}

/// Writes the two inputs of a strip into `signal`, each with its SENSITIVITY (ramped across the block), at the width of
/// the strip. The share of input 2 goes to the input in use in a straight line, `FADE_FRAMES` for the whole way. An
/// input with no block is silent. A strip with input 1 only keeps the path from before the second input.
///
/// Why: a pick makes no click, and what is after it (inserts, fader, routes) does not change.
pub(crate) fn mix_inputs(strip: &mut Strip, blocks: [&[Vec<f32>]; 2], signal: &mut [Vec<f64>]) {
    if strip.inputs.only_first() && !blocks[0].is_empty() {
        return trim(strip, blocks[0], signal);
    }
    let target = if strip.input_in_use() == 2 { 1.0 } else { 0.0 };
    let before = [strip.sensitivity_gain, strip.inputs.second.sensitivity_gain];
    let after = [sensitivity_to_gain(strip.sensitivity_decibels), sensitivity_to_gain(strip.inputs.second.sensitivity_decibels)];
    let (start, step) = (strip.inputs.mix, 1.0 / FADE_FRAMES as f64);
    let mut share = start;
    for (channel_index, channel) in signal.iter_mut().enumerate() {
        let sources = blocks.map(|block| block.get(channel_index).or(block.first()));
        let frame_count = channel.len();
        share = start;
        for (frame_index, mixed) in channel.iter_mut().enumerate() {
            share = if share < target { (share + step).min(target) } else { (share - step).max(target) };
            let part = (frame_index + 1) as f64 / frame_count as f64;
            let trimmed = |input: usize| sources[input].and_then(|source| source.get(frame_index)).map_or(0.0, |sample| f64::from(*sample) * (before[input] + (after[input] - before[input]) * part));
            *mixed = trimmed(0) * (1.0 - share) + trimmed(1) * share;
        }
    }
    (strip.inputs.mix, strip.sensitivity_gain, strip.inputs.second.sensitivity_gain) = (share, after[0], after[1]);
}

/// Puts the fade and the trims of a strip that has no audio now at their targets, for the next audio.
pub(crate) fn settle_without_audio(strip: &mut Strip) {
    strip.inputs.mix = if strip.input_in_use() == 2 { 1.0 } else { 0.0 };
    strip.inputs.peaks.iter_mut().for_each(Vec::clear);
}

/// Gives the parameters of the two inputs of each strip (XTM #429). They come after every older parameter.
///
/// Why last: IS-12 numbers its objects in the order of the list, so a new parameter must not move an older one.
pub(crate) fn parameters() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    const MODULE: &str = "faders";
    const API_PATH: &str = "/api/faders";
    let sensitivity_range = SENSITIVITY_RANGE;
    let mut parameters = Vec::new();
    for number in 1..=crate::STRIPS {
        let (pointer, path, name) = (format!("/channels/{}", number - 1), format!("faders/{number}"), format!("FADERS {number}"));
        let channel_body = |key: &str| format!(r#"{{"ch": {number}, "{key}": $v}}"#);
        let second_body = |key: &str| format!(r#"{{"ch": {number}, "second": {{"{key}": $v}}}}"#);
        parameters.push(Parameter::text(MODULE, format!("{path}/second/input"), format!("{name} · INPUT 2")).read(API_PATH, format!("{pointer}/second/flow")).write(API_PATH, second_body("flow")).on_air());
        parameters.push(Parameter::number(MODULE, format!("{path}/second/sens"), format!("{name} · INPUT 2 SENSITIVITY"), sensitivity_range[0], sensitivity_range[1], "dB", 0.1).read(API_PATH, format!("{pointer}/second/sens_db")).write(API_PATH, second_body("sens_db")));
        parameters.push(Parameter::options(MODULE, format!("{path}/input_pick"), format!("{name} · INPUT PICK"), &["1", "2"]).read(API_PATH, format!("{pointer}/input")).write(API_PATH, channel_body("input")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/trims_linked"), format!("{name} · SENSITIVITY LINK")).read(API_PATH, format!("{pointer}/trims_linked")).write(API_PATH, channel_body("trims_linked")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/fall_back"), format!("{name} · FALL BACK")).read(API_PATH, format!("{pointer}/fall_back")).write(API_PATH, channel_body("fall_back")));
        // Read only: what the rack hears, and the tally of each input.
        parameters.push(Parameter::options(MODULE, format!("{path}/input_in_use"), format!("{name} · INPUT IN USE"), &["1", "2"]).read(API_PATH, format!("{pointer}/input_in_use")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/first/on_air"), format!("{name} · INPUT 1 ON AIR")).read(API_PATH, format!("{pointer}/inputs_on_air/0")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/second/on_air"), format!("{name} · INPUT 2 ON AIR")).read(API_PATH, format!("{pointer}/inputs_on_air/1")));
    }
    parameters
}

#[cfg(test)]
#[path = "second_input_tests.rs"]
mod tests;
