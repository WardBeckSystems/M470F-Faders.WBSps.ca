// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the rack's mixing rules and of POST /api/faders (lib.rs).
//!
//! Why a separate file: lib.rs is over the length limit of a file with them.

use super::*;
use crate::store::{load_groups, load_into};

/// SOLO CLEAR puts out every SOLO, PFL and AFL key, and nothing else.
#[test]
fn solo_clear_puts_every_listen_key_out() {
    let mut state = crate::Rack::new();
    state.solo_in_place = true;
    assert!(!crate::any_listen_key(&state.strips));
    (state.strips[0].solo, state.strips[1].before_fader_listen, state.strips[2].after_fader_listen, state.strips[3].solo_safe) = (true, true, true, true);
    assert!(crate::any_listen_key(&state.strips));
    crate::clear_listen_keys(&mut state.strips);
    assert!(!crate::any_listen_key(&state.strips) && state.strips[3].solo_safe && state.solo_in_place);
}

/// A change of the SOLO mode puts every SOLO key out and keeps SOLO SAFE, PFL and AFL; the same mode again changes nothing.
#[test]
fn a_change_of_the_solo_mode_puts_solo_out() {
    let mut state = crate::Rack::new();
    let strip = &mut state.strips[2];
    (strip.solo, strip.solo_safe, strip.after_fader_listen) = (true, true, true);
    crate::set_solo_mode(&mut state, false);
    assert!(state.strips[2].solo, "the same mode: the key stays");
    crate::set_solo_mode(&mut state, true);
    let strip = &state.strips[2];
    assert!(state.solo_in_place && !strip.solo && strip.solo_safe && strip.after_fader_listen);
    state.strips[2].solo = true;
    crate::set_solo_mode(&mut state, false);
    assert!(!state.solo_in_place && !state.strips[2].solo);
}

/// Outside solo in place no listen key changes a gain onto MASTER, SUB, AUXILIARY or a track: the programme is the same
/// with and without PFL (pre-fader listen), AFL (after-fader listen) and SOLO, bit for bit.
#[test]
fn a_listen_key_outside_solo_in_place_changes_no_programme_gain() {
    let mut strip = Strip::new();
    strip.subs[1] = true;
    strip.auxiliary_sends[0] = AuxiliarySend { level_decibels: -3.0, before_fader: true, on: true, pan: None, rear: 0.0 };
    (strip.level_decibels, strip.pan) = (-7.5, 0.3);
    let without = strip.coefficients_with(false);
    (strip.solo, strip.before_fader_listen, strip.after_fader_listen) = (true, true, true);
    // The worker asks for the solo cut only in the solo in place mode (worker.rs: `solo_in_place && any strip soloed`).
    assert_eq!(strip.coefficients_with(false).map(f64::to_bits), without.map(f64::to_bits));
    // Another strip, with no key in, keeps its gains too.
    let other = Strip::new();
    assert_eq!(other.coefficients_with(false).map(f64::to_bits), Strip::new().coefficients().map(f64::to_bits));
}

/// Checks that the devices list has the 128 channels, the 8 sub-groups, then MASTER, PFL, AFL, SUB 1 … 8, AUXILIARY 1 … 8 and the 8 group control amplifiers.
#[test]
fn devices_channels_groups_buses() {
    let listed = devices();
    let ids: Vec<&str> = listed.iter().map(|device| device.id.as_str()).collect();
    let mut want: Vec<String> = (1..=STRIPS).map(|number| format!("ch{number}")).collect();
    want.extend((1..=GROUPS).map(|number| format!("sg{number}")));
    want.push("master".into());
    want.extend(["pfl".into(), "afl".into()]);
    want.extend((1..=SUBS).map(|number| format!("sub{number}")));
    want.extend((1..=AUXILIARIES).map(|number| format!("aux{number}")));
    want.extend((1..=GROUP_CONTROL_AMPLIFIERS).map(|number| format!("gca{number}")));
    assert_eq!(ids, want);
    assert!(listed[..STRIPS].iter().all(|device| device.kind == "channel"));
    let buses = listed.len() - GROUP_CONTROL_AMPLIFIERS;
    assert!(listed[STRIPS..buses].iter().all(|device| device.kind == "bus"));
    assert!(listed[buses..].iter().all(|device| device.kind == "gca"));
    assert_eq!(listed.iter().find(|device| device.id == "aux2").unwrap().writes[0], "wbs-faders-aux");
}

