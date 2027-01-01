// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the plugin (plugin.rs): its parameters, its path and what it declares.
//!
//! Why a separate file: the plugin and its tests together were longer than the limit of a file (800 lines).

/// Each parameter reads a value from the status, and each write body is valid JSON (JavaScript Object Notation).
#[test]
fn every_parameter_reads_a_value_and_its_body_parses() {
    let status = crate::status();
    let parameters = super::params();
    for leaf in ["level", "push", "pick"] {
        assert!(parameters.iter().any(|parameter| parameter.path == format!("faders/3/{leaf}")), "no parameter {leaf}");
    }
    for parameter in &parameters {
        // An action (TONE OFF) reads nothing: it has only its body.
        if parameter.kind == wbs_plugin::params::Kind::Action {
            assert!(parameter.get.is_none() && parameter.body(&serde_json::Value::Null).is_ok(), "{}", parameter.path);
            continue;
        }
        let (_, pointer) = parameter.get.as_ref().unwrap();
        assert!(status.pointer(pointer).is_some(), "{} reads nothing at {pointer}", parameter.path);
        let probe = match &parameter.kind {
            wbs_plugin::params::Kind::Text => serde_json::json!(""),
            wbs_plugin::params::Kind::Enum(options) => serde_json::json!(options[0]),
            _ => serde_json::json!(0),
        };
        // A parameter that is read only (a tally) has no body.
        if parameter.set.is_some() {
            parameter.body(&probe).unwrap_or_else(|error| panic!("{error}"));
        }
    }
}

/// One message turns solo in place on: the mark of two presses is for the pages, and the Tap asks nothing
/// (XTM (Ward-Beck XTM console) issue 400: LOGIC and the control protocols act at once).
#[test]
fn one_message_sets_the_parameter_that_is_marked_for_two_presses() {
    let parameters = super::params();
    let marked: Vec<&wbs_plugin::params::Parameter> = parameters.iter().filter(|parameter| parameter.two_presses.is_some()).collect();
    assert_eq!(marked.iter().map(|parameter| parameter.path.as_str()).collect::<Vec<_>>(), ["faders/solo_in_place"]);
    let (route, body) = marked[0].body(&serde_json::json!(true)).unwrap();
    assert_eq!(route, "/api/faders");
    let parsed = crate::body::parse(body.as_object().unwrap()).unwrap();
    assert!(matches!(parsed, crate::body::FadersPost::SoloMode(setting) if setting.solo_in_place), "the body of the one message is the whole change");
    let mut state = crate::Rack::new();
    crate::set_solo_mode(&mut state, true);
    assert!(state.solo_in_place);
}

