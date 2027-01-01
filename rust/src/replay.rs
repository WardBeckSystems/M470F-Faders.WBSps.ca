// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! REPLAY (XTM (Ward-Beck XTM console) #430): a set of strips changes from its inputs to the playback of the recorder
//! (SPROCKETS), and back, so a recorded show is mixed again on the same faders.
//!
//! - Each strip has `replay_set` (in the set; saved in faders.json) and `replay` (on playback now; never saved: after a
//!   restart of the Audio Tap every strip is live).
//! - The playback of strip `n` is the flow `wbs-sprockets-strip-<n>`. It is its own source, not input 2: the two inputs
//!   of a strip (second_input.rs), their pick and their SENSITIVITY are never written by REPLAY.
//! - `Strip::source` (second_input.rs) gives the playback flow of a strip that is on playback.
//! - A snapshot never holds the three parameters (the Audio Tap's apps/snapshot/src/scope.rs).
//!
//! What is here now: the set, the status and the parameters. The switch itself (`{"replay": true}`) refuses with its
//! reason: the mix has no place for the playback flows yet, and the recorder does not play its files yet. `{"replay":
//! false}` is always taken: going back to live is one press, always.
//!
//! Why a separate file: lib.rs is near the limit of one file.

use crate::{rack, Strip};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{json, Value};
use wbs_rackio::lock;

/// Why the switch refuses in this Audio Tap. Why one text: the page shows it, and the test reads it.
pub(crate) const NOT_BUILT: &str = "replay: this Audio Tap cannot put strips on playback yet (the set is kept)";
/// What the switch says with nothing in the set.
pub(crate) const EMPTY_SET: &str = "replay: no strip is in the set (replay_set)";

/// Gives the name of the playback flow of strip `number` (1 … 128), as the recorder writes it.
pub fn playback_flow(number: usize) -> String {
    format!("wbs-sprockets-strip-{number}")
}

/// Gives the strips that have a live source, for the recorder: `{"strips": [{"strip": 5, "flow": "wbs-mic-5", "label":
/// "HOST", "stereo": false}]}`. The flow is that of the input in use, never a playback flow: a capture during REPLAY
/// must not record the playback.
///
/// Why: SPROCKETS puts each strip on its own tracks (`record_strips`), and names the strip in the sidecar of the file,
/// so that REPLAY finds the tracks of each strip. A module does not call another module: they meet in the registry of
/// wbs_rackio (`manifest::register_anc`), which also puts this list in the sidecar of each recording.
pub(crate) fn strips_for_the_recorder() -> Value {
    let state = lock(rack());
    json!({"strips": live_strips(&state.strips)})
}

/// Gives the list of `strips_for_the_recorder` for `strips`.
fn live_strips(strips: &[Strip]) -> Vec<Value> {
    strips
        .iter()
        .enumerate()
        .filter_map(|(strip_index, strip)| {
            let (flow, label) = if strip.input_in_use() == 2 { (&strip.inputs.second.flow, &strip.inputs.second.label) } else { (&strip.flow, &strip.label) };
            (!flow.is_empty()).then(|| json!({"strip": strip_index + 1, "flow": flow, "label": label, "stereo": strip.stereo}))
        })
        .collect()
}

/// REPLAY on one strip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playback {
    /// The strip is in the set that REPLAY flips. Saved.
    pub in_set: bool,
    /// The strip is on playback now. Never saved.
    pub on: bool,
    /// The playback flow while `on` ("" while live).
    pub flow: String,
}

/// REPLAY of one channel in the GET reply.
#[derive(Serialize, JsonSchema, Clone, Debug, PartialEq, Default)]
pub struct PlaybackReply {
    /// The channel is in the set that REPLAY flips.
    pub replay_set: bool,
    /// The channel is on playback now: its source is `replay_flow`, not an input.
    pub replay: bool,
    /// The playback flow while `replay` ("" while live).
    pub replay_flow: String,
}

/// Gives REPLAY of `strip` for the GET reply.
pub(crate) fn reply(strip: &Strip) -> PlaybackReply {
    PlaybackReply { replay_set: strip.playback.in_set, replay: strip.playback.on, replay_flow: strip.playback.flow.clone() }
}

/// A strip of the set that stays live, with the cause.
#[derive(Serialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct LiveStrip {
    /// The channel number, 1 … 128.
    pub strip: usize,
    /// Why it is not on playback, in words for the operator.
    pub cause: String,
}

