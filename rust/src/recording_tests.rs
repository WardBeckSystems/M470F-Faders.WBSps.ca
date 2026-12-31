// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The blocks of the worker in a run that is the same each time, with noise in every input: each sample, its place and the
//! meters, compared with `tests/golden/recorded-blocks.json` (WardBeckSystems/WBSps.ca-Site-building-tools#64).
//!
//! Why: tests/worker_blocks.rs runs the worker in real time, so it compares settled levels only. Here the test gives the
//! clock (wbs-pass-proof `TestClock`), so that the ramps, the inserts and the block sizes are compared too.
//!
//! The changes of the settings come while the clock stands still, and the first two passes after each are not recorded: a
//! new output flow has no ring yet and drops what it is given.
//!
//! A meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders recorded`, then commit the file. The whole
//! recording: `WBS_RECORD_FILE=<file>`.

use super::tests::rack_in_use;
use super::{Clocks, Worker};
use crate::clerk::{FadersClerk, PLACES};
use crate::{group_insert_module, insert_module, insert_return_flow, rack, rack_out, Rack, REVISION};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use wbs_pass_proof::{Noise, Recording, TestClock};
use wbs_rackio::block_loop::BlockWorker;
use wbs_rackio::lock;
use wbs_rackio::opener::Opener;

/// The time between two passes, and its frames at 48 kHz.
const STEP: Duration = Duration::from_millis(2);
const STEP_FRAMES: usize = 96;

/// Sends one POST /api/faders body to the rack.
fn post(body: Value) {
    let Value::Object(map): Value = body else { panic!("a body is an object") };
    crate::post(&map as &Map<String, Value>).expect("the rack takes the body");
}

/// The rack with its inputs, driven by the test.
pub(super) struct Console {
    pub(super) worker: Worker,
    sources: Vec<Noise>,
    pub(super) recording: Recording,
    pass: usize,
    /// The time that the passes took.
    times: Vec<Duration>,
}

impl Console {
    /// Makes the rack as new, with a source for each kind of input: mono, stereo and wide flows, insert returns and the
    /// talk of the INTERCOM.
    pub(super) fn new() -> Console {
        *lock(rack()) = Rack::new();
        REVISION.fetch_add(1, Ordering::Release);
        TestClock::start_again();
        let mut sources: Vec<Noise> = [("test-first", 1), ("test-second", 1), ("test-stereo", 2), ("test-surround", 6), ("test-quad", 4), ("test-wide", 8), ("wbs-coms-aux1", 1), ("wbs-coms-aux3", 2)]
            .iter()
            .map(|(name, channels)| Noise::new(name, *channels, 0.2))
            .collect();
        sources.push(Noise::new(&rack_out(&insert_module(0, 0)), 1, 0.3));
        sources.push(Noise::new(&insert_return_flow(1), 1, 0.3));
        sources.push(Noise::new(&rack_out(&insert_module(48, 0)), 2, 0.3));
        sources.push(Noise::new(&rack_out(&group_insert_module(0, 1)), 2, 0.3));
        let worker = Worker::new(Clocks { now: TestClock::now, media_now: TestClock::media_now }, Opener::new(PLACES));
        Console { worker, sources, recording: Recording::new("wbs-faders-"), pass: 0, times: Vec::new() }
    }

    /// Lets the worker take the changed settings while the clock stands still, and does two passes that are not recorded.
    pub(super) fn settle(&mut self) {
        self.rewire();
        for _pass in 0..2 {
            self.step(|_, _| true);
            self.recording.skip();
        }
    }

    /// Does the passes that a change of the settings needs, while the clock stands still.
    pub(super) fn rewire(&mut self) {
        for _look in 0..3 {
            self.worker.pass();
            self.look();
        }
        self.worker.pass();
        for (place, input) in self.worker.inputs.iter().enumerate() {
            let source = self.worker.opener.source(place);
            assert!(source.is_empty() || source == "test-missing" || input.reader.is_some(), "{source} is open");
        }
    }

    /// Does one look of the opener thread. Why: the test has no thread, so that each run is the same.
    pub(super) fn look(&self) {
        self.worker.opener.desk().look(TestClock::now(), &mut FadersClerk);
    }

