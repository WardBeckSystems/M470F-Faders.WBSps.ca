// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the typed GET /api/faders reply (types.rs) and POST body (body.rs), XTM.WBSps.ca#22.
//!
//! - `same_json_as_before`: the typed reply gives the same JSON (JavaScript Object Notation) as the `json!` reply before it, so the faces do not
//!   change.
//! - `schema_is_current`: schema/faders.schema.json is the schema of the reply now. A change to types.rs fails it until
//!   the file is written again: `WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders schema_is_current`, then commit the file
//!   and run `node tools/gen-types.mjs` in the XTM (Ward-Beck XTM console).
//! - `typed_bodies_parse_back`, `parse_is_loose_and_errors`, `post_schema_is_current`: the same for the POST body.

use super::*;

/// Gives the reply of rack `r` as the `json!` code gave it before types.rs (kept here word for word).
///
/// Why: `same_json_as_before` compares the typed reply with it.
fn json_before(state: &Rack) -> Value {
    let channels: Vec<Value> = state
        .strips
        .iter()
        .enumerate()
        .map(|(strip_index, strip)| {
            let width = if strip.stereo { 2 } else { 1 };
            let mut levels = peaks_in_decibels(&strip.peak);
            levels.resize(width, -120.0);
            let mut channel = json!({"ch": strip_index + 1, "stereo": strip.stereo, "flow": strip.flow, "label": strip.label, "sens_db": strip.sensitivity_decibels, "filt": strip.inserts[0], "comp": strip.inserts[1],
                "filt_module": insert_module(strip_index, 0), "comp_module": insert_module(strip_index, 1), "ins": strip.point, "ins_send": insert_send_flow(strip_index), "ins_ret": insert_return_flow(strip_index), "ins_label": strip.insert_label, "ins_pre_eq": strip.before_equaliser, "ins_pre_eq_send": before_equaliser_send_flow(strip_index), "ins_pre_eq_ret": before_equaliser_return_flow(strip_index), "ins_pre_eq_label": strip.before_equaliser_label, "ins_post": strip.after_fader, "ins_post_send": after_fader_send_flow(strip_index), "ins_post_ret": after_fader_return_flow(strip_index), "ins_post_label": strip.after_fader_label, "level_db": strip.level_decibels, "pan": strip.pan, "push": strip.push, "pull": strip.pull, "on": strip.on, "solo": strip.solo, "solo_safe": strip.solo_safe, "pfl": strip.before_fader_listen, "afl": strip.after_fader_listen,
                "m1": strip.master_1, "m2": strip.master_2, "subs": strip.subs, "gca": strip.group_control_amplifier, "aux": strip.auxiliary_sends.iter().map(|send| json!({"level_db": send.level_decibels, "pre": send.before_fader, "on": send.on, "pan": send.pan, "rear": send.rear})).collect::<Vec<_>>(),
                "dbfs": levels, "tracks": [], "track_pan": false, "fader_open": strip.fader_is_open});
            // The keys of the two inputs (second_input.rs), in a second step: one `json!` cannot hold more keys.
            let inputs = json!({"input": strip.inputs.pick, "input_in_use": strip.input_in_use(), "second": {"flow": strip.inputs.second.flow, "label": strip.inputs.second.label, "sens_db": strip.inputs.second.sensitivity_decibels},
                "trims_linked": strip.inputs.trims_linked, "fall_back": strip.inputs.fall_back, "input_dbfs": strip.inputs.peaks.iter().map(|peaks| peaks_in_decibels(peaks)).collect::<Vec<_>>(), "inputs_on_air": strip.inputs_on_air()});
            for (key, value) in inputs.as_object().into_iter().flatten() {
                channel[key.as_str()] = value.clone();
            }
            // The keys of REPLAY (replay.rs).
            channel["replay_set"] = json!(strip.playback.in_set);
            channel["replay"] = json!(strip.playback.on);
            channel["replay_flow"] = json!(strip.playback.flow);
            // On air (on_air.rs) and line-up tone (tone.rs): nothing in a rack that was just made.
            channel["on_air"] = json!(false);
            channel["tone"] = json!(false);
            channel["tone_from"] = json!("");
            channel
        })
        .collect();
    let bus = |bus_index: usize| {
        let mut levels = peaks_in_decibels(&state.bus_peak[bus_index]);
        levels.resize(OUTPUTS[bus_index].2, -120.0);
        json!({"flow": OUTPUTS[bus_index].0, "dbfs": levels})
    };
    let mut auxiliary_bus = bus(2);
    // The level of each channel of each auxiliary: two channels in a rack with no 5.1 source.
    auxiliary_bus["channel_dbfs"] = state.auxiliary_peak.iter().map(|peak| { let mut levels = peaks_in_decibels(peak); levels.resize(2, -120.0); json!(levels) }).collect();
    let summing_outputs: Vec<Value> = (0..SUMMING_OUTPUTS)
        .filter(|output_index| state.summing_outputs[*output_index].is_some())
        .map(|output_index| {
            let (flow, label) = summing_output(output_index);
            json!({"flow": flow, "label": label, "bus": if output_index < SUBS { "sub" } else { "aux" }, "n": if output_index < SUBS { output_index + 1 } else { output_index - SUBS + 1 }})
        })
        .collect();
    let groups: Vec<Value> = state
        .groups
        .iter()
        .enumerate()
        .map(|(group_index, group)| {
            let mut levels = peaks_in_decibels(&group.peak);
            levels.resize(if group.flow.is_empty() { 1 } else { group.channels.max(1) }, -120.0);
            json!({"group": group_index + 1, "sub": group_index + 1, "flow": group.flow, "label": if group.flow.is_empty() { format!("SUB {}", group_index + 1) } else { group.label.clone() }, "channels": if group.flow.is_empty() { 1 } else { group.channels }, "filt": group.inserts[0], "comp": group.inserts[1], "filt_module": group_insert_module(group_index, 0), "comp_module": group_insert_module(group_index, 1), "ins": group.point, "ins_send": group_insert_send_flow(group_index), "ins_ret": group_insert_return_flow(group_index), "ins_label": group.insert_label, "level_db": group.level_decibels, "on": group.on, "m1": group.master_1, "m2": group.master_2,
                "aux": group.auxiliary_sends.iter().map(|send| json!({"level_db": send.level_decibels, "pre": send.before_fader, "on": send.on, "pan": send.pan, "rear": send.rear})).collect::<Vec<_>>(), "dbfs": levels, "fader_open": group.fader_is_open, "on_air": false, "tone": false, "tone_from": ""})
        })
        .collect();
    let auxiliary_masters: Vec<Value> = state.auxiliary_masters.iter().zip(&TALK).map(|(master, talk)| json!({"level_db": master.level_decibels, "on": master.on, "talk": talk.load(Ordering::Relaxed), "channels": 2, "pre_rule": master.before_fader_rule.word()})).collect();
    let group_control_amplifiers: Vec<Value> = state.group_control_amplifiers.iter().enumerate().map(|(amplifier_index, amplifier)| json!({"gca": amplifier_index + 1, "level_db": amplifier.level_decibels, "on": amplifier.on, "strips": state.strips.iter().enumerate().filter(|(_, strip)| strip.group_control_amplifier == amplifier_index + 1).map(|(strip_index, _)| strip_index + 1).collect::<Vec<_>>()})).collect();
    json!({"channels": channels, "groups": groups, "aux_masters": auxiliary_masters, "gcas": group_control_amplifiers, "buses": {"master": bus(0), "sub": bus(1), "aux": auxiliary_bus}, "outs": summing_outputs, "error": state.error, "pfl_point": state.listen_point.name(), "solo_in_place": state.solo_in_place, "listen_clear": state.strips.iter().any(|strip| strip.solo || strip.before_fader_listen || strip.after_fader_listen), "listen": crate::listen::triggers(&state.strips, state.solo_in_place), "tracks": crate::tracks::replies(state), "track_feeds": crate::tracks::feed_replies(state), "replay": {"on": state.replay_on, "strips": state.strips.iter().enumerate().filter(|(_, strip)| strip.playback.in_set).map(|(strip_index, _)| strip_index + 1).collect::<Vec<_>>(), "live": []}, "on_air": false, "tone": false})
}