/// Checks that a GCA (Group Control Amplifier) names the flows of its strips once and the buses that they feed, and nothing without a strip.
#[test]
fn an_amplifier_names_the_flows_of_its_strips() {
    let mut state = Rack::new();
    let amplifier_device = |state: &Rack, number: usize| devices_of(state).into_iter().find(|device| device.id == format!("gca{number}")).unwrap();
    assert!(!amplifier_device(&state, 2).on && amplifier_device(&state, 2).reads.is_empty() && amplifier_device(&state, 2).writes.is_empty());
    for strip_index in [0, 4] {
        state.strips[strip_index].group_control_amplifier = 2;
        state.strips[strip_index].flow = "src-1".into();
    }
    let device = amplifier_device(&state, 2);
    assert_eq!((device.on, device.reads, device.writes), (true, vec!["src-1".to_string()], vec![OUTPUTS[0].0.to_string()]));
    state.strips[4].subs[0] = true;
    assert_eq!(amplifier_device(&state, 2).writes, [OUTPUTS[0].0, OUTPUTS[1].0]);
    state.group_control_amplifiers[1].on = false;
    assert!(!amplifier_device(&state, 2).on);
    assert!(amplifier_device(&state, 1).reads.is_empty(), "the other GCAs stay empty");
}

/// Mixes one sample of strip `strip` onto new buses. Why: most tests need one sample only.
fn run(strip: &Strip, left: f64, right: f64) -> [Vec<Vec<f64>>; 3] {
    let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|bus_index| vec![vec![0.0; 1]; OUTPUTS[bus_index].2]);
    apply(&[left], &[right], &[strip.coefficients()], &mut buses);
        add_mono_sends((left + right) * 0.5, &strip.coefficients(), &mut buses);
    buses
}

/// Checks the fold to stereo, the coefficients of a group, its summing outputs and `own_out`.
#[test]
fn sub_groups_fold_and_route() {
    // 5.1: L R C LFE (Low-Frequency Effects) Ls Rs → left = L + C/√2 + Ls/√2, no LFE.
    let surround = vec![vec![1.0], vec![0.0], vec![1.0], vec![9.0], vec![1.0], vec![0.0]];
    let (left, right) = fold(&surround, 1);
    let root_half = std::f64::consts::FRAC_1_SQRT_2;
    assert!((left[0] - (1.0 + 2.0 * root_half)).abs() < 1e-12 && (right[0] - root_half).abs() < 1e-12);
    // Mono goes to both sides.
    let (left, right) = fold(&[vec![0.5]], 1);
    assert_eq!((left[0], right[0]), (0.5, 0.5));
    // A group goes onto the masters at its level, without pan. Its auxiliary takes its mono sum.
    let mut group = Group::new();
    group.auxiliary_sends[1] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
    let coefficients = group.coefficients();
    assert_eq!((coefficients[0], coefficients[1]), (1.0, 1.0));
    assert_eq!(coefficients[FIRST_AUXILIARY_COEFFICIENT + 1], 1.0);
    assert!(coefficients[2..FIRST_AUXILIARY_COEFFICIENT].iter().all(|coefficient| *coefficient == 0.0), "never onto the subs");
    group.on = false;
    assert!(group.coefficients().iter().all(|coefficient| *coefficient == 0.0), "OFF: nothing post");
    // Its auxiliary makes the summing output of the auxiliary.
    let wanted = summing_outputs_wanted(&[], &[Group::new()]);
    assert!(wanted.iter().all(|output| !output), "nothing sent yet");
    let mut second_group = Group::new();
    second_group.flow = "x".into();
    second_group.auxiliary_sends[3] = AuxiliarySend { level_decibels: -6.0, before_fader: true, on: true, pan: None, rear: 0.0 };
    assert!(summing_outputs_wanted(&[], &[second_group])[SUBS + 3]);
    assert!(own_out("wbs-faders-master") && own_out("wbs-faders-a2") && own_out("wbs-faders-sub") && own_out("wbs-faders-s3") && !own_out("wbs-place-mix"));
}