/// The listen keys, SOLO CLEAR and the mode of SOLO are not in the change log; the mode is marked on air; the two
/// console settings come after every parameter from before them (the PRE rules, the second inputs and REPLAY are
/// newer, and come after them). The four triggers of the listen buses are the last of the list.
#[test]
fn the_listen_keys_and_the_solo_mode_are_without_undo_and_the_new_parameters_are_last() {
    let parameters = super::params();
    let of = |path: &str| parameters.iter().find(|parameter| parameter.path == path).unwrap_or_else(|| panic!("no parameter {path}"));
    for path in ["faders/3/solo", "faders/3/pfl", "faders/3/afl", "faders/listen_clear", "faders/solo_in_place"] {
        assert!(of(path).without_undo, "{path} must not be in the change log");
    }
    for path in ["faders/3/solo_safe", "faders/3/on", "faders/3/level", "faders/pfl_point"] {
        assert!(!of(path).without_undo, "{path} is a setting: an undo may set it back");
    }
    assert!(of("faders/solo_in_place").on_air && of("faders/3/solo").on_air && !of("faders/3/pfl").on_air && !of("faders/pfl_point").on_air);
    let older = parameters.iter().position(|parameter| parameter.path == "faders/aux/8/on").expect("the ON of the last auxiliary master") + 1;
    let next_two: Vec<&str> = parameters[older..older + 2].iter().map(|parameter| parameter.path.as_str()).collect();
    assert_eq!(next_two, ["faders/solo_in_place", "faders/pfl_point"]);
    // The on-air tallies came after them (XTM issue 401): 128 channels, eight sub-groups and the console, the last.
    // The tone parameters came after those (XTM issue 403): 128 marks, eight marks, the console, the action, and
    // the inputs of the eight sub-groups. The four triggers of the listen buses are the last (XTM issue 452).
    let tallies = crate::STRIPS + crate::GROUPS + 1;
    let tones = crate::STRIPS + crate::GROUPS + 2 + crate::GROUPS;
    let before_triggers = parameters.len() - 4;
    let tone_list: Vec<&str> = parameters[before_triggers - tones..before_triggers].iter().map(|parameter| parameter.path.as_str()).collect();
    assert_eq!((tone_list[0], tone_list[crate::STRIPS], tone_list[tallies - 1], tone_list[tallies], tone_list[tallies + 1], tone_list[tones - 1]), ("faders/1/tone", "faders/group/1/tone", "faders/tone", "faders/tone_off", "faders/group/1/input", "faders/group/8/input"));
    assert!(of("faders/3/tone").set.is_none() && of("faders/tone").set.is_none() && of("faders/tone_off").kind == wbs_plugin::params::Kind::Action);
    assert_eq!(of("faders/group/2/input").body(&serde_json::json!("wbs-test")).unwrap().1, serde_json::json!({"group": 2, "flow": "wbs-test"}));
    let on_air = &parameters[before_triggers - tones - tallies..before_triggers - tones];
    assert_eq!((on_air[0].path.as_str(), on_air[crate::STRIPS].path.as_str(), on_air[tallies - 1].path.as_str()), ("faders/1/on_air", "faders/group/1/on_air", "faders/on_air"));
    // They only read, they are no "can take signal off air" mark, and the rack sets their tallies itself.
    assert!(on_air.iter().all(|parameter| parameter.set.is_none() && !parameter.on_air && parameter.own_tally && parameter.kind == wbs_plugin::params::Kind::Bool));
    assert!(!of("faders/3/on").own_tally);
    // The second press for solo in place belongs to the page (XTM issue 400): the mark names the row of the table.
    assert_eq!(of("faders/solo_in_place").two_presses, Some("solo_mode"));
    let last_four: Vec<&str> = parameters[parameters.len() - 4..].iter().map(|parameter| parameter.path.as_str()).collect();
    assert_eq!(last_four, ["faders/listen/pfl", "faders/listen/afl", "faders/listen/active", "faders/listen/solo_in_place"]);
    for path in &last_four {
        assert!(of(path).set.is_none() && !of(path).on_air, "{path} is a trigger: read-only");
    }
    assert_eq!(of("faders/pfl_point").kind, wbs_plugin::params::Kind::Enum(vec!["input".into(), "pre_eq".into(), "post_eq".into(), "pre_fader".into()]));
    let (_, body) = of("faders/pfl_point").body(&serde_json::json!("post_eq")).unwrap();
    assert_eq!(body, serde_json::json!({"pfl_point": "post_eq"}));
}

/// A status with channel 1 (flow "in-1", channel ON, on MASTER 1 and 2, SUB 3) and the rest empty; eight sub-groups ON on
/// both masters with no flow; four auxiliary masters ON. Why: the path tests change it from here.
fn rack() -> serde_json::Value {
    let sends = serde_json::json!(vec![serde_json::json!({"level_db": -60.0, "pre": false, "on": true}); 8]);
    let mut channels: Vec<serde_json::Value> = (1..=crate::STRIPS)
        .map(|number| serde_json::json!({"ch": number, "stereo": false, "flow": "", "on": true, "solo": false, "level_db": 0.0, "pan": 0.0, "m1": false, "m2": false, "subs": [false, false, false, false, false, false, false, false], "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": sends}))
        .collect();
    channels[0]["flow"] = "in-1".into();
    channels[0]["m1"] = true.into();
    channels[0]["m2"] = true.into();
    channels[0]["subs"][2] = true.into();
    let groups: Vec<serde_json::Value> = (1..=crate::GROUPS)
        .map(|number| serde_json::json!({"group": number, "flow": "", "on": true, "level_db": 0.0, "m1": true, "m2": true, "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": sends}))
        .collect();
    serde_json::json!({"channels": channels, "groups": groups, "aux_masters": vec![serde_json::json!({"level_db": 0.0, "on": true, "talk": false}); 8]})
}