/// REPLAY of the console in the GET reply: `replay`.
#[derive(Serialize, JsonSchema, Clone, Debug, PartialEq, Default)]
pub struct ReplayReply {
    /// REPLAY is on: the strips of the set are on playback, or named in `live`.
    pub on: bool,
    /// The channels of the set, 1 … 128.
    pub strips: Vec<usize>,
    /// The channels of the set that stay live while REPLAY is on, each with its cause.
    pub live: Vec<LiveStrip>,
}

/// Gives REPLAY of the console for the GET reply.
pub(crate) fn status(replay_on: bool, strips: &[Strip]) -> ReplayReply {
    let numbered = || strips.iter().enumerate().map(|(strip_index, strip)| (strip_index + 1, strip));
    ReplayReply {
        on: replay_on,
        strips: numbered().filter(|(_, strip)| strip.playback.in_set).map(|(number, _)| number).collect(),
        live: if replay_on { numbered().filter(|(_, strip)| strip.playback.in_set && !strip.playback.on).map(|(number, _)| LiveStrip { strip: number, cause: "no playback".into() }).collect() } else { Vec::new() },
    }
}

/// The REPLAY switch in a POST: `{"replay": true}`. Why: the REPLAY key, the parameter `faders/replay` and LOGIC send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ReplaySet {
    /// true: the strips of the set go to playback. false: every strip goes back to its inputs.
    pub replay: bool,
}

/// Puts strip `strip` in the set or takes it out. Gives true when it changed. A strip that is on playback stays on it:
/// a change of the set counts at the next flip.
pub(crate) fn apply_set(strip: &mut Strip, in_set: Option<bool>) -> bool {
    match in_set {
        Some(wanted) if wanted != strip.playback.in_set => {
            strip.playback.in_set = wanted;
            true
        }
        _ => false,
    }
}

/// Puts every strip back on its inputs. Why: going back to live never waits and never fails.
pub(crate) fn go_live(strips: &mut [Strip]) {
    for strip in strips {
        strip.playback.on = false;
        strip.playback.flow.clear();
    }
}

/// Applies the REPLAY switch. Off is always taken. On is refused with its reason: with nothing in the set, and (in
/// this Audio Tap) because the mix cannot play the playback flows yet. A refusal changes nothing.
pub(crate) fn switch(setting: &ReplaySet) -> Result<(), String> {
    let mut state = lock(rack());
    if !setting.replay {
        state.replay_on = false;
        go_live(&mut state.strips);
        return Ok(());
    }
    if !state.strips.iter().any(|strip| strip.playback.in_set) {
        return Err(EMPTY_SET.into());
    }
    Err(NOT_BUILT.into())
}