/// Checks that the typed reply is the same JSON text (keys, order, numbers) as before, for a new rack and a changed one.
#[test]
fn same_json_as_before() {
    let mut state = Rack::new();
    let text = |rack_state: &Rack| (serde_json::to_string(&reply(rack_state)).unwrap(), serde_json::to_string(&json_before(rack_state)).unwrap());
    let (now, before) = text(&state);
    assert_eq!(now, before);
    let strip = &mut state.strips[2];
    strip.flow = "wbs-test".into();
    strip.label = "TEST".into();
    strip.peak = vec![0.5];
    strip.level_decibels = -6.5;
    strip.subs[3] = true;
    strip.auxiliary_sends[1] = AuxiliarySend { level_decibels: -3.0, before_fader: true, on: false, pan: Some(0.25), rear: 0.5 };
    let group = &mut state.groups[1];
    group.flow = "wbs-surround".into();
    group.label = "5.1".into();
    group.channels = 6;
    group.peak = vec![0.25; 6];
    state.auxiliary_masters[3] = AuxiliaryMaster { level_decibels: -12.0, on: false, before_fader_rule: BeforeFaderRule::CutWhenOpen };
    state.strips[2].fader_is_open = false;
    let inputs = &mut state.strips[2].inputs;
    (inputs.second.flow, inputs.second.label, inputs.second.sensitivity_decibels) = ("wbs-spare".into(), "SPARE".into(), -4.0);
    (inputs.pick, inputs.trims_linked, inputs.fall_back, inputs.peaks) = (2, true, true, [vec![0.5], vec![0.25]]);
    state.strips[4].playback.in_set = true;
    state.bus_peak[0] = vec![1.0, 0.1];
    state.auxiliary_peak[1] = vec![0.5, 0.25];
    state.error = "an error".into();
    let (now, before) = text(&state);
    assert_eq!(now, before);
}

