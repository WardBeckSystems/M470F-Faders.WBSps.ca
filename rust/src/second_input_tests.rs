// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of second_input.rs: the keys of a POST, the saved file, the fade with no click, the fall back with its
//! times, the tally of each input and the parameters (XTM (Ward-Beck XTM console) #429).

use super::*;
use crate::body::{parse, FadersPost};

/// Gives the keys of the two inputs that the POST body `body` has for a channel.
fn keys_of(body: Value) -> InputKeys {
    match parse(body.as_object().expect("an object")).expect("the body parses") {
        FadersPost::Channel(setting) => setting.inputs,
        other => panic!("{other:?} is not for a channel"),
    }
}

/// Applies the POST body `body` to `strip` as `post` does: the refusal first, then the change.
fn post_to(strip: &mut Strip, body: Value) -> Result<bool, String> {
    let keys = keys_of(body);
    refuse_empty_pick(strip, &keys)?;
    Ok(apply(strip, &keys))
}

/// Gives a strip with a source on each input.
fn strip_with_two_inputs() -> Strip {
    let mut strip = Strip::new();
    strip.flow = "wbs-mic-a".into();
    post_to(&mut strip, json!({"ch": 3, "second": {"flow": "wbs-mic-b", "sens_db": -4}})).expect("a second source");
    strip
}

/// A block of one channel where each sample is `level`.
fn steady(level: f32, frame_count: usize) -> Vec<Vec<f32>> {
    vec![vec![level; frame_count]]
}

/// Mixes one block of the two steady inputs of `strip`, and gives the samples.
fn mixed(strip: &mut Strip, levels: [Option<f32>; 2], frame_count: usize) -> Vec<f64> {
    let blocks = levels.map(|level| level.map_or(Vec::new(), |level| steady(level, frame_count)));
    let mut signal = vec![vec![0.0; frame_count]];
    mix_inputs(strip, [&blocks[0], &blocks[1]], &mut signal);
    signal.remove(0)
}

#[test]
fn a_post_sets_the_second_input_and_the_pick() {
    let mut strip = Strip::new();
    strip.flow = "wbs-mic-a".into();
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "second": {"flow": " wbs-mic-b ", "sens_db": -40}})), Ok(true), "a new flow: the worker opens it");
    assert_eq!((strip.inputs.second.flow.as_str(), strip.inputs.second.sensitivity_decibels), ("wbs-mic-b", SENSITIVITY_RANGE[0]));
    assert_eq!((strip.input_in_use(), strip.source()), (1, "wbs-mic-a"), "a second source alone changes nothing that is heard");
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "input": 2})), Ok(false));
    assert_eq!((strip.inputs.pick, strip.input_in_use(), strip.source()), (2, 2, "wbs-mic-b"));
    // An option parameter sends its value as text.
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "input": "1", "trims_linked": 1, "fall_back": true})), Ok(false));
    assert_eq!((strip.inputs.pick, strip.inputs.trims_linked, strip.inputs.fall_back), (1, true, true));
    assert_eq!(parse(json!({"ch": 3, "input": 3}).as_object().unwrap()).unwrap_err(), "input must be 1 or 2");
    assert_eq!(parse(json!({"ch": 3, "second": "wbs-mic-b"}).as_object().unwrap()).unwrap_err(), "second must be {flow?, sens_db?}");
    assert!(parse(json!({"ch": 3, "second": {"flow": "wbs-faders-master"}}).as_object().unwrap()).unwrap_err().contains("cannot take the bucket's own output"));
}

#[test]
fn a_pick_of_input_2_with_no_source_is_an_error_and_changes_nothing() {
    let mut strip = Strip::new();
    strip.flow = "wbs-mic-a".into();
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "input": 2, "fall_back": true})), Err("input 2 has no source".to_string()));
    assert_eq!((strip.inputs.pick, strip.inputs.fall_back), (1, false), "nothing of the body is applied");
    // In one body with its source it is right.
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "input": 2, "second": {"flow": "wbs-mic-b"}})), Ok(true));
    assert_eq!(strip.source(), "wbs-mic-b");
    // The source of input 2 goes: the strip hears input 1 again.
    assert_eq!(post_to(&mut strip, json!({"ch": 3, "second": {"flow": ""}})), Ok(true));
    assert_eq!((strip.inputs.pick, strip.source()), (1, "wbs-mic-a"));
}

