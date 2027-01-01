// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of on_air.rs: one for each link that can break the path, the edge that must not chatter, and the changes
//! that go to the tallies.

use super::*;
use crate::{GroupControlAmplifier, Rack};

/// Gives a rack with a source on channel 1, at the defaults: CHANNEL ON, fader at unity, MASTER 1 and 2.
fn rack_with_source() -> Rack {
    let mut state = Rack::new();
    state.solo_in_place = false;
    state.strips[0].flow = "wbs-test-microphone".into();
    update(&mut state);
    state
}

/// Applies `change` to the rack, works out what is on air, and gives if channel 1 is.
fn channel_one(state: &mut Rack, change: impl FnOnce(&mut Rack)) -> bool {
    change(state);
    update(state);
    state.on_air.strips[0]
}

#[test]
fn a_channel_with_a_source_on_and_up_and_on_a_master_is_on_air() {
    let state = rack_with_source();
    assert!(state.on_air.strips[0]);
    assert!(state.on_air.any);
    assert!(!state.on_air.strips[1], "a channel with no source is not on air");
    assert_eq!(state.on_air.groups, [false; GROUPS]);
    let empty = {
        let mut empty = Rack::new();
        update(&mut empty);
        empty
    };
    assert!(!empty.on_air.any, "a console with no source is not on air");
}

#[test]
fn the_source_breaks_the_path() {
    let mut state = rack_with_source();
    assert!(!channel_one(&mut state, |rack| rack.strips[0].flow.clear()));
    assert!(channel_one(&mut state, |rack| rack.strips[0].flow = "wbs-test-microphone".into()));
}

#[test]
fn channel_on_breaks_the_path() {
    let mut state = rack_with_source();
    assert!(!channel_one(&mut state, |rack| rack.strips[0].on = false));
    assert!(channel_one(&mut state, |rack| rack.strips[0].on = true));
}

#[test]
fn the_fader_breaks_the_path() {
    let mut state = rack_with_source();
    assert!(!channel_one(&mut state, |rack| rack.strips[0].level_decibels = -80.0));
    assert!(channel_one(&mut state, |rack| rack.strips[0].level_decibels = -20.0));
}

#[test]
fn the_master_assigns_break_the_path() {
    let mut state = rack_with_source();
    assert!(channel_one(&mut state, |rack| rack.strips[0].master_1 = false), "MASTER 2 alone is on air");
    assert!(!channel_one(&mut state, |rack| rack.strips[0].master_2 = false));
    assert!(channel_one(&mut state, |rack| rack.strips[0].master_1 = true));
}

#[test]
fn pan_hard_to_the_side_that_is_not_assigned_breaks_the_path() {
    let mut state = rack_with_source();
    // Only MASTER 1 (left), and PAN hard right: nothing of the channel reaches a master.
    assert!(!channel_one(&mut state, |rack| {
        rack.strips[0].master_2 = false;
        rack.strips[0].pan = 1.0;
    }));
    assert!(channel_one(&mut state, |rack| rack.strips[0].pan = -1.0));
}

#[test]
fn a_sub_group_carries_the_channel_and_each_of_its_links_breaks_the_path() {
    let mut state = rack_with_source();
    // Off both masters, on SUB 1 (the left share): the sub-group takes it to MASTER.
    assert!(channel_one(&mut state, |rack| {
        rack.strips[0].master_1 = false;
        rack.strips[0].master_2 = false;
        rack.strips[0].subs[0] = true;
    }));
    assert!(state.on_air.groups[0], "the sub-group is on air with the channel");
    assert!(!state.on_air.groups[1]);
    assert!(!channel_one(&mut state, |rack| rack.groups[0].on = false), "sub-group ON");
    assert!(!state.on_air.groups[0]);
    assert!(channel_one(&mut state, |rack| rack.groups[0].on = true));
    assert!(!channel_one(&mut state, |rack| rack.groups[0].level_decibels = -80.0), "the level of the sub-group");
    assert!(channel_one(&mut state, |rack| rack.groups[0].level_decibels = 0.0));
    assert!(!channel_one(&mut state, |rack| {
        rack.groups[0].master_1 = false;
        rack.groups[0].master_2 = false;
    }), "the master assigns of the sub-group");
    assert!(channel_one(&mut state, |rack| rack.groups[0].master_2 = true));
    assert!(!channel_one(&mut state, |rack| rack.strips[0].subs[0] = false), "the SUB assign of the channel");
    assert!(!state.on_air.groups[0], "a sub-group with nothing on its SUB is not on air");
    assert!(!state.on_air.any);
}