/// Checks that a summing output gives `bus` as "sub" / "aux", as the `json!` reply did.
#[test]
fn sum_out_bus_names() {
    let output = types::SumOut { flow: "wbs-faders-a2".into(), label: "FADERS AUX 2".into(), bus: types::OutBus::Aux, number: 2 };
    assert_eq!(serde_json::to_value(&output).unwrap(), json!({"flow": "wbs-faders-a2", "label": "FADERS AUX 2", "bus": "aux", "n": 2}));
    assert_eq!(serde_json::to_value(types::OutBus::Sub).unwrap(), json!("sub"));
}

/// Checks that schema/faders.schema.json is the JSON Schema of the reply now (`WBS_SCHEMA_BLESS=1` writes it).
///
/// Why: the XTM makes the TypeScript types of the face from this file; a change here that is not committed would
/// leave the face on the old types.
#[test]
fn schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/faders.schema.json");
    let now = serde_json::to_string_pretty(&schemars::schema_for!(types::Faders)).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|value| value == "1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the reply now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}

/// Checks that each typed POST body, as JSON, parses back to itself: every key of the schema is read by `parse`.
///
/// Why: `post` applies only what `parse` gives. A key renamed in body.rs but not in `parse` (or the other way) would
/// be dropped without an error; this test fails on it.
#[test]
fn typed_bodies_parse_back() {
    use body::*;
    let subs = |change| ChannelSet { channel: 48, subs: Some(change), ..Default::default() };
    let bodies = [
        FadersPost::Channel(ChannelSet { channel: 3, flow: Some("wbs-test".into()), level_decibels: Some(-6.5), pan: Some(-0.5), push: Some(0.25), pull: Some(0.75), sensitivity_decibels: Some(4.0), equaliser: Some(true), compressor: Some(false), insert: Some(true), before_equaliser_insert: Some(true), after_fader_insert: Some(false), on: Some(false), solo: Some(true), solo_safe: None, before_fader_listen: None, after_fader_listen: None, master_1: Some(false), master_2: Some(true), subs: None, gca: None, stereo: Some(true), tracks: Some([("3".to_string(), true)].into()), track_pan: Some(true), replay_set: Some(true), inputs: second_input::InputKeys { second: Some(second_input::SecondInputSet { flow: Some("wbs-spare".into()), sensitivity_decibels: Some(-4.0) }), input: Some(2), trims_linked: Some(true), fall_back: Some(false) } }),
        FadersPost::Track(TrackOutputSet { track: 32, level_decibels: Some(-3.0), on: Some(false) }),
        FadersPost::ToneOff(ToneOffSet { tone_off: true }),
        FadersPost::TrackFeed(TrackFeedSet { feed: 8, flow: Some("wbs-test".into()), tracks: Some([("1".to_string(), false)].into()) }),
        FadersPost::Replay(crate::replay::ReplaySet { replay: true }),
        FadersPost::Channel(subs(SubsSet::All(vec![true, false, true, false, false, false, false, true]))),
        FadersPost::Channel(subs(SubsSet::Some([("4".to_string(), true)].into_iter().collect()))),
        FadersPost::ChannelAuxiliary(ChannelAuxiliarySet { channel: 1, auxiliary: 4, level_decibels: Some(5.0), before_fader: Some(true), on: Some(false), pan: None, follow: Some(true), rear: Some(1.0) }),
        FadersPost::Group(GroupSet { group: 8, flow: Some(String::new()), level_decibels: Some(-10.0), on: Some(false), master_1: Some(true), master_2: Some(false), equaliser: Some(true), compressor: Some(true), insert: Some(false) }),
        FadersPost::GroupAuxiliary(GroupAuxiliarySet { group: 2, auxiliary: 3, level_decibels: Some(-20.0), before_fader: Some(false), on: Some(true), pan: Some(-0.5), follow: None, rear: None }),
        FadersPost::AuxiliaryMaster(AuxiliaryMasterSet { auxiliary_master: 2, level_decibels: Some(-3.0), on: Some(false), before_fader_rule: Some(BeforeFaderRule::CutWhenClosed) }),
    ];
    for body in bodies {
        let Value::Object(d) = serde_json::to_value(&body).unwrap() else { panic!("{body:?} is not an object") };
        assert_eq!(body::parse(&d).unwrap(), body, "{d:?}");
    }
}