#[test]
fn a_pick_changes_no_insert_no_assign_and_no_send() {
    let mut strip = strip_with_two_inputs();
    (strip.subs[2], strip.point, strip.pan, strip.level_decibels) = (true, true, 0.25, -6.0);
    strip.auxiliary_sends[1].level_decibels = -3.0;
    let before = (strip.coefficients(), strip.switches(), strip.has_source());
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    assert_eq!((strip.coefficients(), strip.switches(), strip.has_source()), before);
    // A strip with a source on input 2 only still has its inserts.
    strip.flow.clear();
    assert!(strip.has_source());
}

#[test]
fn the_saved_file_keeps_both_inputs_and_an_older_file_has_input_1_only() {
    let mut strips = vec![Strip::new(), Strip::new()];
    strips[1].flow = "wbs-mic-a".into();
    post_to(&mut strips[1], json!({"ch": 2, "second": {"flow": "wbs-mic-b", "sens_db": -4}, "input": 2, "trims_linked": true, "fall_back": true})).unwrap();
    strips[1].inputs.second.label = "HOST SPARE".into();
    let kept = crate::store::saved(&strips, &[], &[]);
    assert_eq!(kept["channels"][0], json!({}), "a strip as new keeps nothing");
    assert_eq!(kept["channels"][1], json!({"flow": "wbs-mic-a", "second": {"flow": "wbs-mic-b", "label": "HOST SPARE", "sens_db": -4.0}, "input": 2, "trims_linked": true, "fall_back": true}));
    let mut loaded = vec![Strip::new(), Strip::new()];
    crate::store::load_into(&kept, &mut loaded);
    let inputs = &loaded[1].inputs;
    assert_eq!((inputs.second.flow.as_str(), inputs.second.label.as_str(), inputs.second.sensitivity_decibels), ("wbs-mic-b", "HOST SPARE", -4.0));
    assert_eq!((inputs.pick, inputs.trims_linked, inputs.fall_back, inputs.mix), (2, true, true, 1.0), "the fade starts at the pick");
    assert_eq!(loaded[1].source(), "wbs-mic-b");
    // A file from before the second input, and one with a pick that has no source.
    crate::store::load_into(&json!({"channels": [{"flow": "wbs-old"}, {"flow": "wbs-old", "input": 2}]}), &mut loaded);
    for strip in &loaded {
        assert_eq!((strip.inputs.pick, strip.source(), strip.inputs.second.flow.as_str(), strip.inputs.fall_back), (1, "wbs-old", "", false));
    }
}

#[test]
fn the_reply_names_the_input_in_use() {
    let mut strip = strip_with_two_inputs();
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    let reply = serde_json::to_value(reply(&strip)).unwrap();
    assert_eq!(reply, json!({"input": 2, "input_in_use": 2, "second": {"flow": "wbs-mic-b", "label": "", "sens_db": -4.0}, "trims_linked": false, "fall_back": false, "input_dbfs": [[], []], "inputs_on_air": [false, true]}));
    assert_eq!(source_of(&json!({"flow": "wbs-mic-a", "second": {"flow": "wbs-mic-b"}, "input_in_use": 2})), "wbs-mic-b");
    assert_eq!(source_of(&json!({"flow": "wbs-mic-a"})), "wbs-mic-a", "a status from before the second input");
}

/// A pick fades in a straight line over `FADE_FRAMES`: between two steady sources of different level, no step from one
/// sample to the next is larger than the step of the fade. Also with a pick in the middle of a fade.
#[test]
fn a_pick_makes_no_click() {
    const FRAMES: usize = 96;
    let (first, second) = (0.8_f32, 0.2_f32);
    let largest_step = f64::from(first - second) / FADE_FRAMES as f64 + 1e-9;
    let mut strip = strip_with_two_inputs();
    strip.inputs.second.sensitivity_decibels = 0.0;
    let mut heard = mixed(&mut strip, [Some(first), Some(second)], FRAMES);
    assert!(heard.iter().all(|sample| (*sample - f64::from(first)).abs() < 1e-9), "input 1 alone before the pick");
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    for _block in 0..3 {
        heard.extend(mixed(&mut strip, [Some(first), Some(second)], FRAMES));
    }
    // Back to input 1 in the middle of the fade, and on to its end.
    post_to(&mut strip, json!({"ch": 3, "input": 1})).unwrap();
    for _block in 0..2 {
        heard.extend(mixed(&mut strip, [Some(first), Some(second)], FRAMES));
    }
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    for _block in 0..8 {
        heard.extend(mixed(&mut strip, [Some(first), Some(second)], FRAMES));
    }
    for pair in heard.windows(2) {
        assert!((pair[1] - pair[0]).abs() <= largest_step, "a step of {} between two samples", pair[1] - pair[0]);
    }
    assert!((heard[heard.len() - 1] - f64::from(second)).abs() < 1e-9, "input 2 alone at the end");
    assert_eq!(strip.inputs.mix, 1.0);
}