/// Checks the constant-power pan law, the limits of the fader, and that CHANNEL ON off mutes after the fader.
#[test]
fn the_pan_law() {
    let (left, right) = pan_law(0.0);
    assert!((20.0 * left.log10() + 3.0103).abs() < 1e-3 && (left - right).abs() < 1e-12, "−3 dB each at the centre");
    let (left, right) = pan_law(-1.0);
    assert!((left - 1.0).abs() < 1e-12 && right.abs() < 1e-12, "hard left");
    let (left, right) = pan_law(1.0);
    assert!(left.abs() < 1e-12 && (right - 1.0).abs() < 1e-12, "hard right");
    for pan in [-0.7, -0.2, 0.3, 0.9] {
        let (left, right) = pan_law(pan);
        assert!((left * left + right * right - 1.0).abs() < 1e-12, "constant power");
    }
    assert_eq!(fader_gain(-80.0), 0.0, "the fader's bottom is off");
    assert_eq!(fader_gain(0.0), 1.0, "0 dB is unity, the −15 mark");
    assert!((20.0 * fader_gain(15.0).log10() - 15.0).abs() < 1e-9, "15 dB in hand at the top");
    assert_eq!(fader_gain(40.0), fader_gain(15.0), "no more than +15 dB");
    // CHANNEL ON off: nothing after the fader.
    let mut strip = Strip::new();
    strip.on = false;
    assert!(strip.coefficients()[..8].iter().all(|coefficient| *coefficient == 0.0));
}

/// Checks the SUB pairs (odd = left share, even = right share) and the master assigns M1 and M2.
#[test]
fn sub_pairing() {
    let mut strip = Strip::new();
    strip.master_1 = false;
    strip.master_2 = false;
    strip.subs = [true, true, false, true, true, false, false, true];
    strip.pan = -1.0; // hard left: only the odd subs
    let buses = run(&strip, 1.0, 1.0);
    assert_eq!(buses[0][0][0] + buses[0][1][0], 0.0, "not on the master");
    assert!((buses[1][0][0] - 1.0).abs() < 1e-12, "SUB 1 = the left share");
    assert!(buses[1][1][0].abs() < 1e-12, "SUB 2 = the right share (none)");
    assert!(buses[1][3][0].abs() < 1e-12 && (buses[1][4][0] - 1.0).abs() < 1e-12, "SUB 4 right (none), SUB 5 left");
    assert_eq!(buses[1][2][0], 0.0, "SUB 3 not assigned");
    assert!(buses[1][7][0].abs() < 1e-12, "SUB 8 = the right share (none)");
    assert_eq!(buses[1].len(), 8, "eight subs");
    // A stereo strip at the centre: left into the odd subs, right into the even subs.
    strip.pan = 0.0;
    let buses = run(&strip, 1.0, 0.5);
    let root_half = std::f64::consts::FRAC_1_SQRT_2;
    assert!((buses[1][0][0] - root_half).abs() < 1e-12 && (buses[1][1][0] - 0.5 * root_half).abs() < 1e-12);
    // The master: M1 left, M2 right.
    strip.master_1 = true;
    let buses = run(&strip, 1.0, 0.5);
    assert!((buses[0][0][0] - root_half).abs() < 1e-12 && buses[0][1][0] == 0.0, "M2 off: nothing on the right");
}