/// Gives the parameters of REPLAY (XTM #430). They come after every older parameter.
///
/// Why last: IS-12 of NMOS (Networked Media Open Specifications) numbers its objects in the
/// order of the list, so a new parameter must not move an older one. The switch can take microphones off air and put
/// them back, so it is marked `on_air`.
pub(crate) fn parameters() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    const MODULE: &str = "faders";
    const API_PATH: &str = "/api/faders";
    let mut parameters = vec![Parameter::boolean(MODULE, "faders/replay", "FADERS · REPLAY").read(API_PATH, "/replay/on").write(API_PATH, r#"{"replay": $v}"#).on_air()];
    for number in 1..=crate::STRIPS {
        let (pointer, path, name) = (format!("/channels/{}", number - 1), format!("faders/{number}"), format!("FADERS {number}"));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/replay_set"), format!("{name} · IN THE REPLAY SET")).read(API_PATH, format!("{pointer}/replay_set")).write(API_PATH, format!(r#"{{"ch": {number}, "replay_set": $v}}"#)));
        // Read only: the strip is on playback now.
        parameters.push(Parameter::boolean(MODULE, format!("{path}/replay"), format!("{name} · ON PLAYBACK")).read(API_PATH, format!("{pointer}/replay")));
    }
    parameters
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The source of a strip on playback is its playback flow; the two inputs and their pick stay as they are.
    #[test]
    fn a_strip_on_playback_names_its_playback_flow() {
        let mut strip = Strip::new();
        strip.flow = "wbs-host".into();
        strip.inputs.second.flow = "wbs-spare".into();
        strip.inputs.pick = 2;
        assert_eq!(strip.source(), "wbs-spare");
        strip.playback = Playback { in_set: true, on: true, flow: playback_flow(5) };
        assert_eq!(strip.source(), "wbs-sprockets-strip-5");
        assert_eq!((strip.flow.as_str(), strip.inputs.second.flow.as_str(), strip.inputs.pick), ("wbs-host", "wbs-spare", 2), "REPLAY never writes the inputs");
        go_live(std::slice::from_mut(&mut strip));
        assert_eq!(strip.source(), "wbs-spare");
        assert!(strip.playback.in_set, "going live keeps the set");
    }

    /// The recorder gets each strip with a live source: the input in use, also for a strip on playback.
    #[test]
    fn the_recorder_gets_the_live_source_of_each_strip() {
        let mut strips = vec![Strip::new(), Strip::new(), Strip::new()];
        (strips[0].flow, strips[0].label, strips[0].stereo) = ("wbs-band".into(), "BAND".into(), true);
        (strips[2].flow, strips[2].inputs.second.flow, strips[2].inputs.second.label, strips[2].inputs.pick) = ("wbs-host".into(), "wbs-spare".into(), "SPARE".into(), 2);
        strips[2].playback = Playback { in_set: true, on: true, flow: playback_flow(3) };
        assert_eq!(live_strips(&strips), vec![json!({"strip": 1, "flow": "wbs-band", "label": "BAND", "stereo": true}), json!({"strip": 3, "flow": "wbs-spare", "label": "SPARE", "stereo": false})]);
    }

    /// The status reads the source the same way (the signal path and the mix manifest read the status).
    #[test]
    fn the_status_names_the_playback_flow() {
        let live = json!({"flow": "wbs-host", "replay": false, "replay_flow": ""});
        let playing = json!({"flow": "wbs-host", "input_in_use": 2, "second": {"flow": "wbs-spare"}, "replay": true, "replay_flow": "wbs-sprockets-strip-5"});
        let older = json!({"flow": "wbs-host"});
        assert_eq!(crate::second_input::source_of(&live), "wbs-host");
        assert_eq!(crate::second_input::source_of(&playing), "wbs-sprockets-strip-5");
        assert_eq!(crate::second_input::source_of(&older), "wbs-host");
    }

    /// The set is saved, the playback is not: after a restart every strip is live, and the set is there.
    #[test]
    fn a_restart_keeps_the_set_and_is_live() {
        let mut strips = vec![Strip::new(), Strip::new()];
        strips[1].playback = Playback { in_set: true, on: true, flow: playback_flow(2) };
        let kept = json!({"channels": [crate::store::strip_json(&strips[0]), crate::store::strip_json(&strips[1])]});
        assert_eq!(kept["channels"][1]["replay_set"], json!(true));
        assert!(kept["channels"][1].get("replay").is_none() && kept["channels"][1].get("replay_flow").is_none(), "the playback is never saved");
        let mut loaded = vec![Strip::new(), Strip::new()];
        crate::store::load_into(&kept, &mut loaded);
        assert_eq!(loaded[0].playback, Playback::default());
        assert_eq!(loaded[1].playback, Playback { in_set: true, on: false, flow: String::new() });
        // A file from before REPLAY has no key: not in the set.
        crate::store::load_into(&json!({"channels": [{}, {}]}), &mut loaded);
        assert_eq!(loaded[1].playback, Playback::default());
    }

    /// The status lists the set, and names the strips of the set that stay live while REPLAY is on.
    #[test]
    fn the_status_lists_the_set_and_the_live_strips() {
        let mut strips = vec![Strip::new(), Strip::new(), Strip::new()];
        strips[0].playback.in_set = true;
        strips[2].playback = Playback { in_set: true, on: true, flow: playback_flow(3) };
        assert_eq!(status(false, &strips), ReplayReply { on: false, strips: vec![1, 3], live: Vec::new() });
        assert_eq!(status(true, &strips).live, vec![LiveStrip { strip: 1, cause: "no playback".into() }]);
    }

    /// A change of the set is told one time, and a strip on playback stays on it.
    #[test]
    fn the_set_changes_only_when_it_differs() {
        let mut strip = Strip::new();
        assert!(!apply_set(&mut strip, None) && !apply_set(&mut strip, Some(false)));
        assert!(apply_set(&mut strip, Some(true)) && strip.playback.in_set);
        strip.playback.on = true;
        assert!(apply_set(&mut strip, Some(false)));
        assert!(strip.playback.on, "the change counts at the next flip");
    }

    /// The parameters: the switch first and marked on air, then the set and the read-only playback of each strip.
    #[test]
    fn the_parameters_of_replay() {
        let parameters = parameters();
        assert_eq!(parameters.len(), 1 + 2 * crate::STRIPS);
        assert_eq!(parameters[0].path, "faders/replay");
        assert!(parameters[0].on_air);
        assert_eq!(parameters[1].path, "faders/1/replay_set");
        assert_eq!(parameters[2].path, "faders/1/replay");
        assert!(parameters[2].set.is_none(), "read only");
    }
}