/// A source that is not there is silence: the fade goes to silence and back in the same straight line.
#[test]
fn a_missing_source_fades_as_silence() {
    const FRAMES: usize = 240;
    let mut strip = strip_with_two_inputs();
    let mut heard = mixed(&mut strip, [Some(0.5), None], FRAMES);
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    for _block in 0..3 {
        heard.extend(mixed(&mut strip, [Some(0.5), None], FRAMES));
    }
    for pair in heard.windows(2) {
        assert!((pair[1] - pair[0]).abs() <= 0.5 / FADE_FRAMES as f64 + 1e-9);
    }
    assert_eq!(heard[heard.len() - 1], 0.0, "the picked source is gone: silence");
    // The other way: input 1 has no block, input 2 sounds with its own SENSITIVITY.
    let mut strip = strip_with_two_inputs();
    strip.inputs.pick = 2;
    settle_without_audio(&mut strip);
    strip.inputs.second.sensitivity_gain = sensitivity_to_gain(-4.0);
    let heard = mixed(&mut strip, [None, Some(0.5)], FRAMES);
    assert!(heard.iter().all(|sample| (*sample - 0.5 * sensitivity_to_gain(-4.0)).abs() < 1e-9));
}

/// A strip with input 1 only gives the same samples as before the second input: SENSITIVITY ramped across the block.
#[test]
fn one_input_keeps_its_path() {
    let mut strip = Strip::new();
    strip.flow = "wbs-mic-a".into();
    strip.sensitivity_decibels = -6.0;
    let heard = mixed(&mut strip, [Some(0.5), None], 4);
    let gain = sensitivity_to_gain(-6.0);
    for (frame_index, sample) in heard.iter().enumerate() {
        assert_eq!(*sample, 0.5 * (1.0 + (gain - 1.0) * (frame_index + 1) as f64 / 4.0));
    }
}

/// The fall back with its times: 3 seconds of silence on input 1 while input 2 sounds, back after 1 second of sound.
#[test]
fn the_fall_back_and_its_times() {
    let (loud, silent) = (0.1_f32, 0.0001_f32);
    let start = Instant::now();
    let at = |milliseconds: u64| start + Duration::from_millis(milliseconds);
    let mut strip = strip_with_two_inputs();
    // Off at the start: nothing falls back.
    fall_back_step(&mut strip.inputs, [silent, loud], at(0));
    fall_back_step(&mut strip.inputs, [silent, loud], at(10_000));
    assert_eq!(strip.input_in_use(), 1, "FALL BACK is off at the start");
    post_to(&mut strip, json!({"ch": 3, "fall_back": true})).unwrap();
    fall_back_step(&mut strip.inputs, [silent, loud], at(10_000));
    fall_back_step(&mut strip.inputs, [silent, loud], at(12_990));
    assert_eq!(strip.input_in_use(), 1, "not before 3 seconds");
    fall_back_step(&mut strip.inputs, [silent, silent], at(13_000));
    assert_eq!(strip.input_in_use(), 1, "not while input 2 is silent too");
    fall_back_step(&mut strip.inputs, [silent, loud], at(13_010));
    assert_eq!((strip.input_in_use(), strip.inputs.pick, strip.source()), (2, 1, "wbs-mic-b"), "fallen back; the stored pick stays");
    // Input 1 sounds again: back after 1 second of sound; a silent block starts the second again.
    fall_back_step(&mut strip.inputs, [loud, loud], at(14_000));
    fall_back_step(&mut strip.inputs, [silent, loud], at(14_500));
    fall_back_step(&mut strip.inputs, [loud, loud], at(14_600));
    fall_back_step(&mut strip.inputs, [loud, loud], at(15_590));
    assert_eq!(strip.input_in_use(), 2);
    fall_back_step(&mut strip.inputs, [loud, loud], at(15_600));
    assert_eq!(strip.input_in_use(), 1, "back on input 1");
    // A sound on input 1 in the 3 seconds starts them again.
    fall_back_step(&mut strip.inputs, [silent, loud], at(16_000));
    fall_back_step(&mut strip.inputs, [loud, loud], at(18_000));
    fall_back_step(&mut strip.inputs, [silent, loud], at(18_100));
    fall_back_step(&mut strip.inputs, [silent, loud], at(20_000));
    assert_eq!(strip.input_in_use(), 1);
    fall_back_step(&mut strip.inputs, [silent, loud], at(21_100));
    assert_eq!(strip.input_in_use(), 2);
    // A pick by hand ends it until input 1 sounds again.
    post_to(&mut strip, json!({"ch": 3, "input": 1})).unwrap();
    assert_eq!(strip.input_in_use(), 1);
    fall_back_step(&mut strip.inputs, [silent, loud], at(22_000));
    fall_back_step(&mut strip.inputs, [silent, loud], at(30_000));
    assert_eq!(strip.input_in_use(), 1, "it waits for input 1");
    fall_back_step(&mut strip.inputs, [loud, loud], at(30_010));
    fall_back_step(&mut strip.inputs, [silent, loud], at(30_020));
    fall_back_step(&mut strip.inputs, [silent, loud], at(33_020));
    assert_eq!(strip.input_in_use(), 2, "and then judges again");
    // With input 2 picked by hand it does nothing: the strip stays on input 2 whatever input 1 does.
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    fall_back_step(&mut strip.inputs, [loud, silent], at(40_000));
    fall_back_step(&mut strip.inputs, [loud, silent], at(50_000));
    assert_eq!((strip.input_in_use(), strip.inputs.fell_back), (2, false));
}