/// Checks the AUXILIARY sends before and after the fader, their ON keys, and that CHANNEL ON mutes a PRE-FADER send.
#[test]
fn auxiliary_sends_before_and_after_the_fader() {
    let mut strip = Strip::new();
    strip.auxiliary_sends[0] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
    strip.auxiliary_sends[1] = AuxiliarySend { level_decibels: 0.0, before_fader: true, on: true, pan: None, rear: 0.0 };
    strip.level_decibels = -6.0;
    let buses = run(&strip, 1.0, 0.0); // a stereo strip's mono sum: (1 + 0) / 2
    let fader = fader_gain(-6.0);
    assert!((buses[2][0][0] - 0.5 * fader).abs() < 1e-12, "post: after the fader");
    assert!((buses[2][1][0] - 0.5).abs() < 1e-12, "pre: before the fader");
    assert_eq!(buses[2][2][0], 0.0, "AUX 3 at its bottom is off");
    strip.level_decibels = FADER_RANGE[0];
    let buses = run(&strip, 1.0, 1.0);
    assert_eq!(buses[2][0][0], 0.0, "post with the fader down");
    assert!((buses[2][1][0] - 1.0).abs() < 1e-12, "pre still sends");
    strip.auxiliary_sends[1].on = false;
    assert_eq!(run(&strip, 1.0, 1.0)[2][1][0], 0.0, "an aux's ON off: silent");
    strip.auxiliary_sends[1].on = true;
    strip.on = false;
    assert_eq!(run(&strip, 1.0, 1.0)[2][1][0], 0.0, "CH ON off mutes the pre send too");
}

/// Checks SOLO in place: only the soloed strips on MASTER and SUB, and the AUXILIARY sends stay.
#[test]
fn solo_in_place() {
    let mut first = Strip::new();
    let mut second = Strip::new();
    first.auxiliary_sends[0] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
    second.auxiliary_sends[0] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
    second.subs[0] = true;
    let mix = |first: &Strip, second: &Strip| {
        let any_solo = first.solo || second.solo;
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|bus_index| vec![vec![0.0; 1]; OUTPUTS[bus_index].2]);
        apply(&[1.0], &[1.0], &[first.coefficients_with(any_solo)], &mut buses);
        add_mono_sends(1.0, &first.coefficients_with(any_solo), &mut buses);
        apply(&[0.5], &[0.5], &[second.coefficients_with(any_solo)], &mut buses);
        add_mono_sends(0.5, &second.coefficients_with(any_solo), &mut buses);
        buses
    };
    let root_half = std::f64::consts::FRAC_1_SQRT_2;
    let both = mix(&first, &second);
    assert!((both[0][0][0] - 1.5 * root_half).abs() < 1e-12, "both on the master");
    first.solo = true;
    let soloed = mix(&first, &second);
    assert!((soloed[0][0][0] - root_half).abs() < 1e-12 && (soloed[0][1][0] - root_half).abs() < 1e-12, "only the soloed one on the master");
    assert_eq!(soloed[1][0][0], 0.0, "the other muted on its SUB too");
    assert!((soloed[2][0][0] - 1.5).abs() < 1e-12, "AUX untouched by solo");
    second.solo_safe = true;
    let safe = mix(&first, &second);
    assert!((safe[0][0][0] - 1.5 * root_half).abs() < 1e-12 && (safe[1][0][0] - 0.5 * root_half).abs() < 1e-12, "a solo safe strip is not muted");
    (first.solo, second.solo_safe) = (false, false);
    let back = mix(&first, &second);
    assert!((back[0][0][0] - 1.5 * root_half).abs() < 1e-12 && (back[1][0][0] - 0.5 * root_half).abs() < 1e-12, "un-solo: both again");
}

