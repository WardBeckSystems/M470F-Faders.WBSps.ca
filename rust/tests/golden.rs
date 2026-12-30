// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Golden files of the FADERS mix: fixed strip and sub-group settings, test signals in, the buses compared to the
//! ones stored in `tests/golden/<case>.json` (XTM (Ward-Beck XTM console) #24, "Test depth"). The measures and tolerances are wbs-golden's.
//!
//! What runs is the mix of the worker at rest (the ramps settled): SENSITIVITY (`sens_gain`), the coefficients of a
//! strip or a group (`Strip::coefficients`, `Group::coefficients`), the fold to stereo (`fold`) and the sum onto the buses
//! (`apply`). The inserts are out (they are the modules' own golden files, in Plugin-Core).
//!
//! The cases:
//! - `pan-left`, `pan-centre`, `pan-right`: one strip on MASTER, panned;
//! - `subs`: a strip at +6 decibels SENSITIVITY, −6 decibels on the fader, half right, on SUB 1 and SUB 2 and not on MASTER;
//! - `aux-pre-post`: a strip at −10 decibels on the fader, auxiliary 1 PRE at −6 decibels, auxiliary 2 POST at 0 decibels;
//! - `group-fold-5.1`: a sub-group fed a 5.1 flow (each channel lower than the one before), folded to stereo, at −3 decibels.
//!
//! A meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test golden`, then commit the files.

use serde_json::{json, Value};
use std::path::PathBuf;
use wbs_faders::{apply, fold, sensitivity_to_gain, AuxiliarySend, Group, Strip, SUBS};
use wbs_golden::{check, differs, impulse, impulse_report, in_blocks, staircase, steps_report};

/// The gains of the six channels of the 5.1 flow of `group-fold-5.1` (L R C LFE (Low-Frequency Effects) Ls Rs).
const SURROUND: [f64; 6] = [1.0, 0.8, 0.6, 0.4, 0.3, 0.2];

/// What one case feeds: a strip, or a sub-group with a 5.1 flow.
enum Feed {
    Strip(Box<Strip>),
    Group(Box<Group>),
}

/// Gives the setup of each case and the bus channels it measures. Why: one list for the files and the checks.
fn cases() -> Vec<(&'static str, Feed, Vec<&'static str>)> {
    let strip = |change: &dyn Fn(&mut Strip)| {
        let mut strip = Strip::new();
        change(&mut strip);
        Feed::Strip(Box::new(strip))
    };
    let left_right = vec!["L", "R"];
    vec![
        ("pan-left", strip(&|strip| strip.pan = -1.0), left_right.clone()),
        ("pan-centre", strip(&|_| {}), left_right.clone()),
        ("pan-right", strip(&|strip| strip.pan = 1.0), left_right.clone()),
        (
            "subs",
            strip(&|strip| {
                strip.sensitivity_decibels = 6.0;
                strip.level_decibels = -6.0;
                strip.pan = 0.5;
                strip.master_1 = false;
                strip.master_2 = false;
                strip.subs[0] = true;
                strip.subs[1] = true;
            }),
            vec!["L", "R", "SUB 1", "SUB 2"],
        ),
        (
            "aux-pre-post",
            strip(&|strip| {
                strip.level_decibels = -10.0;
                strip.auxiliary_sends[0] = AuxiliarySend { level_decibels: -6.0, before_fader: true, on: true, pan: None, rear: 0.0 };
                strip.auxiliary_sends[1] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
            }),
            vec!["L", "R", "AUX 1", "AUX 2"],
        ),
        (
            "group-fold-5.1",
            {
                let mut group = Group::new();
                group.level_decibels = -3.0;
                Feed::Group(Box::new(group))
            },
            left_right,
        ),
    ]
}

/// Gives the bus channel of a name: (bus, channel). Why: the cases name the channels they measure.
fn at(name: &str) -> (usize, usize) {
    match name {
        "L" => (0, 0),
        "R" => (0, 1),
        n if n.starts_with("SUB ") => (1, n[4..].parse::<usize>().unwrap_or(1) - 1),
        n => (2, n[4..].parse::<usize>().unwrap_or(1) - 1),
    }
}

/// Runs `x` through one case in 256-frame blocks and gives the named bus channels.
fn run(feed: &Feed, names: &[&str], signal: &[f64]) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::with_capacity(signal.len()); names.len()];
    in_blocks(signal.len(), |block_start, block_end| {
        let frame_count = block_end - block_start;
        let mut buses: [Vec<Vec<f64>>; 3] = [vec![vec![0.0; frame_count]; 2], vec![vec![0.0; frame_count]; SUBS], vec![vec![0.0; frame_count]; 8]];
        match feed {
            Feed::Strip(strip) => {
                let gain = sensitivity_to_gain(strip.sensitivity_decibels);
                let trimmed: Vec<f64> = signal[block_start..block_end].iter().map(|sample| sample * gain).collect();
                apply(&trimmed, &trimmed, &vec![strip.coefficients(); frame_count], &mut buses);
                // A mono send at the centre of a stereo auxiliary, folded back to mono, keeps its level: the send gain alone.
                for (bus, gain) in buses[2].iter_mut().zip(&strip.coefficients()[2 + SUBS..]) {
                    bus.iter_mut().zip(&trimmed).for_each(|(sum, sample)| *sum += sample * gain);
                }
            }
            Feed::Group(group) => {
                let flow: Vec<Vec<f64>> = SURROUND.iter().map(|channel_gain| signal[block_start..block_end].iter().map(|sample| sample * channel_gain).collect()).collect();
                let (left, right) = fold(&flow, frame_count);
                apply(&left, &right, &vec![group.coefficients(); frame_count], &mut buses);
            }
        }
        for (output, name) in out.iter_mut().zip(names) {
            let (bus, channel) = at(name);
            output.extend(&buses[bus][channel]);
        }
    });
    out
}

/// Gives the report of one case: its impulse response and its steps on each named channel.
fn report(feed: &Feed, names: &[&str]) -> Value {
    json!({"impulse": impulse_report(&run(feed, names, &impulse()), names), "steps": steps_report(&run(feed, names, &staircase()))})
}

/// Checks each case against its golden file.
#[test]
fn every_setting_matches_its_golden_file() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut failures = Vec::new();
    for (name, feed, names) in cases() {
        failures.extend(check(&folder, name, &report(&feed, &names), &report(&feed, &names), "wbs-faders"));
    }
    assert!(failures.is_empty(), "golden files:\n  {}", failures.join("\n  "));
}

/// Checks that the three pans differ from each other (else the cases test one thing three times).
#[test]
fn each_pan_sounds_different() {
    let reports: Vec<Value> = cases().iter().take(3).map(|(_, feed, names)| report(feed, names)).collect();
    assert!(differs(&reports[0], &reports[1]) && differs(&reports[1], &reports[2]) && differs(&reports[0], &reports[2]));
}
