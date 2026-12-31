// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the track busses (tracks.rs): the gains, the mix, the body and the save.

use super::*;
use crate::store::{load_into, saved};
use crate::{AUXILIARIES, AUXILIARY_MASTER_START};

/// Checks the gains: direct at the level of the fader, PAN TO TRACK with the pan law, odd left and even right.
#[test]
fn assigns_and_pan_to_track() {
    let mut send = TrackSend::default();
    send.assigned.put(0, true);
    send.assigned.put(31, true);
    let direct = send.targets(0.5, -1.0);
    assert_eq!((direct[0], direct[1], direct[31]), (0.5, 0.0, 0.5));
    send.pan = true;
    let panned = send.targets(1.0, -1.0);
    assert!((panned[0] - 1.0).abs() < 1e-12 && panned[31].abs() < 1e-12, "hard left: the odd track only");
    assert_eq!(send.assigned.numbers(), [1, 32]);
}

/// Checks the mix: a stereo source without pan gives left to the odd and right to the even track, and CUT silences.
#[test]
fn a_stereo_strip_and_the_cut() {
    let mut send = TrackSend::default();
    send.assigned.put(2, true);
    send.assigned.put(3, true);
    let mut busses = TrackBusses::new();
    busses.clear(4);
    let signal = vec![vec![0.25; 4], vec![0.5; 4]];
    busses.add_strip(&signal, &mut send, 1.0, 0.0, 1.0);
    assert_eq!((busses.channels()[2][3], busses.channels()[3][3], busses.channels()[0][3]), (0.25, 0.5, 0.0));
    let mut desk = TrackDesk::new();
    desk.masters[2].on = false;
    busses.apply_masters(&mut desk, 1.0);
    assert_eq!((busses.channels()[2][3], busses.channels()[3][3]), (0.0, 0.5));
}

/// Checks that a rack without tracks saves what it saved before, and that the track keys read back the same.
#[test]
fn saved_and_older_files() {
    let strips = vec![Strip::new(); 2];
    let masters = [AUXILIARY_MASTER_START; AUXILIARIES];
    let mut settings = saved(&strips, &[], &masters);
    save_into(&mut settings, &TrackDesk::new());
    assert_eq!(settings, json!({"channels": [], "aux_masters": [], "groups": []}), "as before the tracks");
    let (mut changed, mut desk) = (strips.clone(), TrackDesk::new());
    changed[1].tracks.assigned.put(6, true);
    changed[1].tracks.pan = true;
    desk.masters[6].level_decibels = -12.0;
    desk.feeds[0].flow = "wbs-test".into();
    desk.feeds[0].assigned.put(0, true);
    let mut settings = saved(&changed, &[], &masters);
    save_into(&mut settings, &desk);
    let (mut loaded, mut loaded_desk) = (strips.clone(), TrackDesk::new());
    load_into(&settings, &mut loaded);
    load(&settings, &mut loaded_desk);
    assert_eq!((loaded[1].tracks.assigned.numbers(), loaded[1].tracks.pan), (vec![7], true));
    assert_eq!((loaded_desk.masters[6].level_decibels, loaded_desk.feeds[0].assigned.numbers()), (-12.0, vec![1]));
    // an older file has no track keys
    let mut old = vec![Strip::new()];
    load_into(&json!({"channels": [{"flow": "a"}]}), &mut old);
    assert_eq!(old[0].tracks.assigned, TrackSet::default());
}

/// Checks that the track outputs are refused as sources.
#[test]
fn own_outputs() {
    assert!(crate::own_out(TRACK_FLOW) && crate::own_out("wbs-faders-t32") && !crate::own_out("wbs-faders-t33"));
}
