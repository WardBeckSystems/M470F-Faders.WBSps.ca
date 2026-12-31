// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of tone.rs: where the look finds tone (direct, through an equaliser, a router, an insert return and a
//! mix), where it finds none (time code, an effect return), and what TONE OFF closes.

use super::*;
use crate::body::{FadersPost, ToneOffSet};
use crate::{group_insert_return_flow, insert_return_flow, STRIPS};

/// The paths of the test: two generators that run, a time code generator with no mark, and what is between.
fn paths(flow: &str) -> Option<Hop> {
    let hop = Hop::new();
    Some(match flow {
        "tone-direct" => hop.origin("generator: POD-33 REF 1").carries(MARK),
        "tone-two" => hop.origin("generator: M446 OT157").carries(MARK),
        "equaliser-out" => hop.flow("tone-direct").step("EQ"),
        "router-out" => hop.flow("equaliser-out"),
        "mix" => hop.flow("voice").flow("tone-direct"),
        "voice" => hop.origin("microphone"),
        "time-code" => hop.origin("generator: time code"),
        // An effect that takes the AUXILIARY of the console. The AUXILIARY has tone from a strip: that is the strip's tone.
        "effect-out" => hop.flow("wbs-faders-aux"),
        "wbs-faders-aux" => hop.flow("tone-direct"),
        "wbs-coms-aux2" => hop.flow("tone-two"),
        other if other == insert_return_flow(3) => hop.flow("tone-two"),
        other if other == group_insert_return_flow(2) => hop.flow("router-out"),
        _ => return None,
    })
}

/// Gives a rack with: tone on channels 1, 2 and 3 (direct, through an equaliser, through a router), on the INSERT
/// return of channel 4, in the mix of channel 5; time code on channel 6; an effect return on channel 7; channel 8
/// with tone and CHANNEL ON off; the tone on the own flow of sub-group 2 and on the INSERT return of sub-group 3.
fn rack_with_tone() -> Rack {
    let mut state = Rack::new();
    for (strip_index, flow) in ["tone-direct", "equaliser-out", "router-out", "voice", "mix", "time-code", "effect-out", "tone-direct"].into_iter().enumerate() {
        state.strips[strip_index].flow = flow.into();
    }
    state.strips[3].point = true;
    state.strips[3].insert_label = "OUTBOARD".into();
    state.strips[7].on = false;
    state.groups[1].flow = "tone-direct".into();
    state.groups[1].channels = 2;
    state.groups[2].point = true;
    state.groups[2].insert_label = "OUTBOARD".into();
    state
}

/// Looks at rack `state` with the paths of the test. `talk`: AUXILIARY 2 takes the INTERCOM talk now.
fn looked(state: &Rack, talk: bool) -> Found {
    let status = serde_json::to_value(crate::reply(state)).unwrap();
    let mut from = sources(&status);
    if talk {
        from.talk[1] = "wbs-coms-aux2".into();
    }
    look_with(&from, &crate::own_out, &paths)
}

#[test]
fn the_look_starts_at_the_input_and_at_the_insert_return() {
    let status = serde_json::to_value(crate::reply(&rack_with_tone())).unwrap();
    let from = sources(&status);
    // The input first; then the flow that brings the strip to the buses (its COMPRESSOR module from the start).
    assert_eq!(from.strips[0][0], "tone-direct");
    assert_eq!(from.strips[0].len(), 2);
    assert_eq!(from.strips[3], ["voice".to_string(), insert_return_flow(3)]);
    assert!(from.strips[8].is_empty(), "a strip with no source has no start");
    assert_eq!((from.group_flows[1].as_str(), from.group_flows[0].as_str()), ("tone-direct", ""));
    assert_eq!(from.group_returns[2], group_insert_return_flow(2));
    assert!(from.group_returns[1].is_empty() && from.talk.iter().all(String::is_empty));
    assert!(!from.is_empty());
    assert!(sources(&serde_json::to_value(crate::reply(&Rack::new())).unwrap()).is_empty(), "a new rack has nothing to look at");
}

#[test]
fn tone_is_found_direct_and_through_an_equaliser_a_router_an_insert_return_and_a_mix() {
    let marks = looked(&rack_with_tone(), true);
    assert!(marks.looked);
    let strips: Vec<&str> = marks.strips.iter().take(9).map(String::as_str).collect();
    assert_eq!(strips, ["POD-33 REF 1", "POD-33 REF 1", "POD-33 REF 1", "M446 OT157", "POD-33 REF 1", "", "", "POD-33 REF 1", ""]);
    assert_eq!(marks.strip(5), "", "time code is a generator, and no tone");
    assert_eq!(marks.strip(6), "", "an effect return is not followed into the console's own AUX");
    assert_eq!((marks.group(0), marks.group(1), marks.group(2)), ("", "POD-33 REF 1", "POD-33 REF 1"));
    assert_eq!((marks.group_flows[1].as_str(), marks.group_returns[2].as_str(), marks.group_returns[1].as_str()), ("POD-33 REF 1", "POD-33 REF 1", ""));
    assert_eq!(marks.talk[1], "M446 OT157");
    assert_eq!(marks.strip(STRIPS + 5), "", "a strip that is not there has no tone");
}

