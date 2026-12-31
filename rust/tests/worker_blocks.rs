// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The output blocks of the running worker: constant signals in, every flow that the rack writes read back and compared
//! with `tests/golden/worker-blocks.json`, sample for sample, with
//! the meters and the names that GET /api/faders gives (XTM (Ward-Beck XTM console) issue 301).
//!
//! Why: tests/golden.rs covers the gain laws, not the worker: its inputs, returns, sends, summing outputs, talk and
//! reopening. A change to the shape of the worker must give the same samples.
//!
//! How: every input carries a constant level, so each output is constant once the gain ramps have settled, whatever the
//! size of the blocks. The worker is real time, so the test waits (up to `PATIENCE`) until the flows hold the expected
//! samples. The ramps themselves are not compared here: where a block starts depends on the clock (the unit tests of
//! src/worker.rs check them).
//!
//! Its rings are in a new folder of the temporary folder, never those of a running Audio Tap. It is one test, in its own
//! program, because the rack and its worker are one for each process.
//!
//! A meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo test -p wbs-faders --test worker_blocks`, then commit the file.

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wbs_faders::{group_insert_module, group_send_flow, insert_module, insert_return_flow, insert_send_flow, rack_out, send_flow};
use wbs_mxl::{engine, ClockedWriter, MxlFlow};
use wbs_rackio::{Reader, RING_SECONDS};

/// The sample rate of every flow, hertz.
const RATE: u32 = 48000;
/// The samples read back from the end of each flow (50 milliseconds).
const WINDOW: usize = 2400;
/// The longest wait for the flows to hold the expected samples.
const PATIENCE: Duration = Duration::from_secs(60);

/// One constant source: its flow, the level of each channel and its place on the media clock.
struct Source {
    flow: Arc<MxlFlow>,
    levels: Vec<f64>,
    clock: ClockedWriter,
}

type Sources = Arc<Mutex<Vec<Source>>>;

/// Makes (or makes again, with another width) the source flow `identifier`.
fn source(sources: &Sources, identifier: &str, levels: &[f64]) {
    let home = engine();
    let flow = Arc::new(MxlFlow::new(&home.shared_memory_base_folder(), &home.domain_id(), identifier, &format!("NAME {identifier}"), RATE, levels.len(), RATE as usize * RING_SECONDS, 256, "rack"));
    wbs_mxl::register_flow(flow.clone());
    let mut list = sources.lock().unwrap();
    list.retain(|source| source.flow.flow_id != identifier);
    list.push(Source { flow, levels: levels.to_vec(), clock: ClockedWriter::default() });
}

