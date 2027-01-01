// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the rack in faders.json, beside the log, with the loads of older files.
//!
//! Why a separate file: the save and the restore are one job, apart from the API (Application Programming Interface) and the mix. lib.rs calls `save`
//! after each POST and `restore` from `start`.

use crate::before_fader_rule::BeforeFaderRule;
use crate::{AUXILIARIES, own_out, rack, AuxiliarySend, AuxiliaryMaster, GroupControlAmplifier, Group, Strip, AUXILIARY_MASTER_START, GROUP_CONTROL_AMPLIFIER_START, GROUP_CONTROL_AMPLIFIERS, AUXILIARY_RANGE, FADER_RANGE, SENSITIVITY_RANGE, SUBS};
use serde_json::{json, Value};
use std::path::PathBuf;
use wbs_rackio::lock;

/// Gives the path of faders.json, beside the log. Why: the settings stay with the other files of the Tap.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("faders.json")
}

/// Gives a send as faders.json keeps it. Why: the strips and the groups have the same four sends.
fn auxiliary_send_json(send: &AuxiliarySend) -> Value {
    json!({"level_db": send.level_decibels, "pre": send.before_fader, "on": send.on, "pan": send.pan, "rear": send.rear})
}

/// Gives a strip as faders.json keeps it, with each value. Why: `save` writes it, less the defaults. The listen keys (SOLO,
/// PFL, AFL) are not kept: a restart must not come back with strips cut from MASTER and SUB. The label is the
/// last known name of the flow: the face shows it when the flow is gone (XTM (Ward-Beck XTM console)#161).
pub(crate) fn strip_json(strip: &Strip) -> Value {
    let mut kept = json!({"flow": strip.flow, "stereo": strip.stereo, "label": strip.label, "sens_db": strip.sensitivity_decibels, "filt": strip.inserts[0], "comp": strip.inserts[1], "ins": strip.point, "ins_pre_eq": strip.before_equaliser, "ins_post": strip.after_fader, "level_db": strip.level_decibels, "pan": strip.pan, "push": strip.push, "pull": strip.pull, "on": strip.on, "solo_safe": strip.solo_safe, "m1": strip.master_1, "m2": strip.master_2,
        "subs": strip.subs, "gca": strip.group_control_amplifier, "tracks": strip.tracks.assigned.numbers(), "track_pan": strip.tracks.pan, "aux": strip.auxiliary_sends.iter().map(auxiliary_send_json).collect::<Vec<_>>()});
    for (key, value) in crate::second_input::saved(strip) {
        kept[key] = value;
    }
    // REPLAY: the set is kept, the playback is not (replay.rs).
    kept["replay_set"] = json!(strip.playback.in_set);
    kept
}

/// Gives a sub-group as faders.json keeps it, with each value. Why: `save` writes it, less the defaults.
fn group_json(group: &Group) -> Value {
    json!({"flow": group.flow, "label": group.label, "filt": group.inserts[0], "comp": group.inserts[1], "ins": group.point, "level_db": group.level_decibels, "on": group.on, "m1": group.master_1, "m2": group.master_2,
        "aux": group.auxiliary_sends.iter().map(auxiliary_send_json).collect::<Vec<_>>()})
}

/// Gives an auxiliary master as faders.json keeps it. Why: `save` writes it, less the defaults.
fn master_json(master: &AuxiliaryMaster) -> Value {
    json!({"level_db": master.level_decibels, "on": master.on, "pre_rule": master.before_fader_rule.word()})
}

/// Removes from `v` each key whose value is the same as in `d`. In a list of sends, a send as new becomes `{}`, so
/// that the others keep their place. A list where each send is as new goes away.
///
/// Why: faders.json goes into the whole-console .WBS file (XTM issue #89). STRIPS (128) strips with the same default sends
/// repeated them in the file. `load_into` and `load_groups` read a missing key as its default.
fn prune(value: Value, default: &Value) -> Value {
    let (Value::Object(mut object), Value::Object(default_object)) = (value, default) else { return Value::Null };
    object.retain(|key, item| default_object.get(key) != Some(item));
    if let (Some(Value::Array(sends)), Some(Value::Array(default_sends))) = (object.get_mut("aux"), default_object.get("aux")) {
        for (send, default_send) in sends.iter_mut().zip(default_sends) {
            *send = prune(std::mem::take(send), default_send);
        }
    }
    Value::Object(object)
}