#[test]
fn each_flow_is_asked_one_time_in_a_look() {
    let asked = RefCell::new(Vec::<String>::new());
    let counted = |flow: &str| {
        asked.borrow_mut().push(flow.to_string());
        paths(flow)
    };
    let status = serde_json::to_value(crate::reply(&rack_with_tone())).unwrap();
    look_with(&sources(&status), &crate::own_out, &counted);
    let asked = asked.into_inner();
    assert_eq!(asked.iter().filter(|flow| *flow == "tone-direct").count(), 1, "{asked:?}");
    assert!(!asked.iter().any(|flow| flow == "wbs-faders-aux"), "the console's own output is not asked");
}

#[test]
fn tone_off_closes_the_marked_channels_and_leaves_the_others() {
    let mut state = rack_with_tone();
    let marks = looked(&state, true);
    let before = state.clone();
    assert_eq!(to_close(&state, &marks), Closed { channels: vec![1, 2, 3, 4, 5], groups: vec![2, 3], left: vec!["AUX 2: INTERCOM".into()] });
    let (closed, unwired) = close(&mut state, &marks);
    assert_eq!(closed.channels, [1, 2, 3, 4, 5], "channel 8 was off: it is not closed again");
    assert_eq!((closed.groups.as_slice(), unwired.as_slice()), ([2, 3].as_slice(), [2].as_slice()));
    for strip_index in 0..5 {
        assert!(!state.strips[strip_index].on, "channel {}", strip_index + 1);
        assert_eq!(state.strips[strip_index].flow, before.strips[strip_index].flow, "the input stays picked");
        assert_eq!(state.strips[strip_index].level_decibels, before.strips[strip_index].level_decibels, "the fader stays");
    }
    assert!(state.strips[5].on && state.strips[6].on && state.strips[8].on, "time code, the effect return and an empty strip play on");
    assert!(state.strips[3].point, "the INSERT of a strip stays in: CH ON closes the strip");
    assert_eq!((state.groups[1].flow.as_str(), state.groups[1].channels), ("", 0), "the own flow of the sub-group is taken off");
    assert!(state.groups[1].on && state.groups[2].on, "the sub-groups stay on: their strips play on");
    assert!(!state.groups[2].point && state.groups[2].insert_label.is_empty(), "the INSERT of the sub-group goes out");
    // A second press closes nothing: the talk is still left, so the key stays lit.
    let after = to_close(&state, &looked(&state, true));
    assert_eq!(after, Closed { channels: vec![], groups: vec![], left: vec!["AUX 2: INTERCOM".into()] });
    assert!(on_console(&after));
    assert!(!on_console(&to_close(&state, &looked(&state, false))), "with no talk the console has no tone");
    // The marks of the closed strips stay: the tone is still at their input.
    assert_eq!(looked(&state, false).strip(0), "POD-33 REF 1");
}

#[test]
fn the_reply_marks_each_channel_and_sub_group_and_the_console() {
    let state = rack_with_tone();
    let marks = looked(&state, false);
    let reply = serde_json::to_value(crate::reply_with(&state, &marks)).unwrap();
    assert_eq!((&reply["channels"][3]["tone"], &reply["channels"][3]["tone_from"]), (&json!(true), &json!("M446 OT157")));
    assert_eq!((&reply["channels"][5]["tone"], &reply["channels"][5]["tone_from"]), (&json!(false), &json!("")));
    assert_eq!((&reply["groups"][1]["tone"], &reply["groups"][2]["tone_from"], &reply["groups"][0]["tone"]), (&json!(true), &json!("POD-33 REF 1"), &json!(false)));
    assert_eq!(reply["tone"], true);
    let plain = serde_json::to_value(crate::reply(&state)).unwrap();
    assert_eq!((&plain["tone"], &plain["channels"][0]["tone"]), (&json!(false), &json!(false)), "before a look nothing is marked");
    assert!(!Found::default().looked);
}

#[test]
fn the_body_of_the_key_parses_and_a_false_press_does_nothing() {
    let parse = |value: Value| crate::body::parse(value.as_object().unwrap()).unwrap();
    assert_eq!(parse(json!({"tone_off": true})), FadersPost::ToneOff(ToneOffSet { tone_off: true }));
    assert_eq!(parse(json!({"tone_off": 1, "ch": 3, "on": true})), FadersPost::ToneOff(ToneOffSet { tone_off: true }), "the key wins over a channel");
    assert_eq!(parse(json!({"tone_off": 0})), FadersPost::ToneOff(ToneOffSet { tone_off: false }));
    let body = serde_json::to_value(FadersPost::ToneOff(ToneOffSet { tone_off: true })).unwrap();
    assert_eq!(body, json!({"tone_off": true}));
    // No press: nothing is looked at and nothing is locked.
    tone_off(false);
}