/// Checks the path through the three INSERT points of a strip: each send names what feeds it, and the bus takes the
/// POST FADER INSERT return while a signal comes back.
#[test]
fn the_insert_points_are_on_the_path() {
    use wbs_plugin::path::Input;
    let mut status = rack();
    status["channels"][0]["flow"] = "in-1".into();
    status["channels"][0]["m1"] = true.into();
    for (key, label) in [("ins_pre_eq", "ins_pre_eq_label"), ("ins", "ins_label"), ("ins_post", "ins_post_label")] {
        status["channels"][0][key] = true.into();
        status["channels"][0][label] = "BACK".into();
    }
    let feeds = |flow: &str| super::hop_in(&status, flow).unwrap().inputs;
    assert_eq!(feeds("wbs-faders-preeqins-1"), [Input::Flow("in-1".into())]);
    assert_eq!(feeds("wbs-faders-ins-1"), [Input::Flow(crate::before_equaliser_return_flow(0))]);
    assert_eq!(feeds("wbs-faders-postins-1"), [Input::Flow(crate::insert_return_flow(0))]);
    // Channel 1 reaches MASTER directly and through its sub-group: both take the return.
    let master = feeds("wbs-faders-master");
    assert!(!master.is_empty() && master.iter().all(|input| *input == Input::Flow(crate::after_fader_return_flow(0))), "{master:?}");
}

/// Gives the words of all the steps of a hop. Why: the tests look for names in them.
fn words(hop: &wbs_plugin::path::Hop) -> String {
    hop.steps.join(" | ")
}

/// An auxiliary send with its ON key off is not on the path of wbs-faders-aux; with ON it is (Faders.WBSps.ca#1).
#[test]
fn an_auxiliary_send_that_is_off_is_not_on_the_path() {
    let mut status = rack();
    status["channels"][0]["aux"][1] = serde_json::json!({"level_db": -6.0, "pre": false, "on": false});
    let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
    assert!(!words(&hop).contains("CH 1"), "{}", words(&hop));
    assert!(hop.inputs.is_empty(), "{:?}", hop.inputs);
    status["channels"][0]["aux"][1]["on"] = true.into();
    let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
    assert!(words(&hop).contains("M470F CH 1: fader +0.0 dB, CH ON, AUX 2 -6.0 dB post fader"), "{}", words(&hop));
}

/// A sub-group fed by a strip on its SUB is on the path of wbs-faders-master, with the strip's flow as its input;
/// a group with nothing feeding it is not.
#[test]
fn a_sub_group_is_on_the_master_path() {
    let status = rack();
    let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
    let words_text = words(&hop);
    assert!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, to MASTER 1 (L) and MASTER 2 (R)"), "{words_text}");
    assert!(!words_text.contains("SUB-GROUP 1:") && !words_text.contains("SUB-GROUP 4:"), "empty groups are not listed: {words_text}");
    assert_eq!(hop.inputs.iter().filter(|input| **input == wbs_plugin::path::Input::Flow("in-1".into())).count(), 2, "CH 1 direct and through SUB 3");
    // With its equaliser in, the group comes back from its M462B.
    let mut status = rack();
    status["groups"][2]["filt"] = true.into();
    let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
    assert!(hop.inputs.contains(&wbs_plugin::path::Input::Flow(crate::rack_out(&crate::group_insert_module(2, 0)))));
}

/// The path of wbs-faders-master names the source that is heard: input 2 when it is in use (XTM #429), also with
/// no source on input 1.
#[test]
fn the_master_path_names_the_input_in_use() {
    use wbs_plugin::path::Input;
    let mut status = rack();
    status["channels"][0]["second"] = serde_json::json!({"flow": "in-spare"});
    let inputs = |status: &serde_json::Value| super::hop_in(status, "wbs-faders-master").unwrap().inputs;
    assert!(inputs(&status).contains(&Input::Flow("in-1".into())) && !inputs(&status).contains(&Input::Flow("in-spare".into())));
    status["channels"][0]["input_in_use"] = 2.into();
    assert!(inputs(&status).contains(&Input::Flow("in-spare".into())) && !inputs(&status).contains(&Input::Flow("in-1".into())));
    status["channels"][0]["flow"] = "".into();
    assert!(inputs(&status).contains(&Input::Flow("in-spare".into())));
}