/// Gives the list `xs` as faders.json keeps it: each item less its defaults (`{}` when it is as new), without the
/// items as new at the end. Why: a missing item at the end reads back as new (`restore` runs on a new rack).
fn pruned_list<Item>(items: &[Item], to: fn(&Item) -> Value, default: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = items.iter().map(|item| prune(to(item), default)).collect();
    while out.last().is_some_and(|last| last.as_object().is_some_and(|object| object.is_empty())) {
        out.pop();
    }
    out
}

/// Gives the settings of the rack as faders.json keeps them: only what differs from a new rack.
///
/// Why: `save` writes it. The tests read it back with `load_into` and `load_groups`.
pub(crate) fn saved(strips: &[Strip], groups: &[Group], masters: &[AuxiliaryMaster]) -> Value {
    json!({
        "channels": pruned_list(strips, strip_json, &strip_json(&Strip::new())),
        "aux_masters": pruned_list(masters, master_json, &master_json(&AUXILIARY_MASTER_START)),
        "groups": pruned_list(groups, group_json, &group_json(&Group::new())),
    })
}

/// Writes the settings of the rack to faders.json. Why: the rack must come back the same after a restart.
pub(crate) fn save() {
    let settings = {
        // The audio thread waits for this lock: it is held for the copy only.
        let state = lock(rack()).clone();
        let mut settings = saved(&state.strips, &state.groups, &state.auxiliary_masters);
        // the GCA (Group Control Amplifier) masters (M470G), only when one is not as new
        if state.group_control_amplifiers.iter().any(|amplifier| *amplifier != GROUP_CONTROL_AMPLIFIER_START) {
            settings["gcas"] = state.group_control_amplifiers.iter().map(|amplifier| json!({"level_db": amplifier.level_decibels, "on": amplifier.on})).collect();
        }
        // the mode of SOLO, only when it is not the start's
        if state.solo_in_place != crate::SOLO_IN_PLACE_AT_START {
            settings["solo_in_place"] = json!(state.solo_in_place);
        }
        // where PFL (pre-fader listen) takes each strip, only when it is not the start's choice
        if state.listen_point != crate::ListenPoint::default() {
            settings["pfl_point"] = json!(state.listen_point.name());
        }
        crate::tracks::save_into(&mut settings, &state.tracks);
        settings
    };
    let path = file();
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    if let Err(error) = std::fs::write(&path, serde_json::to_string_pretty(&settings).unwrap_or_default()) {
        wbs_log::warn("faders", &format!("could not save {}: {error}", path.display()));
    }
}

/// Reads the auxiliary masters of faders.json into `masters`. An older file has no `pre_rule`: then the rule is that of
/// the start (CHANNEL ON alone), and the mix sounds the same.
///
/// Why: each AUXILIARY keeps its level, ON and PRE rule through a restart.
fn load_auxiliary_masters(settings: &Value, masters: &mut [AuxiliaryMaster]) {
    let Some(saved_masters) = settings.get("aux_masters").and_then(Value::as_array) else { return };
    for (master, saved_master) in masters.iter_mut().zip(saved_masters) {
        *master = AuxiliaryMaster { level_decibels: saved_master.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), on: saved_master.get("on").and_then(Value::as_bool).unwrap_or(true), before_fader_rule: saved_master.get("pre_rule").and_then(Value::as_str).and_then(BeforeFaderRule::from_word).unwrap_or_default() };
    }
}

/// Reads faders.json into the rack. Why: `start` gives back the saved rack.
pub(crate) fn restore() {
    let Ok(text) = std::fs::read_to_string(file()) else { return };
    let Ok(settings) = serde_json::from_str::<Value>(&text) else { return };
    let mut state = lock(rack());
    load_into(&settings, &mut state.strips);
    load_groups(&settings, &mut state.groups);
    load_auxiliary_masters(&settings, &mut state.auxiliary_masters);
    state.solo_in_place = settings.get("solo_in_place").and_then(Value::as_bool).unwrap_or(crate::SOLO_IN_PLACE_AT_START);
    state.listen_point = settings.get("pfl_point").and_then(Value::as_str).and_then(crate::ListenPoint::from_name).unwrap_or_default();
    crate::tracks::load(&settings, &mut state.tracks);
    if let Some(amplifiers) = settings.get("gcas").and_then(Value::as_array) {
        for (amplifier_index, amplifier) in amplifiers.iter().take(GROUP_CONTROL_AMPLIFIERS).enumerate() {
            state.group_control_amplifiers[amplifier_index] = GroupControlAmplifier { level_decibels: amplifier.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]), on: amplifier.get("on").and_then(Value::as_bool).unwrap_or(true) };
        }
    }
    start_with_closed_faders(&mut state);
}