#[test]
fn a_sub_group_with_a_flow_of_its_own_is_on_air_alone() {
    let mut state = Rack::new();
    state.groups[2].flow = "wbs-test-return".into();
    update(&mut state);
    assert!(state.on_air.groups[2]);
    assert!(state.on_air.any);
    state.groups[2].on = false;
    update(&mut state);
    assert!(!state.on_air.any);
}

#[test]
fn the_group_control_amplifier_breaks_the_path() {
    let mut state = rack_with_source();
    assert!(channel_one(&mut state, |rack| rack.strips[0].group_control_amplifier = 3), "a GCA at unity changes nothing");
    assert!(!channel_one(&mut state, |rack| rack.group_control_amplifiers[2] = GroupControlAmplifier { level_decibels: 0.0, on: false }), "GCA ON");
    assert!(!channel_one(&mut state, |rack| rack.group_control_amplifiers[2] = GroupControlAmplifier { level_decibels: -80.0, on: true }), "the level of the GCA");
    assert!(channel_one(&mut state, |rack| rack.group_control_amplifiers[2] = GroupControlAmplifier { level_decibels: -10.0, on: true }));
    assert!(channel_one(&mut state, |rack| rack.group_control_amplifiers[0].on = false), "another GCA changes nothing");
}

#[test]
fn solo_in_place_on_another_channel_breaks_the_path_and_a_listen_solo_does_not() {
    let mut state = rack_with_source();
    state.strips[1].flow = "wbs-test-guest".into();
    // SOLO that only feeds the monitor leaves the programme as it is.
    assert!(channel_one(&mut state, |rack| {
        rack.solo_in_place = false;
        rack.strips[1].solo = true;
    }));
    assert!(!channel_one(&mut state, |rack| rack.solo_in_place = true), "solo in place mutes the channels that are not soloed");
    assert!(state.on_air.strips[1]);
    assert!(channel_one(&mut state, |rack| rack.strips[0].solo_safe = true), "SOLO SAFE keeps the channel on air");
    // PFL and AFL never change what is on air.
    assert!(channel_one(&mut state, |rack| {
        rack.strips[1].before_fader_listen = true;
        rack.strips[1].after_fader_listen = true;
    }));
}

#[test]
fn an_auxiliary_send_alone_is_not_on_air() {
    let mut state = rack_with_source();
    assert!(!channel_one(&mut state, |rack| {
        rack.strips[0].master_1 = false;
        rack.strips[0].master_2 = false;
        rack.strips[0].auxiliary_sends[0].level_decibels = 0.0;
        rack.strips[0].auxiliary_sends[0].before_fader = true;
    }));
}

#[test]
fn it_opens_at_minus_75_and_closes_under_minus_78_and_stays_between() {
    assert!(!gain_stays_open(false, 0.0));
    assert!(!gain_stays_open(true, 0.0));
    let gain = |decibels: f64| 10f64.powf(decibels / 20.0);
    assert!(gain_stays_open(false, gain(-74.9)) && !gain_stays_open(false, gain(-75.1)));
    assert!(gain_stays_open(true, gain(-77.9)) && !gain_stays_open(true, gain(-78.1)));
    assert!(!gain_stays_open(false, gain(-76.5)), "closed stays closed between the two");
    assert!(gain_stays_open(true, gain(-76.5)), "open stays open between the two");
}

#[test]
fn a_fader_at_its_bottom_edge_does_not_make_the_tally_chatter() {
    // PAN hard left on MASTER 1, so that the gain of the path is the gain of the fader.
    let mut state = rack_with_source();
    state.strips[0].pan = -1.0;
    let mut changes = update(&mut state).len();
    state.strips[0].level_decibels = -80.0;
    changes += update(&mut state).len();
    assert!(!state.on_air.strips[0]);
    let before = changes;
    // 100 moves between off (-80.0) and the first step above it.
    for step in 0..100 {
        state.strips[0].level_decibels = if step % 2 == 0 { -79.9 } else { -80.0 };
        changes += update(&mut state).len();
    }
    assert_eq!(changes, before, "the tally moved while the fader rested at its bottom");
    // A path that moves between -76 and -77 decibels: closed stays closed, open stays open.
    for (start, open) in [(-80.0, false), (-60.0, true)] {
        state.strips[0].level_decibels = start;
        update(&mut state);
        for step in 0..100 {
            state.strips[0].level_decibels = if step % 2 == 0 { -76.0 } else { -77.0 };
            assert!(update(&mut state).is_empty(), "the tally moved between -76 and -77 decibels");
            assert_eq!(state.on_air.strips[0], open);
        }
    }
}

