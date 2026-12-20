// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the typed GET /api/faders reply (types.rs) and POST body (body.rs), XTM.WBSps.ca#22.
//!
//! - `same_json_as_before`: the typed reply gives the same JSON as the `json!` reply before it, so the faces do not
//!   change.
//! - `schema_is_current`: schema/faders.schema.json is the schema of the reply now. A change to types.rs fails it until
//!   the file is written again: `WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders schema_is_current`, then commit the file
//!   and run `node tools/gen-types.mjs` in the XTM.
//! - `typed_bodies_parse_back`, `parse_is_loose_and_errors`, `post_schema_is_current`: the same for the POST body.

use super::*;

/// Gives the reply of rack `r` as the `json!` code gave it before types.rs (kept here word for word).
///
/// Why: `same_json_as_before` compares the typed reply with it.
fn json_before(r: &Rack) -> Value {
    let channels: Vec<Value> = r
        .strips
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let w = if stereo(k) { 2 } else { 1 };
            let mut d = peaks_in_decibels(&s.peak);
            d.resize(w, -120.0);
            json!({"ch": k + 1, "stereo": stereo(k), "flow": s.flow, "label": s.label, "sens_db": s.sensitivity_decibels, "filt": s.ins[0], "comp": s.ins[1],
                "filt_module": insert_module(k, 0), "comp_module": insert_module(k, 1), "ins": s.point, "ins_send": ins_send_flow(k), "ins_ret": ins_ret_flow(k), "ins_label": s.ins_label, "level_db": s.level_decibels, "pan": s.pan, "push": s.push, "pull": s.pull, "on": s.on, "solo": s.solo,
                "m1": s.master_1, "m2": s.master_2, "subs": s.subs, "gca": s.group_control_amplifier, "aux": s.auxiliary_sends.iter().map(|a| json!({"level_db": a.level_decibels, "pre": a.before_fader, "on": a.on})).collect::<Vec<_>>(),
                "dbfs": d})
        })
        .collect();
    let bus = |i: usize| {
        let mut d = peaks_in_decibels(&r.bus_peak[i]);
        d.resize(OUTS[i].2, -120.0);
        json!({"flow": OUTS[i].0, "dbfs": d})
    };
    let outs: Vec<Value> = (0..SUMMING_OUTPUTS)
        .filter(|j| r.summing_outputs[*j].is_some())
        .map(|j| {
            let (flow, label) = summing_output(j);
            json!({"flow": flow, "label": label, "bus": if j < SUBS { "sub" } else { "aux" }, "n": if j < SUBS { j + 1 } else { j - SUBS + 1 }})
        })
        .collect();
    let groups: Vec<Value> = r
        .groups
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let mut d = peaks_in_decibels(&g.peak);
            d.resize(if g.flow.is_empty() { 1 } else { g.channels.max(1) }, -120.0);
            json!({"group": k + 1, "sub": k + 1, "flow": g.flow, "label": if g.flow.is_empty() { format!("SUB {}", k + 1) } else { g.label.clone() }, "channels": if g.flow.is_empty() { 1 } else { g.channels }, "filt": g.ins[0], "comp": g.ins[1], "filt_module": group_insert_module(k, 0), "comp_module": group_insert_module(k, 1), "ins": g.point, "ins_send": group_ins_send_flow(k), "ins_ret": group_ins_ret_flow(k), "ins_label": g.ins_label, "level_db": g.level_decibels, "on": g.on, "m1": g.master_1, "m2": g.master_2,
                "aux": g.auxiliary_sends.iter().map(|a| json!({"level_db": a.level_decibels, "pre": a.before_fader, "on": a.on})).collect::<Vec<_>>(), "dbfs": d})
        })
        .collect();
    let aux_masters: Vec<Value> = r.auxiliary_masters.iter().zip(&TALK).map(|(a, t)| json!({"level_db": a.level_decibels, "on": a.on, "talk": t.load(Ordering::Relaxed)})).collect();
    let gcas: Vec<Value> = r.group_control_amplifiers.iter().enumerate().map(|(j, g)| json!({"gca": j + 1, "level_db": g.level_decibels, "on": g.on, "strips": r.strips.iter().enumerate().filter(|(_, s)| s.group_control_amplifier == j + 1).map(|(k, _)| k + 1).collect::<Vec<_>>()})).collect();
    json!({"channels": channels, "groups": groups, "aux_masters": aux_masters, "gcas": gcas, "buses": {"master": bus(0), "sub": bus(1), "aux": bus(2)}, "outs": outs, "error": r.error})
}