/// A live group auxiliary send and the INTERCOM talk are on the path of wbs-faders-aux; an auxiliary master that is OFF shows.
#[test]
fn group_sends_and_talk_are_on_the_auxiliary_path() {
    let mut status = rack();
    status["groups"][2]["aux"][0] = serde_json::json!({"level_db": -3.0, "pre": true, "on": true});
    status["aux_masters"][1]["talk"] = true.into();
    status["aux_masters"][3]["on"] = false.into();
    let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
    let words_text = words(&hop);
    assert!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, AUX 1 -3.0 dB pre fader"), "{words_text}");
    assert!(words_text.contains("INTERCOM talk into AUX 2"), "{words_text}");
    assert!(words_text.contains("(M479 AUX 4 OFF)"), "{words_text}");
    assert!(hop.inputs.contains(&wbs_plugin::path::Input::Flow("wbs-coms-aux2".into())));
    // The group send with its ON key off: gone.
    status["groups"][2]["aux"][0]["on"] = false.into();
    assert!(!words(&super::hop_in(&status, "wbs-faders-aux").unwrap()).contains("SUB-GROUP"));
}

/// The SDP (Session Description Protocol) follows the buses (user, 2026-12-19: "a mix and a sub and a sub group should update the sdp and the
/// signalling as things are added and taken from the busses"): a strip put on the MIX, on a SUB, or through a
/// SUB-GROUP is on that bus's path at once, and gone again when taken off. The AES67 transmitter of the bus reads
/// this path each 3 s and announces a new SDP version when it changes (apps/aes67 info.rs), so the path is the
/// signalling.
#[test]
fn the_buses_follow_what_is_added_and_taken() {
    use wbs_plugin::path::Input;
    let has = |status: &serde_json::Value, bus: &str| {
        let hop = super::hop_in(status, bus).unwrap();
        (hop.inputs.contains(&Input::Flow("in-2".into())), words(&hop))
    };
    let mut status = rack();
    status["channels"][1]["flow"] = "in-2".into();
    for bus in ["wbs-faders-master", "wbs-faders-sub"] {
        assert!(!has(&status, bus).0, "CH 2 on no bus yet: not on {bus}");
    }
    // the MIX: Channel 2 added to MASTER 1, then taken off
    status["channels"][1]["m1"] = true.into();
    let (on, words_text) = has(&status, "wbs-faders-master");
    assert!(on && words_text.contains("M470F CH 2"), "added to the mix: {words_text}");
    status["channels"][1]["m1"] = false.into();
    let (on, words_text) = has(&status, "wbs-faders-master");
    assert!(!on && !words_text.contains("M470F CH 2"), "taken from the mix: {words_text}");
    // a SUB: Channel 2 added to SUB 5, then taken off
    status["channels"][1]["subs"][4] = true.into();
    let (on, words_text) = has(&status, "wbs-faders-sub");
    assert!(on && words_text.contains("CH 2"), "added to SUB 5: {words_text}");
    // … and so through SUB-GROUP 5 onto the mix
    let (on, words_text) = has(&status, "wbs-faders-master");
    assert!(on && words_text.contains("M473 SUB-GROUP 5"), "SUB-GROUP 5 carries CH 2 to the mix: {words_text}");
    status["channels"][1]["subs"][4] = false.into();
    let (on, words_text) = has(&status, "wbs-faders-sub");
    assert!(!on && !words_text.contains("CH 2"), "taken from SUB 5: {words_text}");
    let (on, words_text) = has(&status, "wbs-faders-master");
    assert!(!on && !words_text.contains("SUB-GROUP 5:"), "SUB-GROUP 5 empty again, off the mix path: {words_text}");
    // a strip switched off leaves every bus
    status["channels"][0]["on"] = false.into();
    let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
    assert!(!hop.inputs.contains(&Input::Flow("in-1".into())), "CH 1 off: {}", words(&hop));
}