/// Writes every source in real time, for as long as the test runs.
fn write_sources(sources: Sources) {
    loop {
        for source in sources.lock().unwrap().iter_mut() {
            let now = wbs_mxl::media_now(RATE);
            let frame_count = source.clock.due(now, RATE);
            if frame_count > 0 {
                let block: Vec<Vec<f64>> = source.levels.iter().map(|level| vec![*level; frame_count]).collect();
                source.clock.write_at(&source.flow, now, &block);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Sends one POST /api/faders body to the rack.
fn post(body: Value) {
    let Value::Object(map): Value = body else { panic!("a body is an object") };
    wbs_faders::post(&map as &Map<String, Value>).expect("the rack takes the body");
}

/// Gives every flow that the rack can write here.
fn written_flows() -> Vec<String> {
    let mut flows: Vec<String> = ["wbs-faders-master", "wbs-faders-sub", "wbs-faders-aux"].map(String::from).to_vec();
    flows.extend((1..=8).map(|number| format!("wbs-faders-s{number}")));
    flows.extend((1..=8).map(|number| format!("wbs-faders-a{number}")));
    for strip_index in [0, 1, 48] {
        flows.extend([send_flow(strip_index, 0), send_flow(strip_index, 1), insert_send_flow(strip_index)]);
    }
    flows.extend((0..8).flat_map(|group_index| [group_send_flow(group_index, 0), group_send_flow(group_index, 1)]));
    flows
}

/// Gives the level of each channel at the end of a flow, null for a flow that is not there, and None while a channel is
/// not constant over the window.
fn level_of(identifier: &str) -> Option<Value> {
    let Some(reader) = Reader::open(identifier) else { return Some(Value::Null) };
    let ring_length = reader.ring_length().max(1);
    let head = reader.head()?;
    let channels = reader.read((head + ring_length - WINDOW) % ring_length, WINDOW);
    let mut levels = Vec::new();
    for channel in channels {
        let first = *channel.first()?;
        if channel.iter().any(|sample| sample.to_bits() != first.to_bits()) {
            return None;
        }
        // as text: the shortest form that gives back this sample, and no reading of numbers can change it
        levels.push(json!(first.to_string()));
    }
    Some(Value::Array(levels))
}

/// Gives the flow, the names and the meters of each of `entries` (channels or sub-groups of the GET reply).
fn meters<'a>(entries: impl Iterator<Item = &'a Value>) -> Vec<Value> {
    entries.map(|entry| json!({"flow": entry["flow"], "label": entry["label"], "ins_label": entry["ins_label"], "dbfs": entry["dbfs"]})).collect()
}

/// Gives the levels of every written flow, the meters and the error line of the rack, or None while a flow still moves.
fn snapshot() -> Option<Value> {
    let mut flows = Map::new();
    for identifier in written_flows() {
        let level = level_of(&identifier)?;
        flows.insert(identifier, level);
    }
    let status = wbs_faders::status();
    let channels = meters([0, 1, 2, 48].iter().map(|strip_index| &status["channels"][*strip_index]));
    let groups = meters(status["groups"].as_array()?.iter());
    Some(json!({"flows": flows, "channels": channels, "groups": groups, "buses": status["buses"], "error": status["error"]}))
}

/// Waits for the snapshot of one step. With `expected`, until the rack gives it; without (bless), until it stays.
fn settled(step: &str, expected: Option<&Value>) -> Value {
    let started = Instant::now();
    let mut before: Option<Value> = None;
    let mut last = Value::Null;
    std::thread::sleep(Duration::from_millis(2500));
    while started.elapsed() < PATIENCE {
        if let Some(now) = snapshot() {
            last = now.clone();
            match expected {
                Some(expected) if now == *expected => return now,
                None if before.as_ref() == Some(&now) => return now,
                _ => before = Some(now),
            }
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    panic!("step {step}: the flows never held the expected samples.\nexpected: {expected:#?}\nlast: {last:#}");
}

/// The folder of the rings of this test. It is removed when the test ends, also when a step fails.
struct RingFolder(PathBuf);

impl Drop for RingFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_worker_writes_the_same_blocks() {
    let folder = std::env::temp_dir().join(format!("wbs-faders-worker-blocks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let _removal = RingFolder(folder.clone());
    std::env::set_var("WBS_SHM_BASE", folder.join("mxl"));
    std::env::set_var("WBS_LOG_FILE", folder.join("tap.log"));
    assert!(engine().shared_memory_base_folder().starts_with(folder.to_str().unwrap()), "the rings must not be those of a running Audio Tap");

    let sources: Sources = Arc::default();
    source(&sources, "test-first", &[0.5]);
    source(&sources, "test-second", &[0.25]);
    source(&sources, "test-high", &[0.125]);
    source(&sources, "test-surround", &[0.1, 0.08, 0.06, 0.04, 0.03, 0.02]);
    source(&sources, "wbs-coms-aux1", &[0.0625]);
    // the returns: the equaliser of CHANNEL 1, the INSERT point of CHANNEL 2, the compressor of SUB-GROUP 1
    source(&sources, &rack_out(&insert_module(0, 0)), &[0.3]);
    source(&sources, &insert_return_flow(1), &[0.7]);
    source(&sources, &rack_out(&group_insert_module(0, 1)), &[0.2, 0.15]);
    let writer_sources = sources.clone();
    std::thread::spawn(move || write_sources(writer_sources));

    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/worker-blocks.json");
    let bless = std::env::var_os("WBS_GOLDEN_BLESS").is_some();
    let expected: Value = if bless { Value::Null } else { serde_json::from_str(&std::fs::read_to_string(&golden).expect("the golden file")).unwrap() };
    let mut results = Map::new();
    let mut step = |name: &str| {
        let result = settled(name, (!bless).then(|| &expected[name]));
        results.insert(name.to_string(), result);
    };

    wbs_faders::start();
    post(json!({"solo_in_place": true}));
    post(json!({"ch": 1, "flow": "test-first", "level_db": -6.0, "pan": -0.5, "subs": [true, true, false, false, false, false, false, false]}));
    post(json!({"ch": 1, "aux": 1, "level_db": -6.0, "pre": true, "on": true}));
    post(json!({"ch": 1, "aux": 2, "level_db": 0.0, "pre": false, "on": true}));
    post(json!({"ch": 2, "flow": "test-second", "sens_db": 6.0, "ins": true, "comp": true, "gca": 1}));
    post(json!({"gca": 1, "level_db": -3.0}));
    post(json!({"ch": 49, "flow": "test-high", "pan": 1.0}));
    post(json!({"ch": 49, "aux": 8, "level_db": -3.0, "pre": false, "on": true}));
    post(json!({"group": 1, "flow": "test-surround", "level_db": -3.0, "comp": true}));
    post(json!({"group": 1, "aux": 3, "level_db": -12.0, "on": true}));
    post(json!({"aux_master": 1, "level_db": -6.0}));
    step("first");

    // new inputs, inserts out, a summing output let go, a flow that is not there
    post(json!({"ch": 1, "filt": false, "subs": [true, false, false, false, false, false, false, false]}));
    post(json!({"ch": 2, "flow": "test-high", "ins": false}));
    post(json!({"ch": 3, "flow": "test-missing"}));
    post(json!({"group": 1, "flow": ""}));
    step("rewired");

    // a flow that its writer makes again, wider
    source(&sources, "test-first", &[0.4, 0.9]);
    post(json!({"ch": 49, "solo": true}));
    step("made-again");

    for channel in [1, 2, 3, 49] {
        post(json!({"ch": channel, "flow": ""}));
    }
    step("unassigned");

    if bless {
        assert_ne!(results["first"]["flows"]["wbs-faders-master"], json!(["0", "0"]), "the first step must carry sound");
        std::fs::write(&golden, serde_json::to_string_pretty(&Value::Object(results)).unwrap() + "\n").unwrap();
    }
}