/// Checks that the typed reply is the same JSON text (keys, order, numbers) as before, for a new rack and a changed one.
#[test]
fn same_json_as_before() {
    let mut r = Rack::new();
    let text = |r: &Rack| (serde_json::to_string(&reply(r)).unwrap(), serde_json::to_string(&json_before(r)).unwrap());
    let (now, before) = text(&r);
    assert_eq!(now, before);
    let s = &mut r.strips[2];
    s.flow = "wbs-test".into();
    s.label = "TEST".into();
    s.peak = vec![0.5];
    s.level_decibels = -6.5;
    s.subs[3] = true;
    s.auxiliary_sends[1] = AuxiliarySend { level_decibels: -3.0, before_fader: true, on: false };
    let g = &mut r.groups[1];
    g.flow = "wbs-surround".into();
    g.label = "5.1".into();
    g.channels = 6;
    g.peak = vec![0.25; 6];
    r.auxiliary_masters[3] = AuxiliaryMaster { level_decibels: -12.0, on: false };
    r.bus_peak[0] = vec![1.0, 0.1];
    r.error = "an error".into();
    let (now, before) = text(&r);
    assert_eq!(now, before);
}

/// Checks that a summing output gives `bus` as "sub" / "aux", as the `json!` reply did.
#[test]
fn sum_out_bus_names() {
    let o = types::SumOut { flow: "wbs-faders-a2".into(), label: "FADERS AUX 2".into(), bus: types::OutBus::Aux, n: 2 };
    assert_eq!(serde_json::to_value(&o).unwrap(), json!({"flow": "wbs-faders-a2", "label": "FADERS AUX 2", "bus": "aux", "n": 2}));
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
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|v| v == "1") {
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
    let subs = |s| ChSet { ch: 48, subs: Some(s), ..Default::default() };
    let bodies = [
        FadersPost::Ch(ChSet { ch: 3, flow: Some("wbs-test".into()), level_db: Some(-6.5), pan: Some(-0.5), push: Some(0.25), pull: Some(0.75), sens_db: Some(4.0), filt: Some(true), comp: Some(false), ins: Some(true), on: Some(false), solo: Some(true), m1: Some(false), m2: Some(true), subs: None, gca: None }),
        FadersPost::Ch(subs(SubsSet::All(vec![true, false, true, false, false, false, false, true]))),
        FadersPost::Ch(subs(SubsSet::Some([("4".to_string(), true)].into_iter().collect()))),
        FadersPost::ChAux(ChAuxSet { ch: 1, aux: 4, level_db: Some(5.0), pre: Some(true), on: Some(false) }),
        FadersPost::Group(GroupSet { group: 8, flow: Some(String::new()), level_db: Some(-10.0), on: Some(false), m1: Some(true), m2: Some(false), filt: Some(true), comp: Some(true), ins: Some(false) }),
        FadersPost::GroupAux(GroupAuxSet { group: 2, aux: 3, level_db: Some(-20.0), pre: Some(false), on: Some(true) }),
        FadersPost::AuxMaster(AuxMasterSet { aux_master: 2, level_db: Some(-3.0), on: Some(false) }),
    ];
    for b in bodies {
        let Value::Object(d) = serde_json::to_value(&b).unwrap() else { panic!("{b:?} is not an object") };
        assert_eq!(body::parse(&d).unwrap(), b, "{d:?}");
    }
}