/// Checks that an older faders.json loads: six subs, auxes without ON, the default inserts.
#[test]
fn older_files_load() {
    let saved = serde_json::json!({"channels": [{"flow": "x", "subs": [true, false, false, false, false, true], "aux": [{"level_db": -6.0, "pre": true}]}]});
    let mut strips = vec![Strip::new(), Strip::new()];
    load_into(&saved, &mut strips);
    assert_eq!(strips[0].subs, [true, false, false, false, false, true, false, false], "six subs padded with off");
    assert!(strips[0].auxiliary_sends[0].on && strips[0].auxiliary_sends[0].before_fader && strips[0].auxiliary_sends[0].level_decibels == -6.0, "an aux without ON is on");
    assert_eq!(strips[1].flow, "", "a strip the file does not have stays new");
    assert!(strips[0].sensitivity_decibels == 0.0 && strips[0].inserts == [true, false], "an older file: SENS 0, EQ in, COMPRESSOR out");
    assert_eq!(strips[1].inserts, [true, false], "a new strip: EQ in");
    let saved = serde_json::json!({"channels": [{"flow": "x", "filt": false, "comp": true}]});
    load_into(&saved, &mut strips);
    assert_eq!(strips[0].inserts, [false, true], "a saved switch is kept");
}

/// Checks that an older file gives both group inserts in, and that saved switches stay.
#[test]
fn older_files_load_group_inserts() {
    // A file from before the sub-groups had inserts: both inserts are in, as for a new group.
    let saved = serde_json::json!({"groups": [{"flow": "", "level_db": -3.0, "on": true, "m1": true, "m2": false}]});
    let mut groups = vec![Group::new(), Group::new()];
    load_groups(&saved, &mut groups);
    assert_eq!(groups[0].inserts, [true, true], "older file: EQ and COMPRESSOR in");
    assert!(groups[0].level_decibels == -3.0 && !groups[0].master_2);
    assert_eq!(groups[1].inserts, [true, true], "a new group: both in");
    let saved = serde_json::json!({"groups": [{"filt": false, "comp": false}, {"filt": true, "comp": false}]});
    load_groups(&saved, &mut groups);
    assert_eq!((groups[0].inserts, groups[1].inserts), ([false, false], [true, false]), "saved switches kept");
}