#[test]
fn a_quick_on_off_on_gives_exactly_those_changes_with_the_console_tally() {
    let mut state = Rack::new();
    assert!(update(&mut state).is_empty(), "nothing is on air, and nothing changed");
    state.strips[4].flow = "wbs-test-microphone".into();
    let on = update(&mut state);
    let said = |changes: &[Change]| changes.iter().map(|change| (change.path.clone(), change.on_air)).collect::<Vec<_>>();
    assert_eq!(said(&on), [("faders/5/on_air".to_string(), true), ("faders/on_air".to_string(), true)]);
    assert_eq!(on[0].label, "FADERS 5 · ON AIR");
    state.strips[4].on = false;
    assert_eq!(said(&update(&mut state)), [("faders/5/on_air".to_string(), false), ("faders/on_air".to_string(), false)]);
    state.strips[4].on = true;
    assert_eq!(said(&update(&mut state)), [("faders/5/on_air".to_string(), true), ("faders/on_air".to_string(), true)]);
    assert!(update(&mut state).is_empty(), "the same state again is no change");
    // The reply of GET /api/faders says the same.
    let reply = serde_json::to_value(crate::reply(&state)).unwrap();
    assert_eq!((reply["channels"][4]["on_air"].clone(), reply["channels"][0]["on_air"].clone(), reply["on_air"].clone()), (true.into(), false.into(), true.into()));
    assert_eq!(group_tally(2), ("faders/group/2/on_air".to_string(), "M473 SUB 2 · ON AIR".to_string()));
}

#[test]
fn every_tally_is_given_when_the_rack_starts() {
    // A POST came before the thread of the tallies was there: its change was worked out, and nobody heard it.
    let mut state = rack_with_source();
    assert!(update(&mut state).is_empty());
    let given = all(&state.on_air);
    assert_eq!(given.len(), state.strips.len() + GROUPS + 1, "each strip, each sub-group and the console");
    assert_eq!((given[0].path.as_str(), given[0].on_air, given[1].on_air), ("faders/1/on_air", true, false));
    assert_eq!((given[state.strips.len()].path.as_str(), given[state.strips.len()].on_air), ("faders/group/1/on_air", false));
    let console = given.last().unwrap();
    assert_eq!((console.path.as_str(), console.label.as_str(), console.on_air), ("faders/on_air", "FADERS · ANY ON AIR", true));
}

#[test]
fn the_thread_sets_each_tally_in_the_order_of_the_changes() {
    static SEEN: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());
    // Another test of this process can change the rack meanwhile: only the paths of this test are kept.
    fn keep(path: &str, _label: &str, on_air: bool) {
        if path.starts_with("thread-test/") {
            SEEN.lock().unwrap().push((path.to_string(), on_air));
        }
    }
    start_tallies(keep);
    let change = |path: &str, on_air: bool| Change { path: path.into(), label: String::new(), on_air };
    tell(vec![change("thread-test/1/on_air", true), change("thread-test/on_air", true)]);
    tell(Vec::new());
    tell(vec![change("thread-test/1/on_air", false)]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while SEEN.lock().unwrap().len() < 3 && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(*SEEN.lock().unwrap(), [("thread-test/1/on_air".to_string(), true), ("thread-test/on_air".to_string(), true), ("thread-test/1/on_air".to_string(), false)]);
}

/// Checks the two levels, and that a fader between them stays as it was.
#[test]
fn a_fader_between_the_levels_stays_as_it_was() {
    assert!(stays_open(false, 0.0) && stays_open(false, OPEN_DECIBELS));
    assert!(!stays_open(true, -80.0) && !stays_open(true, -78.1));
    assert!(stays_open(true, -76.0) && !stays_open(false, -76.0));
    assert!(stays_open(true, CLOSE_DECIBELS), "at the closing level it is not yet below it");
    assert!(!stays_open(true, f64::NEG_INFINITY), "no gain at all is closed");
}