/// Judges each fader again after a load: a fader between the two levels of on_air.rs starts as closed.
///
/// Why: the Tap does not know where a fader was before the restart.
fn start_with_closed_faders(state: &mut crate::Rack) {
    state.strips.iter_mut().for_each(|strip| strip.fader_is_open = false);
    state.groups.iter_mut().for_each(|group| group.fader_is_open = false);
    crate::before_fader_rule::update_open_faders(state);
}

/// Gives the saved name of the flow of a strip or a sub-group ("" without a flow, and for a file from before XTM#161).
/// Why: a name without its flow means nothing.
fn label_of(saved: &Value, flow: &str) -> String {
    saved.get("label").and_then(Value::as_str).filter(|_| !flow.is_empty()).unwrap_or_default().to_string()
}

/// Reads the saved sub-groups into `groups`. An older file has none. A file from before the inserts gives both
/// inserts in, as for a new group.
///
/// Why: `restore` and the tests load the groups with it.
pub(crate) fn load_groups(settings: &Value, groups: &mut [Group]) {
    let Some(saved_groups) = settings.get("groups").and_then(Value::as_array) else { return };
    let number = |saved: &Value, key: &str, default: f64| saved.get(key).and_then(Value::as_f64).unwrap_or(default);
    let switch = |saved: &Value, key: &str, default: bool| saved.get(key).and_then(Value::as_bool).unwrap_or(default);
    for (group_index, saved_group) in saved_groups.iter().take(groups.len()).enumerate() {
        let group = &mut groups[group_index];
        group.flow = saved_group.get("flow").and_then(Value::as_str).filter(|flow| !own_out(flow)).unwrap_or_default().to_string();
        group.label = label_of(saved_group, &group.flow);
        group.inserts = [switch(saved_group, "filt", true), switch(saved_group, "comp", true)];
        group.point = switch(saved_group, "ins", false);
        group.level_decibels = number(saved_group, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        group.on = switch(saved_group, "on", true);
        group.master_1 = switch(saved_group, "m1", true);
        group.master_2 = switch(saved_group, "m2", true);
        if let Some(sends) = saved_group.get("aux").and_then(Value::as_array) {
            for (send_index, send) in sends.iter().take(AUXILIARIES).enumerate() {
                group.auxiliary_sends[send_index] = AuxiliarySend { level_decibels: number(send, "level_db", AUXILIARY_RANGE[0]).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), before_fader: switch(send, "pre", false), on: switch(send, "on", true), pan: send.get("pan").and_then(Value::as_f64).map(|pan| pan.clamp(-1.0, 1.0)), rear: number(send, "rear", 0.0).clamp(0.0, 1.0) };
            }
        }
    }
}

/// Reads the saved strips into `strips`. Older files have six subs, auxes without ON, and no equaliser switch (then the equaliser
/// is in, as for a new strip).
///
/// Why: `restore` and the tests load the strips with it.
pub(crate) fn load_into(settings: &Value, strips: &mut [Strip]) {
    let Some(saved_strips) = settings.get("channels").and_then(Value::as_array) else { return };
    let number = |saved: &Value, key: &str, default: f64| saved.get(key).and_then(Value::as_f64).unwrap_or(default);
    let switch = |saved: &Value, key: &str, default: bool| saved.get(key).and_then(Value::as_bool).unwrap_or(default);
    for (strip_index, saved_strip) in saved_strips.iter().take(strips.len()).enumerate() {
        let strip = &mut strips[strip_index];
        strip.flow = saved_strip.get("flow").and_then(Value::as_str).unwrap_or_default().to_string();
        strip.label = label_of(saved_strip, &strip.flow);
        strip.stereo = switch(saved_strip, "stereo", false);
        strip.sensitivity_decibels = number(saved_strip, "sens_db", 0.0).clamp(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1]);
        strip.inserts = [switch(saved_strip, "filt", true), switch(saved_strip, "comp", false)];
        strip.point = switch(saved_strip, "ins", false);
        strip.before_equaliser = switch(saved_strip, "ins_pre_eq", false);
        strip.after_fader = switch(saved_strip, "ins_post", false);
        strip.level_decibels = number(saved_strip, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        strip.pan = number(saved_strip, "pan", 0.0).clamp(-1.0, 1.0);
        strip.push = number(saved_strip, "push", 0.0).clamp(-1.0, 1.0);
        strip.pull = number(saved_strip, "pull", 0.0).clamp(-1.0, 1.0);
        strip.on = switch(saved_strip, "on", true);
        strip.solo_safe = switch(saved_strip, "solo_safe", false);
        strip.master_1 = switch(saved_strip, "m1", true);
        strip.master_2 = switch(saved_strip, "m2", true);
        strip.group_control_amplifier = saved_strip.get("gca").and_then(Value::as_u64).map_or(0, |amplifier| (amplifier as usize).min(GROUP_CONTROL_AMPLIFIERS));
        strip.tracks.assigned = crate::tracks::saved_set(saved_strip, "tracks");
        strip.tracks.pan = switch(saved_strip, "track_pan", false);
        crate::second_input::load(saved_strip, &mut strip.inputs);
        strip.playback = crate::replay::Playback { in_set: switch(saved_strip, "replay_set", false), ..Default::default() };
        if let Some(subs) = saved_strip.get("subs").and_then(Value::as_array) {
            // An older file has six. The others stay off.
            for (sub_index, assigned) in subs.iter().take(SUBS).enumerate() {
                strip.subs[sub_index] = assigned.as_bool().unwrap_or(false);
            }
        }
        if let Some(sends) = saved_strip.get("aux").and_then(Value::as_array) {
            for (send_index, send) in sends.iter().take(AUXILIARIES).enumerate() {
                strip.auxiliary_sends[send_index] = AuxiliarySend { level_decibels: number(send, "level_db", AUXILIARY_RANGE[0]).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), before_fader: switch(send, "pre", false), on: switch(send, "on", true), pan: send.get("pan").and_then(Value::as_f64).map(|pan| pan.clamp(-1.0, 1.0)), rear: number(send, "rear", 0.0).clamp(0.0, 1.0) };
            }
        }
    }
}