/// Checks that `parse` stays as loose as `post` was (switches truthy, numbers clamped, `subs` as a map) and gives the
/// same errors.
///
/// Why: the parameters of IS-07, IS-12 and LOGIC send 1 / 0 and one SUB at a time.
#[test]
fn parse_is_loose_and_errors() {
    use body::*;
    let parse = |value: Value| body::parse(value.as_object().unwrap());
    let parsed = parse(json!({"ch": 2, "on": 0, "solo": "on", "level_db": 99, "subs": {"8": 1}})).unwrap();
    assert_eq!(parsed, FadersPost::Channel(ChannelSet { channel: 2, on: Some(false), solo: Some(true), level_decibels: Some(15.0), subs: Some(SubsSet::Some([("8".to_string(), true)].into_iter().collect())), ..Default::default() }));
    assert!(SubsSet::Some([("8".to_string(), true)].into_iter().collect()).applied([false; SUBS])[7]);
    assert_eq!(parse(json!({"ch": 0})).unwrap_err(), format!("ch must be 1 … {STRIPS}"));
    assert_eq!(parse(json!({"group": 9})).unwrap_err(), "group must be 1 … 8");
    assert_eq!(parse(json!({"aux_master": 9})).unwrap_err(), "aux_master must be 1 … 8");
    assert_eq!(parse(json!({"aux_master": 3, "pre_rule": "sometimes"})).unwrap_err(), "pre_rule is one of channel_on, cut_when_closed, cut_when_open");
    assert_eq!(parse(json!({"aux_master": 3, "pre_rule": "cut_when_open"})).unwrap(), FadersPost::AuxiliaryMaster(AuxiliaryMasterSet { auxiliary_master: 3, before_fader_rule: Some(BeforeFaderRule::CutWhenOpen), ..Default::default() }));
    assert_eq!(parse(json!({"ch": 1, "aux": 9})).unwrap_err(), "aux must be 1 … 8");
    assert_eq!(parse(json!({"ch": 1, "pan": "left"})).unwrap_err(), "pan must be a number (-1 … 1)");
    assert_eq!(parse(json!({"ch": 1, "subs": {"9": true}})).unwrap_err(), "subs {n: bool}: n is 1 … 8");
    assert_eq!(parse(json!({"ch": 1, "flow": "wbs-faders-master"})).unwrap_err(), "channel 1 cannot take the bucket's own output wbs-faders-master");
    assert_eq!(parse(json!({"group": 1, "flow": "wbs-faders-aux"})).unwrap_err(), "sub-group 1 cannot take the bucket's own master or aux wbs-faders-aux");
    // `group` wins over `aux_master`, and that over `ch`.
    assert!(matches!(parse(json!({"group": 1, "aux_master": 1, "ch": 1})).unwrap(), FadersPost::Group(_)));
    assert!(matches!(parse(json!({"aux_master": 1, "ch": 1})).unwrap(), FadersPost::AuxiliaryMaster(_)));
}