/// Checks that `parse` stays as loose as `post` was (switches truthy, numbers clamped, `subs` as a map) and gives the
/// same errors.
///
/// Why: the parameters of IS-07, IS-12 and LOGIC send 1 / 0 and one SUB at a time.
#[test]
fn parse_is_loose_and_errors() {
    use body::*;
    let p = |v: Value| body::parse(v.as_object().unwrap());
    let b = p(json!({"ch": 2, "on": 0, "solo": "on", "level_db": 99, "subs": {"8": 1}})).unwrap();
    assert_eq!(b, FadersPost::Ch(ChSet { ch: 2, on: Some(false), solo: Some(true), level_db: Some(15.0), subs: Some(SubsSet::Some([("8".to_string(), true)].into_iter().collect())), ..Default::default() }));
    assert!(SubsSet::Some([("8".to_string(), true)].into_iter().collect()).applied([false; SUBS])[7]);
    assert_eq!(p(json!({"ch": 0})).unwrap_err(), format!("ch must be 1 … {STRIPS}"));
    assert_eq!(p(json!({"group": 9})).unwrap_err(), "group must be 1 … 8");
    assert_eq!(p(json!({"aux_master": 9})).unwrap_err(), "aux_master must be 1 … 8");
    assert_eq!(p(json!({"ch": 1, "aux": 9})).unwrap_err(), "aux must be 1 … 8");
    assert_eq!(p(json!({"ch": 1, "pan": "left"})).unwrap_err(), "pan must be a number (-1 … 1)");
    assert_eq!(p(json!({"ch": 1, "subs": {"9": true}})).unwrap_err(), "subs {n: bool}: n is 1 … 8");
    assert_eq!(p(json!({"ch": 1, "flow": "wbs-faders-master"})).unwrap_err(), "channel 1 cannot take the bucket's own output wbs-faders-master");
    assert_eq!(p(json!({"group": 1, "flow": "wbs-faders-aux"})).unwrap_err(), "sub-group 1 cannot take the bucket's own master or aux wbs-faders-aux");
    // `group` wins over `aux_master`, and that over `ch`.
    assert!(matches!(p(json!({"group": 1, "aux_master": 1, "ch": 1})).unwrap(), FadersPost::Group(_)));
    assert!(matches!(p(json!({"aux_master": 1, "ch": 1})).unwrap(), FadersPost::AuxMaster(_)));
}

/// Checks that schema/faders-post.schema.json is the JSON Schema of the POST body now (`WBS_SCHEMA_BLESS=1` writes
/// it).
///
/// Why: the XTM makes the TypeScript type of the face's `set` from this file.
#[test]
fn post_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/faders-post.schema.json");
    // A key not sent is no change, and null is not a value: an Option is its type alone, not [T, null].
    let gen = schemars::gen::SchemaSettings::draft07().with(|s| s.option_add_null_type = false).into_generator();
    let now = serde_json::to_string_pretty(&gen.into_root_schema_for::<body::FadersPost>()).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the POST body now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders post_schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}

/// GCA: `{gca}` alone is a master, `{ch, gca}` puts a strip on one; a strip on GCA 3 at −80 dB (off) is silent.
#[test]
fn gca_posts_and_gain() {
    let p = |v: Value| crate::body::parse(v.as_object().unwrap());
    assert!(matches!(p(json!({"gca": 3, "level_db": -10.0})).unwrap(), FadersPost::Gca(crate::body::GcaSet { gca: 3, level_db: Some(_), on: None })));
    assert!(matches!(p(json!({"ch": 2, "gca": 3})).unwrap(), FadersPost::Ch(ChSet { ch: 2, gca: Some(3), .. })));
    assert_eq!(p(json!({"gca": 9})).unwrap_err(), "gca must be 1 … 8");
    assert_eq!(p(json!({"ch": 1, "gca": 9})).unwrap_err(), "gca must be 0 … 8");
    let mut gcas = [crate::GROUP_CONTROL_AMPLIFIER_START; crate::GROUP_CONTROL_AMPLIFIERS];
    let mut s = crate::Strip::new();
    assert_eq!(crate::group_control_amplifier_gain(&gcas, &s), 1.0);
    s.group_control_amplifier = 3;
    gcas[2].level_decibels = crate::FADER_RANGE[0];
    assert_eq!(crate::group_control_amplifier_gain(&gcas, &s), 0.0);
    assert_eq!(s.coefficients_with_amplifier(false, 0.0)[0], 0.0);
    gcas[2] = crate::GroupControlAmplifier { level_decibels: -6.0, on: true };
    assert!((s.coefficients_with_amplifier(false, crate::group_control_amplifier_gain(&gcas, &s))[0] - s.coefficients()[0] * 10f64.powf(-6.0 / 20.0)).abs() < 1e-9);
}