/// The unit tests of the save: only what differs from a new rack, and it reads back the same.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GROUPS, STRIPS};

    /// Checks that a file from before the `PRE EQ` and POST FADER INSERT points leaves them out and keeps its INSERT, and
    /// that the two points are saved and read back.
    #[test]
    fn the_insert_points_load() {
        let mut strips = vec![Strip::new()];
        load_into(&json!({"channels": [{"ins": true, "comp": true}]}), &mut strips);
        assert!(strips[0].point && !strips[0].before_equaliser && !strips[0].after_fader && strips[0].inserts == [true, true]);
        (strips[0].before_equaliser, strips[0].after_fader) = (true, true);
        let kept = saved(&strips, &[], &[]);
        assert_eq!((&kept["channels"][0]["ins_pre_eq"], &kept["channels"][0]["ins_post"]), (&json!(true), &json!(true)));
        let mut read = vec![Strip::new()];
        load_into(&kept, &mut read);
        assert!(read[0].before_equaliser && read[0].after_fader && read[0].point);
    }

    /// Checks that a lit SOLO is not saved, and that a file that has one loads with the key out.
    #[test]
    fn a_lit_solo_does_not_come_back() {
        let mut strips = vec![Strip::new()];
        (strips[0].solo, strips[0].solo_safe) = (true, true);
        assert_eq!(saved(&strips, &[], &[])["channels"][0], json!({"solo_safe": true}));
        let mut read = vec![Strip::new()];
        load_into(&json!({"channels": [{"solo": true, "solo_safe": true}]}), &mut read);
        assert!(!read[0].solo && read[0].solo_safe);
    }

    /// Checks that a new rack saves nothing, and that a changed rack reads back the same.
    #[test]
    fn saved_keeps_only_changes() {
        let (strips, groups) = (vec![Strip::new(); STRIPS], vec![Group::new(); GROUPS]);
        let masters = [AUXILIARY_MASTER_START; crate::AUXILIARIES];
        assert_eq!(saved(&strips, &groups, &masters), json!({"channels": [], "aux_masters": [], "groups": []}), "a new rack saves nothing");
        let (mut changed_strips, mut changed_groups, mut changed_masters) = (strips.clone(), groups.clone(), masters);
        changed_strips[3].flow = "x".into();
        changed_strips[3].auxiliary_sends[2].level_decibels = -6.0;
        changed_strips[3].subs[1] = true;
        changed_strips[0].solo = true;
        changed_groups[1].inserts = [false, true];
        changed_masters[2].on = false;
        changed_masters[4].before_fader_rule = BeforeFaderRule::CutWhenOpen;
        let settings = saved(&changed_strips, &changed_groups, &changed_masters);
        assert_eq!(settings["channels"].as_array().unwrap().len(), 4, "no strips as new at the end: {settings}");
        assert_eq!(settings["channels"][3]["aux"], json!([{}, {}, {"level_db": -6.0}, {}, {}, {}, {}, {}]), "the other sends keep their place");
        assert_eq!(settings["channels"][1], json!({}));
        let (mut loaded_strips, mut loaded_groups) = (strips.clone(), groups.clone());
        load_into(&settings, &mut loaded_strips);
        load_groups(&settings, &mut loaded_groups);
        changed_masters[crate::AUXILIARIES - 1].level_decibels = -12.0;
        let settings = saved(&changed_strips, &changed_groups, &changed_masters);
        let mut loaded_masters = [AUXILIARY_MASTER_START; crate::AUXILIARIES];
        load_auxiliary_masters(&settings, &mut loaded_masters);
        assert_eq!(saved(&loaded_strips, &loaded_groups, &loaded_masters), settings, "reads back the same, the last AUXILIARY master too");
    }

    /// Checks that an older file gives the rule of the start, that a saved rule comes back, and that after a load a fader
    /// between the two levels starts as closed.
    #[test]
    fn the_rule_and_the_closed_faders_of_a_load() {
        let mut masters = [AUXILIARY_MASTER_START; crate::AUXILIARIES];
        masters[1].before_fader_rule = BeforeFaderRule::CutWhenClosed;
        load_auxiliary_masters(&json!({"aux_masters": [{"level_db": -3.0}, {"on": false}, {"pre_rule": "cut_when_open"}, {"pre_rule": "sometimes"}]}), &mut masters);
        assert_eq!(masters.map(|master| master.before_fader_rule)[..4], [BeforeFaderRule::ChannelOn, BeforeFaderRule::ChannelOn, BeforeFaderRule::CutWhenOpen, BeforeFaderRule::ChannelOn], "an older file and an unknown word: the rule of the start");
        let mut state = crate::Rack::new();
        load_into(&json!({"channels": [{"level_db": -76.0}, {"level_db": -74.0}, {"level_db": -80.0}]}), &mut state.strips);
        load_groups(&json!({"groups": [{"level_db": -76.0}, {}]}), &mut state.groups);
        start_with_closed_faders(&mut state);
        assert_eq!(state.strips[..4].iter().map(|strip| strip.fader_is_open).collect::<Vec<_>>(), [false, true, false, true]);
        assert_eq!((state.groups[0].fader_is_open, state.groups[1].fader_is_open), (false, true));
    }

    /// Checks that the last known name of a flow comes back with it, and that an older file and a strip with no flow have none.
    #[test]
    fn label_comes_back_with_its_flow() {
        let (mut strips, mut groups) = (vec![Strip::new(); 3], vec![Group::new(); 2]);
        strips[1].flow = "98662b79-7725-43e2-85b0-976346d9f229".into();
        strips[1].label = "REAPER TR 3".into();
        groups[0].flow = "wbs-arena-mix".into();
        groups[0].label = "ARENA MASTER".into();
        let settings = saved(&strips, &groups, &[AUXILIARY_MASTER_START; crate::AUXILIARIES]);
        let (mut loaded_strips, mut loaded_groups) = (vec![Strip::new(); 3], vec![Group::new(); 2]);
        load_into(&settings, &mut loaded_strips);
        load_groups(&settings, &mut loaded_groups);
        assert_eq!((loaded_strips[1].label.as_str(), loaded_groups[0].label.as_str()), ("REAPER TR 3", "ARENA MASTER"));
        load_into(&json!({"channels": [{"label": "X"}, {"flow": "a"}]}), &mut loaded_strips);
        assert_eq!((loaded_strips[0].label.as_str(), loaded_strips[1].label.as_str()), ("", ""));
    }

    /// Checks that each default of the save is the default of the load: a strip and a group with no keys read as new.
    #[test]
    fn missing_keys_read_as_new() {
        let mut strips = vec![Strip::new()];
        strips[0].sensitivity_decibels = 5.0;
        strips[0].inserts = [false, true];
        strips[0].point = true;
        strips[0].on = false;
        strips[0].master_1 = false;
        strips[0].pan = 0.5;
        let mut groups = vec![Group::new()];
        groups[0].inserts = [false, false];
        groups[0].level_decibels = -9.0;
        groups[0].on = false;
        let settings = json!({"channels": [{}], "groups": [{}]});
        load_into(&settings, &mut strips);
        load_groups(&settings, &mut groups);
        assert_eq!(strip_json(&strips[0]), strip_json(&Strip::new()));
        assert_eq!(group_json(&groups[0]), group_json(&Group::new()));
        let mut strips_with_sends = vec![Strip::new()];
        load_into(&json!({"channels": [{"aux": [{}, {}, {}, {}]}]}), &mut strips_with_sends);
        assert_eq!(strip_json(&strips_with_sends[0]), strip_json(&Strip::new()), "a send `{{}}` reads as new");
    }
}