/// The tally of each input: only the input in use of a strip that is on air, and a pick swaps the two.
#[test]
fn a_pick_swaps_the_tallies_of_the_inputs() {
    let mut strip = strip_with_two_inputs();
    assert_eq!(strip.inputs_on_air(), [true, false]);
    post_to(&mut strip, json!({"ch": 3, "input": 2})).unwrap();
    assert_eq!(strip.inputs_on_air(), [false, true]);
    strip.on = false;
    assert_eq!(strip.inputs_on_air(), [false, false], "CHANNEL ON is out");
    strip.on = true;
    strip.fader_is_open = false;
    assert_eq!(strip.inputs_on_air(), [false, false], "the fader is closed");
    strip.fader_is_open = true;
    (strip.master_1, strip.master_2) = (false, false);
    assert_eq!(strip.inputs_on_air(), [false, false], "no master and no SUB");
    strip.subs[0] = true;
    assert_eq!(strip.inputs_on_air(), [false, true]);
    // A fall back moves the tally too.
    let mut strip = strip_with_two_inputs();
    strip.inputs.fell_back = true;
    assert_eq!(strip.inputs_on_air(), [false, true]);
}

/// The parameters of the two inputs are the last of the list, eight for each strip, with their bodies.
#[test]
fn the_parameters_of_the_two_inputs() {
    let parameters = parameters();
    assert_eq!(parameters.len(), 8 * crate::STRIPS);
    let of_strip_3: Vec<&wbs_plugin::params::Parameter> = parameters.iter().filter(|parameter| parameter.path.starts_with("faders/3/")).collect();
    let paths: Vec<&str> = of_strip_3.iter().map(|parameter| parameter.path.as_str()).collect();
    assert_eq!(paths, ["faders/3/second/input", "faders/3/second/sens", "faders/3/input_pick", "faders/3/trims_linked", "faders/3/fall_back", "faders/3/input_in_use", "faders/3/first/on_air", "faders/3/second/on_air"]);
    assert_eq!(of_strip_3[0].body(&json!("wbs-mic-b")).unwrap().1, json!({"ch": 3, "second": {"flow": "wbs-mic-b"}}));
    assert_eq!(of_strip_3[1].body(&json!(-4.0)).unwrap().1, json!({"ch": 3, "second": {"sens_db": -4.0}}));
    assert_eq!(of_strip_3[2].body(&json!(2)).unwrap().1, json!({"ch": 3, "input": "2"}));
    assert!(of_strip_3[2].body(&json!(3)).is_err());
    assert_eq!((of_strip_3[0].on_air, of_strip_3[1].on_air, of_strip_3[2].on_air), (true, false, true), "a new source and a pick can take a signal off air");
    for read_only in &of_strip_3[5..] {
        assert!(read_only.set.is_none() && !read_only.on_air, "{} is read only", read_only.path);
    }
    let all = crate::plugin::params();
    // The parameters of REPLAY (replay.rs) are newer and come straight after these; the on-air tallies (XTM #401) and
    // the tone parameters (XTM #403) come after REPLAY, and the four
    // triggers of the listen buses (XTM #452) are the last.
    let first = all.iter().position(|parameter| parameter.path == "faders/1/second/input").expect("the second input of strip 1");
    assert_eq!(all[first - 1].path, "faders/aux/8/pre_rule", "after every older parameter");
    assert_eq!(all[first + parameters.len()].path, "faders/replay", "REPLAY comes after the second inputs");
    assert_eq!(all[first + parameters.len() + crate::replay::parameters().len()].path, "faders/1/on_air", "the on-air tallies come after REPLAY");
}