    /// Moves the clock one step on, writes each source that `runs` (its number and its name), and does one pass.
    pub(super) fn step(&mut self, runs: impl Fn(usize, &str) -> bool) {
        self.feed(runs);
        let started = Instant::now();
        self.worker.pass();
        self.times.push(started.elapsed());
        self.look();
    }

    /// Moves the clock one step on and writes each source that `runs`.
    pub(super) fn feed(&mut self, runs: impl Fn(usize, &str) -> bool) {
        TestClock::advance(STEP);
        self.pass += 1;
        for (source_index, source) in self.sources.iter_mut().enumerate() {
            // Each source rests one pass in seven, another one each time, and gives its frames on the next.
            let place = (self.pass + source_index) % 7;
            if !runs(source_index, &source.flow.flow_id) || place == 0 {
                continue;
            }
            source.write(if place == 1 { 2 * STEP_FRAMES } else { STEP_FRAMES });
        }
    }

    /// Adds a mono source `name`, as a writer of an insert return does.
    pub(super) fn add_source(&mut self, name: &str) {
        self.sources.push(Noise::new(name, 1, 0.3));
    }

    /// Changes the inserts, the summing outputs and the inputs: inserts out, a summing output let go, another flow, a
    /// flow that is not there, a sub-group with none.
    pub(super) fn change(&self) {
        post(json!({"ch": 1, "filt": false, "subs": [true, false, false, false, false, false, false, false]}));
        post(json!({"ch": 2, "flow": "test-quad", "ins": false}));
        post(json!({"ch": 3, "flow": "test-missing"}));
        post(json!({"group": 1, "flow": ""}));
    }

    /// Does `passes` recorded passes.
    pub(super) fn run(&mut self, passes: usize, runs: impl Fn(usize, &str) -> bool) {
        for _pass in 0..passes {
            self.step(&runs);
            self.recording.take();
        }
    }

    /// Makes the source `name` again, with `channels` channels, as its writer does.
    pub(super) fn make_again(&mut self, name: &str, channels: usize) {
        let source = self.sources.iter_mut().find(|source| source.flow.flow_id == name).expect("a source of the test");
        let before = std::mem::replace(source, Noise::new(name, channels, 0.2));
        before.flow.close();
    }

    /// Patches the strips and the sub-groups: gains, pans, sends, inserts and flows of each width.
    pub(super) fn patch(&self) {
        post(json!({"solo_in_place": true}));
        post(json!({"ch": 1, "flow": "test-first", "level_db": -6.0, "pan": -0.5, "subs": [true, true, false, false, false, false, false, false]}));
        post(json!({"ch": 1, "aux": 1, "level_db": -6.0, "pre": true, "on": true}));
        post(json!({"ch": 1, "aux": 2, "level_db": 0.0, "pre": false, "on": true}));
        post(json!({"ch": 2, "flow": "test-second", "sens_db": 6.0, "ins": true, "comp": true, "gca": 1}));
        post(json!({"gca": 1, "level_db": -3.0}));
        post(json!({"ch": 49, "flow": "test-stereo", "stereo": true, "pan": 0.25, "subs": [false, false, true, true, false, false, false, false]}));
        post(json!({"ch": 49, "aux": 3, "level_db": -3.0, "pre": false, "on": true}));
        post(json!({"group": 1, "flow": "test-surround", "level_db": -3.0, "comp": true}));
        post(json!({"group": 1, "aux": 3, "level_db": -12.0, "on": true}));
        post(json!({"group": 2, "flow": "test-stereo", "level_db": -4.0}));
        post(json!({"group": 2, "aux": 4, "level_db": -2.0, "on": true}));
        post(json!({"group": 3, "flow": "test-quad", "level_db": -5.0}));
        post(json!({"group": 3, "aux": 5, "level_db": -2.0, "on": true}));
        post(json!({"group": 4, "flow": "test-wide", "level_db": -5.0}));
        post(json!({"group": 4, "aux": 5, "level_db": -2.0, "on": true}));
        post(json!({"aux_master": 1, "level_db": -6.0}));
    }

