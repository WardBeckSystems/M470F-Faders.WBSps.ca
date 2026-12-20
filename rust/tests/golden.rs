// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Golden files of the FADERS mix: fixed strip and sub-group settings, test signals in, the buses compared to the
//! ones stored in `tests/golden/<case>.json` (XTM #24, "Test depth"). The measures and tolerances are wbs-golden's.
//!
//! What runs is the mix of the worker at rest (the ramps settled): SENSITIVITY (`sens_gain`), the coefficients of a
//! strip or a group (`Strip::coefficients`, `Group::coefficients`), the fold to stereo (`fold`) and the sum onto the buses
//! (`apply`). The inserts are out (they are the modules' own golden files, in Plugin-Core).
//!
//! The cases:
//! - `pan-left`, `pan-centre`, `pan-right`: one strip on MASTER, panned;
//! - `subs`: a strip at +6 dB SENSITIVITY, −6 dB on the fader, half right, on SUB 1 and SUB 2 and not on MASTER;
//! - `aux-pre-post`: a strip at −10 dB on the fader, AUX 1 PRE at −6 dB, AUX 2 POST at 0 dB;
//! - `group-fold-5.1`: a sub-group fed a 5.1 flow (each channel lower than the one before), folded to stereo, at −3 dB.
//!
//! A meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test golden`, then commit the files.

use serde_json::{json, Value};
use std::path::PathBuf;
use wbs_faders::{apply, fold, sens_gain, AuxiliarySend, Group, Strip, SUBS};
use wbs_golden::{check, differs, impulse, impulse_report, in_blocks, staircase, steps_report};

/// The gains of the six channels of the 5.1 flow of `group-fold-5.1` (L R C LFE Ls Rs).
const SURROUND: [f64; 6] = [1.0, 0.8, 0.6, 0.4, 0.3, 0.2];

/// What one case feeds: a strip, or a sub-group with a 5.1 flow.
enum Feed {
    Strip(Box<Strip>),
    Group(Box<Group>),
}

/// Gives the setup of each case and the bus channels it measures. Why: one list for the files and the checks.
fn cases() -> Vec<(&'static str, Feed, Vec<&'static str>)> {
    let strip = |f: &dyn Fn(&mut Strip)| {
        let mut s = Strip::new();
        f(&mut s);
        Feed::Strip(Box::new(s))
    };
    let lr = vec!["L", "R"];
    vec![
        ("pan-left", strip(&|s| s.pan = -1.0), lr.clone()),
        ("pan-centre", strip(&|_| {}), lr.clone()),
        ("pan-right", strip(&|s| s.pan = 1.0), lr.clone()),
        (
            "subs",
            strip(&|s| {
                s.sensitivity_decibels = 6.0;
                s.level_decibels = -6.0;
                s.pan = 0.5;
                s.master_1 = false;
                s.master_2 = false;
                s.subs[0] = true;
                s.subs[1] = true;
            }),
            vec!["L", "R", "SUB 1", "SUB 2"],
        ),
        (
            "aux-pre-post",
            strip(&|s| {
                s.level_decibels = -10.0;
                s.auxiliary_sends[0] = AuxiliarySend { level_decibels: -6.0, before_fader: true, on: true };
                s.auxiliary_sends[1] = AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true };
            }),
            vec!["L", "R", "AUX 1", "AUX 2"],
        ),
        (
            "group-fold-5.1",
            {
                let mut g = Group::new();
                g.level_decibels = -3.0;
                Feed::Group(Box::new(g))
            },
            lr,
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
fn run(feed: &Feed, names: &[&str], x: &[f64]) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::with_capacity(x.len()); names.len()];
    in_blocks(x.len(), |a, b| {
        let n = b - a;
        let mut buses: [Vec<Vec<f64>>; 3] = [vec![vec![0.0; n]; 2], vec![vec![0.0; n]; SUBS], vec![vec![0.0; n]; 4]];
        match feed {
            Feed::Strip(s) => {
                let k = sens_gain(s.sensitivity_decibels);
                let sig: Vec<f64> = x[a..b].iter().map(|v| v * k).collect();
                apply(&sig, &sig, &vec![s.coefficients(); n], &mut buses);
            }
            Feed::Group(g) => {
                let flow: Vec<Vec<f64>> = SURROUND.iter().map(|k| x[a..b].iter().map(|v| v * k).collect()).collect();
                let (l, r) = fold(&flow, n);
                apply(&l, &r, &vec![g.coefficients(); n], &mut buses);
            }
        }
        for (o, name) in out.iter_mut().zip(names) {
            let (bus, ch) = at(name);
            o.extend(&buses[bus][ch]);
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
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut failures = Vec::new();
    for (name, feed, names) in cases() {
        failures.extend(check(&dir, name, &report(&feed, &names), &report(&feed, &names), "wbs-faders"));
    }
    assert!(failures.is_empty(), "golden files:\n  {}", failures.join("\n  "));
}

/// Checks that the three pans differ from each other (else the cases test one thing three times).
#[test]
fn each_pan_sounds_different() {
    let r: Vec<Value> = cases().iter().take(3).map(|(_, f, n)| report(f, n)).collect();
    assert!(differs(&r[0], &r[1]) && differs(&r[1], &r[2]) && differs(&r[0], &r[2]));
}
