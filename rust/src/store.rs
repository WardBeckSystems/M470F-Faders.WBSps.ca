// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the rack in faders.json, beside the log, with the loads of older files.
//!
//! Why a separate file: the save and the restore are one job, apart from the API and the mix. lib.rs calls `save`
//! after each POST and `restore` from `start`.

use crate::{own_out, rack, AuxiliarySend, AuxiliaryMaster, GroupControlAmplifier, Group, Strip, AUXILIARY_MASTER_START, GROUP_CONTROL_AMPLIFIER_START, GROUP_CONTROL_AMPLIFIERS, AUXILIARY_RANGE, FADER_RANGE, SENSITIVITY_RANGE, SUBS};
use serde_json::{json, Value};
use std::path::PathBuf;
use wbs_rackio::lock;

/// Gives the path of faders.json, beside the log. Why: the settings stay with the other files of the Tap.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("faders.json")
}

/// Gives a send as faders.json keeps it. Why: the strips and the groups have the same four sends.
fn aux_json(a: &AuxiliarySend) -> Value {
    json!({"level_db": a.level_decibels, "pre": a.before_fader, "on": a.on})
}

/// Gives a strip as faders.json keeps it, with each value. Why: `save` writes it, less the defaults. The label is the
/// last known name of the flow: the face shows it when the flow is gone (XTM#161).
fn strip_json(s: &Strip) -> Value {
    json!({"flow": s.flow, "label": s.label, "sens_db": s.sensitivity_decibels, "filt": s.ins[0], "comp": s.ins[1], "ins": s.point, "level_db": s.level_decibels, "pan": s.pan, "push": s.push, "pull": s.pull, "on": s.on, "solo": s.solo, "m1": s.master_1, "m2": s.master_2,
        "subs": s.subs, "gca": s.group_control_amplifier, "aux": s.auxiliary_sends.iter().map(aux_json).collect::<Vec<_>>()})
}

/// Gives a sub-group as faders.json keeps it, with each value. Why: `save` writes it, less the defaults.
fn group_json(g: &Group) -> Value {
    json!({"flow": g.flow, "label": g.label, "filt": g.ins[0], "comp": g.ins[1], "ins": g.point, "level_db": g.level_decibels, "on": g.on, "m1": g.master_1, "m2": g.master_2,
        "aux": g.auxiliary_sends.iter().map(aux_json).collect::<Vec<_>>()})
}

/// Gives an AUX master as faders.json keeps it. Why: `save` writes it, less the defaults.
fn master_json(a: &AuxiliaryMaster) -> Value {
    json!({"level_db": a.level_decibels, "on": a.on})
}

/// Removes from `v` each key whose value is the same as in `d`. In a list of sends, a send as new becomes `{}`, so
/// that the others keep their place. A list where each send is as new goes away.
///
/// Why: faders.json goes into the whole-console .WBS file (XTM issue #89). STRIPS (128) strips with the same default sends
/// repeated them in the file. `load_into` and `load_groups` read a missing key as its default.
fn prune(v: Value, d: &Value) -> Value {
    let (Value::Object(mut o), Value::Object(d)) = (v, d) else { return Value::Null };
    o.retain(|k, x| d.get(k) != Some(x));
    if let (Some(Value::Array(a)), Some(Value::Array(da))) = (o.get_mut("aux"), d.get("aux")) {
        for (x, dx) in a.iter_mut().zip(da) {
            *x = prune(std::mem::take(x), dx);
        }
    }
    Value::Object(o)
}

/// Gives the list `xs` as faders.json keeps it: each item less its defaults (`{}` when it is as new), without the
/// items as new at the end. Why: a missing item at the end reads back as new (`restore` runs on a new rack).
fn pruned_list<T>(xs: &[T], to: fn(&T) -> Value, d: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = xs.iter().map(|x| prune(to(x), d)).collect();
    while out.last().is_some_and(|x| x.as_object().is_some_and(|o| o.is_empty())) {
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
    let v = {
        let r = lock(rack());
        let mut v = saved(&r.strips, &r.groups, &r.auxiliary_masters);
        // the GCA masters (M470G), only when one is not as new
        if r.group_control_amplifiers.iter().any(|g| *g != GROUP_CONTROL_AMPLIFIER_START) {
            v["gcas"] = r.group_control_amplifiers.iter().map(|g| json!({"level_db": g.level_decibels, "on": g.on})).collect();
        }
        v
    };
    let f = file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Err(e) = std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap_or_default()) {
        wbs_log::warn("faders", &format!("could not save {}: {e}", f.display()));
    }
}