/// Checks the insert modules of each strip and group, the send names, the order and the SENSITIVITY limits.
#[test]
fn the_inserts() {
    assert_eq!(insert_module(0, 0), "M462B.11", "CH 1");
    assert_eq!(insert_module(7, 0), "M462B.18", "CH 8");
    assert_eq!(insert_module(8, 0), "M462A.11", "CH 9");
    assert_eq!(insert_module(15, 0), "M462A.18", "CH 16");
    assert_eq!(insert_module(16, 0), "M462.11", "CH 17");
    assert_eq!(insert_module(23, 0), "M462.18", "CH 24");
    assert_eq!(insert_module(0, 1), "M466");
    assert_eq!(insert_module(3, 1), "M466.4");
    assert_eq!(insert_module(9, 1), "M466.10");
    assert_eq!(insert_module(24, 0), "M462B.51", "CH 25");
    assert_eq!(insert_module(47, 0), "M462.58", "CH 48");
    assert_eq!(insert_module(24, 1), "M466.51", "CH 25");
    assert_eq!(insert_module(47, 1), "M466.74", "CH 48");
    assert_eq!(insert_module(48, 0), "M462B.149", "CH 49");
    assert_eq!(insert_module(56, 0), "M462A.157", "CH 57");
    assert_eq!(insert_module(64, 0), "M462.165", "CH 65");
    assert_eq!(insert_module(127, 0), "M462B.228", "CH 128");
    assert_eq!(insert_module(48, 1), "M466.149", "CH 49");
    assert_eq!(insert_module(127, 1), "M466.228", "CH 128");
    // No strip uses the copies of the sub-groups (.31 … .38) or of the INTERCOM (.41 … .48).
    let copy_number = |id: String| id.rsplit_once('.').map(|(_, number)| number.parse::<usize>().unwrap()).unwrap_or(1);
    assert!((0..STRIPS).flat_map(|strip_index| [insert_module(strip_index, 0), insert_module(strip_index, 1)]).all(|id| !(31..=48).contains(&copy_number(id))));
    assert_eq!(rack_out("M406B.2"), "wbs-rack-m406b-2");
    assert_eq!(send_flow(0, 0), "wbs-faders-filt-1");
    assert_eq!(send_flow(9, 1), "wbs-faders-comp-10");
    // The order: SENS, EQUALISER, COMPRESSOR, fader.
    assert_eq!(after_inserts(0, "in", [false, false]), "in", "straight");
    assert_eq!(after_inserts(0, "in", [true, false]), "wbs-rack-m462b-11");
    assert_eq!(after_inserts(0, "in", [false, true]), "wbs-rack-m466");
    assert_eq!(after_inserts(0, "in", [true, true]), "wbs-rack-m466", "the compressor last");
    assert_eq!(insert_feed(0, "in", [true, true], 1), "wbs-rack-m462b-11", "the comp's send carries the EQ's output");
    assert_eq!(insert_feed(0, "in", [false, true], 1), "in");
    assert_eq!(insert_feed(0, "in", [true, true], 0), "in", "the EQ is fed the input");
    // The modules of the sub-groups.
    assert_eq!((group_insert_module(0, 0), group_insert_module(7, 0)), ("M462B.31".to_string(), "M462B.38".to_string()));
    assert_eq!((group_insert_module(0, 1), group_insert_module(7, 1)), ("M466.31".to_string(), "M466.38".to_string()));
    assert_eq!((group_send_flow(0, 0), group_send_flow(7, 1)), ("wbs-faders-gfilt-1".to_string(), "wbs-faders-gcomp-8".to_string()));
    assert_eq!(Slot::Group(2).label(&Rack::new(), 0), "M473 SUB-GROUP 3 EQ SEND");
    assert_eq!(Slot::Group(0).channels(&Rack::new()), 2, "a group's send is its folded stereo");
    assert!(own_out("wbs-faders-gfilt-1") && own_out("wbs-faders-gcomp-8") && own_out("wbs-faders-filt-24") && !own_out("wbs-faders-gfilt-9"), "the sends are the rack's own");
    // Each id is a valid rack id (MODEL or MODEL.n, n 2 … 999: apps/racks valid_id).
    for id in (0..STRIPS).flat_map(|strip_index| [insert_module(strip_index, 0), insert_module(strip_index, 1)]).chain((0..GROUPS).flat_map(|group_index| [group_insert_module(group_index, 0), group_insert_module(group_index, 1)])) {
        if let Some((_, number)) = id.split_once('.') {
            assert!((2..=999).contains(&number.parse::<u32>().unwrap()), "{id}");
        }
    }
    let all: std::collections::HashSet<String> = (0..STRIPS).flat_map(|strip_index| [insert_module(strip_index, 0), insert_module(strip_index, 1)]).chain((0..GROUPS).flat_map(|group_index| [group_insert_module(group_index, 0), group_insert_module(group_index, 1)])).collect();
    assert_eq!(all.len(), (STRIPS + GROUPS) * 2, "no module wired twice");
    assert!((20.0 * sensitivity_to_gain(6.0).log10() - 6.0).abs() < 1e-9);
    assert!((20.0 * sensitivity_to_gain(40.0).log10() - 20.0).abs() < 1e-9, "no more than +20");
    assert!((20.0 * sensitivity_to_gain(-40.0).log10() + 20.0).abs() < 1e-9, "no less than −20");
}

