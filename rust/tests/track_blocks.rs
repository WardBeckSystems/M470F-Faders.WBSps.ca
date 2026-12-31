// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The track busses of the running worker: constant signals in, the track output flows read back.
//!
//! Its rings are in a new folder of the temporary folder, never those of a running Audio Tap. It is one test, in its own
//! program, because the rack and its worker are one for each process.

use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, ClockedWriter, MxlFlow};
use wbs_rackio::{Reader, RING_SECONDS};

/// The sample rate of every flow, hertz.
const RATE: u32 = 48000;

/// Writes the constant source `identifier` in real time, for as long as the test runs.
fn source(identifier: &str, level: f64) {
    let home = engine();
    let flow = Arc::new(MxlFlow::new(&home.shared_memory_base_folder(), &home.domain_id(), identifier, identifier, RATE, 1, RATE as usize * RING_SECONDS, 256, "rack"));
    wbs_mxl::register_flow(flow.clone());
    std::thread::spawn(move || {
        let mut clock = ClockedWriter::default();
        loop {
            let now = wbs_mxl::media_now(RATE);
            let frame_count = clock.due(now, RATE);
            if frame_count > 0 {
                clock.write_at(&flow, now, &[vec![level; frame_count]]);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    });
}

/// Sends one POST /api/faders body to the rack.
fn post(body: Value) {
    let Value::Object(map): Value = body else { panic!("a body is an object") };
    wbs_faders::post(&map as &Map<String, Value>).expect("the rack takes the body");
}

/// Gives the last sample of each channel of a flow when it was constant for 50 milliseconds, or None.
fn level_of(identifier: &str) -> Option<Vec<f32>> {
    let reader = Reader::open(identifier)?;
    let ring_length = reader.ring_length().max(1);
    let head = reader.head()?;
    reader.read((head + ring_length - 2400) % ring_length, 2400).into_iter().map(|channel| {
        let first = *channel.first()?;
        channel.iter().all(|sample| sample.to_bits() == first.to_bits()).then_some(first)
    }).collect()
}

/// Waits until `check` is true.
fn until(what: &str, check: impl Fn() -> bool) {
    let started = Instant::now();
    while !check() {
        assert!(started.elapsed() < Duration::from_secs(60), "never: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn the_tracks_carry_the_channels_and_the_feeds() {
    let folder = std::env::temp_dir().join(format!("wbs-faders-track-blocks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::env::set_var("WBS_SHM_BASE", folder.join("mxl"));
    std::env::set_var("WBS_LOG_FILE", folder.join("tap.log"));
    assert!(engine().shared_memory_base_folder().starts_with(folder.to_str().unwrap()), "the rings must not be those of a running Audio Tap");
    source("test-first", 0.5);
    source("test-second", 0.25);
    wbs_faders::start();
    assert!(Reader::open("wbs-faders-track").is_none(), "no track output while nothing is assigned");
    post(json!({"ch": 1, "flow": "test-first", "filt": false, "tracks": {"1": true, "32": true}}));
    post(json!({"feed": 1, "flow": "test-second", "tracks": {"2": true}}));
    let near = |identifier: &str, channel: usize, want: f32| level_of(identifier).and_then(|levels| levels.get(channel).copied()).is_some_and(|got| (got - want).abs() < 1e-4);
    until("TRACK 1 is the channel", || near("wbs-faders-track", 0, 0.5) && near("wbs-faders-t1", 0, 0.5));
    until("TRACK 32 is the channel", || near("wbs-faders-track", 31, 0.5));
    until("TRACK 2 is the feed", || near("wbs-faders-track", 1, 0.25) && near("wbs-faders-t2", 0, 0.25));
    assert!(near("wbs-faders-track", 2, 0.0), "TRACK 3 is silent");
    assert_eq!(wbs_faders::status()["tracks"][0]["channels"], json!([1]));
    post(json!({"track": 1, "on": false}));
    until("TRACK 1 is cut", || near("wbs-faders-track", 0, 0.0));
    post(json!({"track": 32, "level_db": -20.0}));
    until("TRACK 32 at -20 decibels", || near("wbs-faders-track", 31, 0.05));
    post(json!({"ch": 1, "tracks": {"1": false, "32": false}}));
    post(json!({"feed": 1, "tracks": {"2": false}}));
    until("the outputs close", || Reader::open("wbs-faders-track").is_none() && Reader::open("wbs-faders-t1").is_none());
    let _ = std::fs::remove_dir_all(&folder);
}