/// Reads faders.json into the rack. Why: `start` gives back the saved rack.
pub(crate) fn restore() {
    let Ok(text) = std::fs::read_to_string(file()) else { return };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return };
    let mut r = lock(rack());
    load_into(&v, &mut r.strips);
    load_groups(&v, &mut r.groups);
    if let Some(a) = v.get("aux_masters").and_then(Value::as_array) {
        for (j, y) in a.iter().take(4).enumerate() {
            r.auxiliary_masters[j] = AuxiliaryMaster { level_decibels: y.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), on: y.get("on").and_then(Value::as_bool).unwrap_or(true) };
        }
    }
    if let Some(a) = v.get("gcas").and_then(Value::as_array) {
        for (j, y) in a.iter().take(GROUP_CONTROL_AMPLIFIERS).enumerate() {
            r.group_control_amplifiers[j] = GroupControlAmplifier { level_decibels: y.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]), on: y.get("on").and_then(Value::as_bool).unwrap_or(true) };
        }
    }
}

/// Gives the saved name of the flow of a strip or a sub-group ("" without a flow, and for a file from before XTM#161).
/// Why: a name without its flow means nothing.
fn label_of(x: &Value, flow: &str) -> String {
    x.get("label").and_then(Value::as_str).filter(|_| !flow.is_empty()).unwrap_or_default().to_string()
}

/// Reads the saved sub-groups into `groups`. An older file has none. A file from before the inserts gives both
/// inserts in, as for a new group.
///
/// Why: `restore` and the tests load the groups with it.
pub(crate) fn load_groups(v: &Value, groups: &mut [Group]) {
    let Some(gs) = v.get("groups").and_then(Value::as_array) else { return };
    let f = |v: &Value, k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let b = |v: &Value, k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    for (k, x) in gs.iter().take(groups.len()).enumerate() {
        let g = &mut groups[k];
        g.flow = x.get("flow").and_then(Value::as_str).filter(|v| !own_out(v)).unwrap_or_default().to_string();
        g.label = label_of(x, &g.flow);
        g.ins = [b(x, "filt", true), b(x, "comp", true)];
        g.point = b(x, "ins", false);
        g.level_decibels = f(x, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        g.on = b(x, "on", true);
        g.master_1 = b(x, "m1", true);
        g.master_2 = b(x, "m2", true);
        if let Some(a) = x.get("aux").and_then(Value::as_array) {
            for (j, y) in a.iter().take(4).enumerate() {
                g.auxiliary_sends[j] = AuxiliarySend { level_decibels: f(y, "level_db", AUXILIARY_RANGE[0]).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), before_fader: b(y, "pre", false), on: b(y, "on", true) };
            }
        }
    }
}

/// Reads the saved strips into `strips`. Older files have six subs, auxes without ON, and no EQ switch (then the EQ
/// is in, as for a new strip).
///
/// Why: `restore` and the tests load the strips with it.
pub(crate) fn load_into(v: &Value, strips: &mut [Strip]) {
    let Some(chs) = v.get("channels").and_then(Value::as_array) else { return };
    let f = |v: &Value, k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let b = |v: &Value, k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    for (k, x) in chs.iter().take(strips.len()).enumerate() {
        let s = &mut strips[k];
        s.flow = x.get("flow").and_then(Value::as_str).unwrap_or_default().to_string();
        s.label = label_of(x, &s.flow);
        s.sensitivity_decibels = f(x, "sens_db", 0.0).clamp(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1]);
        s.ins = [b(x, "filt", true), b(x, "comp", false)];
        s.point = b(x, "ins", false);
        s.level_decibels = f(x, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        s.pan = f(x, "pan", 0.0).clamp(-1.0, 1.0);
        s.push = f(x, "push", 0.0).clamp(-1.0, 1.0);
        s.pull = f(x, "pull", 0.0).clamp(-1.0, 1.0);
        s.on = b(x, "on", true);
        s.solo = b(x, "solo", false);
        s.master_1 = b(x, "m1", true);
        s.master_2 = b(x, "m2", true);
        s.group_control_amplifier = x.get("gca").and_then(Value::as_u64).map_or(0, |g| (g as usize).min(GROUP_CONTROL_AMPLIFIERS));
        if let Some(a) = x.get("subs").and_then(Value::as_array) {
            // An older file has six. The others stay off.
            for (i, y) in a.iter().take(SUBS).enumerate() {
                s.subs[i] = y.as_bool().unwrap_or(false);
            }
        }
        if let Some(a) = x.get("aux").and_then(Value::as_array) {
            for (j, y) in a.iter().take(4).enumerate() {
                s.auxiliary_sends[j] = AuxiliarySend { level_decibels: f(y, "level_db", AUXILIARY_RANGE[0]).clamp(AUXILIARY_RANGE[0], AUXILIARY_RANGE[1]), before_fader: b(y, "pre", false), on: b(y, "on", true) };
            }
        }
    }
}