/// Checks that schema/faders-post.schema.json is the JSON Schema of the POST body now (`WBS_SCHEMA_BLESS=1` writes
/// it).
///
/// Why: the XTM makes the TypeScript type of the face's `set` from this file.
#[test]
fn post_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/faders-post.schema.json");
    // A key not sent is no change, and null is not a value: an Option is its type alone, not [T, null].
    let generator = schemars::gen::SchemaSettings::draft07().with(|settings| settings.option_add_null_type = false).into_generator();
    let now = serde_json::to_string_pretty(&generator.into_root_schema_for::<body::FadersPost>()).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the POST body now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders post_schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}

/// GCA (Group Control Amplifier): `{gca}` alone is a master, `{ch, gca}` puts a strip on one; a strip on GCA 3 at −80 decibels (off) is silent.
#[test]
fn gca_posts_and_gain() {
    let parse = |value: Value| crate::body::parse(value.as_object().unwrap());
    assert!(matches!(parse(json!({"gca": 3, "level_db": -10.0})).unwrap(), FadersPost::Gca(crate::body::GcaSet { gca: 3, level_decibels: Some(_), on: None })));
    assert!(matches!(parse(json!({"ch": 2, "gca": 3})).unwrap(), FadersPost::Channel(ChannelSet { channel: 2, gca: Some(3), .. })));
    assert_eq!(parse(json!({"gca": 9})).unwrap_err(), "gca must be 1 … 8");
    assert_eq!(parse(json!({"ch": 1, "gca": 9})).unwrap_err(), "gca must be 0 … 8");
    let mut group_control_amplifiers = [crate::GROUP_CONTROL_AMPLIFIER_START; crate::GROUP_CONTROL_AMPLIFIERS];
    let mut strip = crate::Strip::new();
    assert_eq!(crate::group_control_amplifier_gain(&group_control_amplifiers, &strip), 1.0);
    strip.group_control_amplifier = 3;
    group_control_amplifiers[2].level_decibels = crate::FADER_RANGE[0];
    assert_eq!(crate::group_control_amplifier_gain(&group_control_amplifiers, &strip), 0.0);
    assert_eq!(strip.coefficients_with_amplifier(false, 0.0)[0], 0.0);
    group_control_amplifiers[2] = crate::GroupControlAmplifier { level_decibels: -6.0, on: true };
    assert!((strip.coefficients_with_amplifier(false, crate::group_control_amplifier_gain(&group_control_amplifiers, &strip))[0] - strip.coefficients()[0] * 10f64.powf(-6.0 / 20.0)).abs() < 1e-9);
}