    /// Gives the digest of each output flow until now, and the meters, names and errors of GET /api/faders.
    fn result(&self) -> Value {
        let status = crate::status();
        // As text: no reading of numbers can change it.
        let short = |list: &Value| -> Vec<String> { list.as_array().expect("a list").iter().filter(|entry| entry["dbfs"].as_array().is_some_and(|levels| !levels.is_empty())).map(|entry| format!("{} {} {}", entry["label"], entry["ins_label"], entry["dbfs"])).collect() };
        json!({"flows": self.recording.digests(), "channels": short(&status["channels"]), "groups": short(&status["groups"]), "buses": status["buses"].to_string(), "error": status["error"]})
    }

    /// Gives the mean, the middle, the 99th percentile and the longest of the pass times since the last call.
    pub(super) fn pass_times(&mut self) -> [Duration; 4] {
        let mut times = std::mem::take(&mut self.times);
        times.sort();
        let at = |part: f64| times[((times.len() - 1) as f64 * part) as usize];
        [times.iter().sum::<Duration>() / times.len() as u32, at(0.5), at(0.99), at(1.0)]
    }
}

#[test]
fn the_recorded_blocks_are_the_same() {
    let _alone = rack_in_use();
    let mut results = Map::new();
    let mut console = Console::new();
    console.patch();
    console.settle();
    console.run(200, |_, _| true);
    results.insert("patched".into(), console.result());

    // Moves of the controls while the audio runs.
    post(json!({"ch": 1, "level_db": 3.0, "pan": 0.75}));
    post(json!({"ch": 1, "aux": 1, "level_db": -20.0, "pan": 0.5, "rear": 0.5}));
    post(json!({"group": 1, "level_db": -20.0}));
    post(json!({"aux_master": 3, "on": false}));
    console.run(100, |_, _| true);
    post(json!({"ch": 49, "solo": true}));
    console.run(100, |_, _| true);
    post(json!({"ch": 49, "solo": false}));
    results.insert("moved".into(), console.result());

    // Two sources stop: the return of an insert (dry after 300 milliseconds), then the input that is the clock.
    let stopped = rack_out(&insert_module(0, 0));
    console.run(200, |_, name| name != stopped);
    console.run(60, |_, name| name != "test-first");
    console.run(100, |_, _| true);
    results.insert("stopped".into(), console.result());

    console.change();
    console.settle();
    console.run(200, |_, _| true);
    results.insert("rewired".into(), console.result());

    // A flow that its writer makes again, wider.
    console.make_again("test-first", 2);
    console.make_again("wbs-coms-aux1", 1);
    // Twice: the talk of the INTERCOM may take a second to come back.
    for _second in 0..2 {
        TestClock::advance(Duration::from_secs(1));
        console.settle();
    }
    console.run(200, |_, _| true);
    results.insert("made-again".into(), console.result());

    console.recording.write_file();
    let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/recorded-blocks.json");
    Recording::check(&golden, &Value::Object(results));
}

/// The time of one pass, with 24 strips, their equaliser returns and three wide sub-groups. It proves nothing: it prints.
/// `cargo test --release -p wbs-faders pass_time -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn pass_time() {
    let _alone = rack_in_use();
    let mut console = Console::new();
    console.patch();
    for channel in 4..=24 {
        let name = format!("test-strip-{channel}");
        console.sources.push(Noise::new(&name, 1, 0.1));
        console.sources.push(Noise::new(&rack_out(&insert_module(channel - 1, 0)), 1, 0.1));
        post(json!({"ch": channel, "flow": name, "pan": 0.1}));
        post(json!({"ch": channel, "aux": 1, "level_db": -6.0, "on": true}));
    }
    console.settle();
    console.run(500, |_, _| true);
    console.pass_times();
    for round in 1..=3 {
        for _pass in 0..5000 {
            console.step(|_, _| true);
        }
        let [mean, middle, high, longest] = console.pass_times();
        println!("round {round}: 5000 passes of 2 milliseconds: mean {mean:?}, middle {middle:?}, 99 % {high:?}, longest {longest:?}");
    }
}