/// The unit tests of the save: only what differs from a new rack, and it reads back the same.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GROUPS, STRIPS};

    /// Checks that a new rack saves nothing, and that a changed rack reads back the same.
    #[test]
    fn saved_keeps_only_changes() {
        let (strips, groups) = (vec![Strip::new(); STRIPS], vec![Group::new(); GROUPS]);
        let masters = [AUXILIARY_MASTER_START; crate::AUXILIARIES];
        assert_eq!(saved(&strips, &groups, &masters), json!({"channels": [], "aux_masters": [], "groups": []}), "a new rack saves nothing");
        let (mut s2, mut g2, mut m2) = (strips.clone(), groups.clone(), masters);
        s2[3].flow = "x".into();
        s2[3].auxiliary_sends[2].level_decibels = -6.0;
        s2[3].subs[1] = true;
        s2[0].solo = true;
        g2[1].ins = [false, true];
        m2[2].on = false;
        let v = saved(&s2, &g2, &m2);
        assert_eq!(v["channels"].as_array().unwrap().len(), 4, "no strips as new at the end: {v}");
        assert_eq!(v["channels"][3]["aux"], json!([{}, {}, {"level_db": -6.0}, {}, {}, {}, {}, {}]), "the other sends keep their place");
        assert_eq!(v["channels"][1], json!({}));
        let (mut s3, mut g3) = (strips.clone(), groups.clone());
        load_into(&v, &mut s3);
        load_groups(&v, &mut g3);
        assert_eq!(saved(&s3, &g3, &m2), v, "reads back the same");
    }

    /// Checks that the last known name of a flow comes back with it, and that an older file and a strip with no flow have none.
    #[test]
    fn label_comes_back_with_its_flow() {
        let (mut s, mut g) = (vec![Strip::new(); 3], vec![Group::new(); 2]);
        s[1].flow = "98662b79-7725-43e2-85b0-976346d9f229".into();
        s[1].label = "REAPER TR 3".into();
        g[0].flow = "wbs-arena-mix".into();
        g[0].label = "ARENA MASTER".into();
        let v = saved(&s, &g, &[AUXILIARY_MASTER_START; crate::AUXILIARIES]);
        let (mut s2, mut g2) = (vec![Strip::new(); 3], vec![Group::new(); 2]);
        load_into(&v, &mut s2);
        load_groups(&v, &mut g2);
        assert_eq!((s2[1].label.as_str(), g2[0].label.as_str()), ("REAPER TR 3", "ARENA MASTER"));
        load_into(&json!({"channels": [{"label": "X"}, {"flow": "a"}]}), &mut s2);
        assert_eq!((s2[0].label.as_str(), s2[1].label.as_str()), ("", ""));
    }

    /// Checks that each default of the save is the default of the load: a strip and a group with no keys read as new.
    #[test]
    fn missing_keys_read_as_new() {
        let mut s = vec![Strip::new()];
        s[0].sensitivity_decibels = 5.0;
        s[0].ins = [false, true];
        s[0].point = true;
        s[0].on = false;
        s[0].master_1 = false;
        s[0].pan = 0.5;
        let mut g = vec![Group::new()];
        g[0].ins = [false, false];
        g[0].level_decibels = -9.0;
        g[0].on = false;
        let v = json!({"channels": [{}], "groups": [{}]});
        load_into(&v, &mut s);
        load_groups(&v, &mut g);
        assert_eq!(strip_json(&s[0]), strip_json(&Strip::new()));
        assert_eq!(group_json(&g[0]), group_json(&Group::new()));
        let mut a = vec![Strip::new()];
        load_into(&json!({"channels": [{"aux": [{}, {}, {}, {}]}]}), &mut a);
        assert_eq!(strip_json(&a[0]), strip_json(&Strip::new()), "a send `{{}}` reads as new");
    }
}