/// The PRE rule of each auxiliary master comes after every parameter from before it (the last of them is the place
/// of PFL; the parameters of the second inputs are newer, and come after the rules), an option list with
/// `channel_on` first, and its body sets the rule.
#[test]
fn the_rules_of_the_sends_before_the_fader_come_after_the_older_parameters() {
    let parameters = super::params();
    let older = parameters.iter().position(|parameter| parameter.path == "faders/pfl_point").expect("the place of PFL") + 1;
    let last = &parameters[older..older + crate::AUXILIARIES];
    for (index, parameter) in last.iter().enumerate() {
        assert_eq!(parameter.path, format!("faders/aux/{}/pre_rule", index + 1));
        assert!(matches!(&parameter.kind, wbs_plugin::params::Kind::Enum(options) if options[0] == "channel_on" && options.len() == 3));
    }
    assert_eq!(last[2].label, "M479 AUX 3 · PRE RULE");
    assert_eq!(last[2].body(&serde_json::json!("cut_when_open")).unwrap().1, serde_json::json!({"aux_master": 3, "pre_rule": "cut_when_open"}));
    assert!(last[2].body(&serde_json::json!("sometimes")).is_err(), "an unknown word is an error");
    assert_eq!(parameters[older + crate::AUXILIARIES].path, "faders/1/second/input", "the parameters of the second inputs come next");
}

/// A PRE-FADER send that the PRE rule of its auxiliary master cuts is not on the path of wbs-faders-aux; a send after
/// the fader follows no rule.
#[test]
fn a_send_that_its_rule_cuts_is_not_on_the_path() {
    let path_words = |status: &serde_json::Value| words(&super::hop_in(status, "wbs-faders-aux").unwrap());
    for (rule, fader_open, heard) in [("channel_on", true, true), ("channel_on", false, true), ("cut_when_closed", true, true), ("cut_when_closed", false, false), ("cut_when_open", true, false), ("cut_when_open", false, true)] {
        let mut status = rack();
        status["channels"][0]["aux"][1] = serde_json::json!({"level_db": -6.0, "pre": true, "on": true});
        status["channels"][0]["fader_open"] = fader_open.into();
        status["groups"][2]["aux"][1] = serde_json::json!({"level_db": -3.0, "pre": true, "on": true});
        status["groups"][2]["fader_open"] = fader_open.into();
        status["aux_masters"][1]["pre_rule"] = rule.into();
        let words_text = path_words(&status);
        assert_eq!(words_text.contains("M470F CH 1: fader +0.0 dB, CH ON, AUX 2 -6.0 dB pre fader"), heard, "{rule}, open {fader_open}: {words_text}");
        assert_eq!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, AUX 2 -3.0 dB pre fader"), heard, "{rule}, open {fader_open}: {words_text}");
        status["channels"][0]["aux"][1]["pre"] = false.into();
        assert!(path_words(&status).contains("AUX 2 -6.0 dB post fader"), "a send after the fader stays, {rule}");
    }
}

/// The path and the mix share one rule for a live send.
#[test]
fn the_send_rule_is_the_mix_rule() {
    assert!(crate::send_live(true, -6.0));
    assert!(!crate::send_live(false, -6.0), "ON off");
    assert!(!crate::send_live(true, crate::AUXILIARY_RANGE[0]), "at the bottom");
}

#[test]
fn the_app_declares_itself() {
    wbs_plugin::shape::declare(&super::APP);
    wbs_plugin::shape::declare(&super::SUBS);
    wbs_plugin::shape::declare(&super::AUXES);
    let app = wbs_plugin::shape::app_of("wbs-faders-master").unwrap();
    assert_eq!((app.name, app.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-master");
    let app = wbs_plugin::shape::app_of("wbs-faders-filt-3").unwrap();
    assert_eq!((app.name, app.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-filt-3");
    let app = wbs_plugin::shape::app_of("wbs-faders-s3").unwrap();
    assert_eq!((app.name, app.domain.name()), ("SUB", "SUMMING"), "wbs-faders-s3");
    let app = wbs_plugin::shape::app_of("wbs-faders-sub").unwrap();
    assert_eq!((app.name, app.domain.name()), ("SUB", "SUMMING"), "wbs-faders-sub");
    let app = wbs_plugin::shape::app_of("wbs-faders-a2").unwrap();
    assert_eq!((app.name, app.domain.name()), ("AUX", "SUMMING"), "wbs-faders-a2");
}