/// Checks the INSERT point sends, returns, labels and widths, and their load from a file.
#[test]
fn the_insert_points() {
    // Strips: the send has the width of the strip, and comes back from "INS CH n" of the ROUTER.
    assert_eq!(Slot::Strip(0).send(2), "wbs-faders-ins-1");
    assert_eq!(Slot::Strip(23).return_flow(2), "wbs-router-ins-ch-24");
    assert_eq!(Slot::Strip(2).label(&Rack::new(), 2), "M470F CH 3 INSERT SEND");
    assert_eq!(Slot::Strip(0).channels(&Rack::new()), 1);
    // Groups: 2 channels, back from "INS SG n".
    assert_eq!(Slot::Group(0).send(2), "wbs-faders-gins-1");
    assert_eq!(Slot::Group(7).return_flow(2), "wbs-router-ins-sg-8");
    assert_eq!(Slot::Group(4).label(&Rack::new(), 2), "M473 SUB-GROUP 5 INSERT SEND");
    // The EQUALISER and COMPRESSOR returns are the outputs of the modules.
    assert_eq!(Slot::Group(0).return_flow(0), "wbs-rack-m462b-31");
    assert_eq!(Slot::Strip(8).return_flow(0), "wbs-rack-m462a-11");
    assert!(own_out("wbs-faders-ins-24") && own_out("wbs-faders-gins-8") && !own_out("wbs-router-ins-ch-1"), "the sends are the rack's own");
    // Out at the start. An older file: out. A saved switch stays.
    assert!(!Strip::new().point && !Group::new().point);
    let saved = serde_json::json!({"channels": [{"flow": "x"}, {"ins": true}], "groups": [{"flow": ""}, {"ins": true}]});
    let mut strips = vec![Strip::new(), Strip::new()];
    let mut groups = vec![Group::new(), Group::new()];
    load_into(&saved, &mut strips);
    load_groups(&saved, &mut groups);
    assert!(!strips[0].point && strips[1].point && !groups[0].point && groups[1].point);
}

/// Checks the defaults of a new strip, and that each channel is mono.
#[test]
fn the_defaults() {
    let strip = Strip::new();
    assert!(strip.on && !strip.solo && strip.master_1 && strip.master_2 && strip.subs.iter().all(|sub| !sub) && strip.level_decibels == 0.0 && strip.pan == 0.0);
    assert!(strip.auxiliary_sends.iter().all(|send| send.level_decibels == -60.0 && !send.before_fader && send.on));
    assert!(Rack::new().strips.iter().all(|strip| !strip.stereo), "every channel starts mono");
}

/// Checks that a summing output exists only while a strip sends to it.
#[test]
fn summing_outputs_only_while_routed() {
    let mut strips: Vec<Strip> = (0..3).map(|_| Strip::new()).collect();
    assert!(summing_outputs_wanted(&strips, &[]).iter().all(|wanted| !wanted), "nothing routed, no summing outputs");
    strips[1].subs[2] = true;
    strips[2].auxiliary_sends[1].level_decibels = -10.0;
    let wanted = summing_outputs_wanted(&strips, &[]);
    assert!(wanted[2] && !wanted[0] && !wanted[1], "SUB 3 only");
    assert!(wanted[SUBS + 1] && !wanted[SUBS], "AUX 2 only (its level above off)");
    strips[2].auxiliary_sends[1].on = false;
    assert!(!summing_outputs_wanted(&strips, &[])[SUBS + 1], "AUX 2 off: no output");
    assert_eq!(summing_output(2).0, "wbs-faders-s3");
    assert_eq!(summing_output(SUBS + 1), ("wbs-faders-a2".to_string(), "FADERS AUX 2".to_string()));
}

/// Adds one sample into the mono fold of each auxiliary at its send gain. Why: the tests check the send gains.
fn add_mono_sends(sample: f64, coefficients: &[f64; COEFFICIENT_COUNT], buses: &mut [Vec<Vec<f64>>; 3]) {
    for (bus, gain) in buses[2].iter_mut().zip(&coefficients[FIRST_AUXILIARY_COEFFICIENT..]) {
        bus[0] += sample * gain;
    }
}
