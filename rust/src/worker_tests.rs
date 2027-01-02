// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of worker.rs, in their own file so that both stay readable.

use super::{block_frames, ramp_rows, run_inserts, Block, Input, Worker, COEFFICIENT_COUNT, INSERT_SLOTS, RATE, RUNNING_CLOCKS};
use crate::clerk::{keep_name, FadersClerk, PLACES};
use crate::own_process::alone;
use crate::{rack, sensitivity_to_gain, ListenPoint, REVISION};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_rackio::block_loop::BlockWorker;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::opener::Opener;
use wbs_rackio::{lock, HeldReader, Reader, RING_SECONDS};

/// Keeps the one rack of the process for one test at a time.
pub(super) fn rack_in_use() -> std::sync::MutexGuard<'static, ()> {
    static RACK_IN_USE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    lock(&RACK_IN_USE)
}

/// Gives a registered flow that has its ring and keeps its own place, in the folder of the one test (`alone`).
fn source_flow(id: &str, channels: usize) -> Arc<MxlFlow> {
    let media_engine = engine();
    let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), id, id, RATE, channels, RATE as usize * RING_SECONDS, 256, "rack"));
    flow.birth();
    flow.set_clock_locked(false);
    wbs_mxl::register_flow(flow.clone());
    flow
}

/// Gives a reader of `flow` that reads from the start of the ring.
fn opened(flow: &MxlFlow) -> Option<HeldReader> {
    let mut reader = HeldReader::new(Reader::open(&flow.flow_id)?)?;
    reader.keep(flow.write_head());
    Some(reader)
}

/// Gives a block of samples that are all different, so that a sample at the wrong place shows.
fn ramp_signal(frame_count: usize, scale: f64) -> Vec<f64> {
    (0..frame_count).map(|frame_index| scale * (frame_index + 1) as f64 / frame_count as f64).collect()
}

/// One pass mixes what came into the input of channel 1 onto the masters: each sample with its own step of the
/// SENSITIVITY ramp and of the fader coefficient ramp.
#[test]
fn a_pass_writes_every_sample_of_a_strip_onto_the_masters() {
    if alone(module_path!(), "a_pass_writes_every_sample_of_a_strip_onto_the_masters", &[]) {
        return;
    }
    const FRAMES: usize = 480;
    let _alone = rack_in_use();
    *lock(rack()) = crate::Rack::new();
    let source = source_flow("wbs-faders-test-source", 1);
    {
        let mut state = lock(rack());
        state.strips[0].flow = source.flow_id.clone();
    }
    REVISION.fetch_add(1, Ordering::Release);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    for transmitter in &worker.transmitters {
        transmitter.birth();
        transmitter.set_clock_locked(false);
    }
    worker.pass(); // asks for the input
    worker.opener.desk().look(Instant::now(), &mut FadersClerk);
    worker.pass(); // takes the opened input at its head
    assert!(worker.inputs[0].reader.is_some());
    // From the start again, whatever the first pass mixed of the wall clock.
    worker.lead.reset(Instant::now());
    worker.clock = wbs_mxl::ClockedWriter::default();
    let targets = {
        let mut state = lock(rack());
        let strip = &mut state.strips[0];
        strip.sensitivity_decibels = -6.0;
        strip.sensitivity_gain = 1.0;
        strip.coefficients = Default::default();
        strip.coefficients()
    };
    let samples = ramp_signal(FRAMES, 0.5);
    source.write_planar(std::slice::from_ref(&samples));
    // A clock input gives no more frames than the time that went by: let more than these frames' 10 milliseconds go.
    std::thread::sleep(Duration::from_millis(30));

    worker.pass();

    let master = &worker.transmitters[0];
    let length = master.buffer_length;
    let written = master.read_planar((master.write_head() + length - FRAMES) % length, FRAMES);
    let sensitivity_after = sensitivity_to_gain(-6.0);
    let step = worker.step;
    for side in 0..2 {
        let mut coefficient = 0.0;
        for (frame_index, sample) in samples.iter().enumerate() {
            coefficient += (targets[side] - coefficient) * step;
            let sensitivity = 1.0 + (sensitivity_after - 1.0) * (frame_index + 1) as f64 / FRAMES as f64;
            // The sample goes through the source ring as 32 bits.
            let expected = f64::from(*sample as f32) * sensitivity * coefficient;
            assert!((f64::from(written[side][frame_index]) - expected).abs() < 1e-7, "side {side} frame {frame_index}: {} not {expected}", written[side][frame_index]);
        }
    }
    lock(rack()).strips[0] = crate::Strip::new();
}

/// Writes a steady signal to each source and lets the worker pass, `rounds` times. Gives the largest sample of each
/// channel of the three transmitters (MASTER, SUB, AUXILIARY) that the worker wrote in these rounds.
fn largest_written(worker: &mut Worker, sources: &[(&Arc<MxlFlow>, f64)], rounds: usize) -> [Vec<f32>; 3] {
    let starts: Vec<usize> = worker.transmitters.iter().map(|transmitter| transmitter.write_head()).collect();
    for _ in 0..rounds {
        for (source, value) in sources {
            source.write_planar(&[vec![*value; 1440]]);
        }
        std::thread::sleep(Duration::from_millis(30));
        worker.pass();
    }
    std::array::from_fn(|bus| {
        let transmitter = &worker.transmitters[bus];
        let length = transmitter.buffer_length;
        let written = transmitter.read_planar(starts[bus], (transmitter.write_head() + length - starts[bus]) % length);
        written.iter().map(|channel| channel.iter().fold(0.0f32, |largest, sample| largest.max(sample.abs()))).collect()
    })
}

/// After TONE OFF (XTM (Ward-Beck XTM console) issue 403), a strip with tone is silent on MASTER, on its SUB and on
/// its AUXILIARY, also with a send before the fader; a strip without tone plays on as it did.
#[test]
fn after_tone_off_the_master_the_sub_and_the_auxiliary_are_silent() {
    if alone(module_path!(), "after_tone_off_the_master_the_sub_and_the_auxiliary_are_silent", &[]) {
        return;
    }
    let _alone = rack_in_use();
    *lock(rack()) = crate::Rack::new();
    let tone = source_flow("wbs-faders-test-tone", 1);
    let voice = source_flow("wbs-faders-test-voice", 1);
    {
        let mut state = lock(rack());
        // The tone: on MASTER 2 only, on SUB 3, and on AUXILIARY 1 before the fader. Sub-group 3 does not go to MASTER.
        let strip = &mut state.strips[0];
        strip.flow = tone.flow_id.clone();
        (strip.master_1, strip.master_2) = (false, true);
        strip.subs[2] = true;
        strip.auxiliary_sends[0].on = true;
        strip.auxiliary_sends[0].before_fader = true;
        strip.auxiliary_sends[0].level_decibels = 0.0;
        strip.auxiliary_sends[0].pan = Some(-1.0);
        // The voice: on MASTER 1 only.
        let strip = &mut state.strips[1];
        strip.flow = voice.flow_id.clone();
        (strip.master_1, strip.master_2) = (true, false);
        (state.groups[2].master_1, state.groups[2].master_2) = (false, false);
    }
    REVISION.fetch_add(1, Ordering::Release);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    for transmitter in &worker.transmitters {
        transmitter.birth();
        transmitter.set_clock_locked(false);
    }
    worker.pass(); // asks for the inputs
    worker.opener.desk().look(Instant::now(), &mut FadersClerk);
    worker.pass(); // takes the opened inputs
    let sources = [(&tone, 0.5), (&voice, 0.25)];
    largest_written(&mut worker, &sources, 10);
    let [master, sub, auxiliary] = largest_written(&mut worker, &sources, 5);
    assert!(master[0] > 0.01 && master[1] > 0.01 && sub[2] > 0.01 && auxiliary[0] > 0.01, "before: MASTER {master:?} SUB {sub:?} AUX {auxiliary:?}");

    // The send has its pan at the left: the meter of the left channel shows it, and that of the right shows nothing.
    let levels = lock(rack()).auxiliary_peak[0].clone();
    assert!(levels.len() == 2 && levels[0] > 0.01 && levels[1] < 1e-4, "the meters of AUX 1: {levels:?}");

    let marks = crate::tone::Found { strips: vec!["POD-33 REF 1".into()], looked: true, ..Default::default() };
    let (closed, _) = crate::tone::close(&mut lock(rack()), &marks);
    assert_eq!(closed.channels, [1]);
    // The ramp of 10 milliseconds ends in the first rounds.
    largest_written(&mut worker, &sources, 10);
    let [master_after, sub_after, auxiliary_after] = largest_written(&mut worker, &sources, 5);
    assert!(master_after[1] < 1e-4, "MASTER 2 still has {}", master_after[1]);
    assert!(sub_after.iter().all(|largest| *largest < 1e-4), "SUB still has {sub_after:?}");
    assert!(auxiliary_after.iter().all(|largest| *largest < 1e-4), "AUX still has {auxiliary_after:?}");
    assert!((master_after[0] - master[0]).abs() < 1e-4, "the voice changed: {} then {}", master[0], master_after[0]);
    *lock(rack()) = crate::Rack::new();
}

/// The PFL (pre-fader listen) and AFL (after-fader listen) flows carry the strip from their own place, sample by sample,
/// and a listen key changes nothing on the masters.
#[test]
fn a_pass_writes_the_listen_flows_from_before_and_after_the_fader() {
    if alone(module_path!(), "a_pass_writes_the_listen_flows_from_before_and_after_the_fader", &[]) {
        return;
    }
    const FRAMES: usize = 480;
    let _alone = rack_in_use();
    *lock(rack()) = crate::Rack::new();
    let source = source_flow("wbs-faders-test-source", 1);
    lock(rack()).strips[0].flow = source.flow_id.clone();
    // Channel 2 is in SOLO in place: it mutes channel 1 on the masters, not on a listen bus.
    lock(rack()).strips[1].solo = true;
    lock(rack()).solo_in_place = true;
    REVISION.fetch_add(1, Ordering::Release);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    for transmitter in worker.transmitters.iter().chain(&worker.listen_transmitters) {
        transmitter.birth();
        transmitter.set_clock_locked(false);
    }
    worker.pass();
    worker.opener.desk().look(Instant::now(), &mut FadersClerk);
    worker.pass();
    let samples = ramp_signal(FRAMES, 0.5);
    let (left_gain, right_gain) = crate::pan_law(-0.5);
    let fader = crate::fader_gain(-6.0);
    // (PFL, AFL, CHANNEL ON, SOLO of channel 1) and what each listen bus then has, per side.
    let cases = [
        (true, true, true, false, [1.0, 1.0], [left_gain * fader, right_gain * fader], Some("wbs-faders-pfl")),
        (false, true, true, false, [0.0, 0.0], [left_gain * fader, right_gain * fader], Some("wbs-faders-afl")),
        (true, false, false, false, [1.0, 1.0], [0.0, 0.0], Some("wbs-faders-pfl")),
        (false, false, true, true, [0.0, 0.0], [0.0, 0.0], None),
    ];
    for (before, after, on, solo, before_gains, after_gains, heard) in cases {
        {
            let mut state = lock(rack());
            let strip = &mut state.strips[0];
            (strip.before_fader_listen, strip.after_fader_listen, strip.on, strip.solo) = (before, after, on, solo);
            (strip.level_decibels, strip.pan) = (-6.0, -0.5);
            // Settled gains, so that each sample has the gain of its bus.
            strip.listen_gains = crate::listen::listen_gains(strip, 1.0, true);
            strip.coefficients = strip.coefficients_with(true);
        }
        worker.lead.reset(Instant::now());
        worker.clock = wbs_mxl::ClockedWriter::default();
        worker.inputs[0].reader.as_mut().expect("the input is open").keep(0);
        source.write_planar(std::slice::from_ref(&samples));
        std::thread::sleep(Duration::from_millis(30));
        worker.pass();
        let read = |flow: &MxlFlow| {
            let length = flow.buffer_length;
            flow.read_planar((flow.write_head() + length - FRAMES) % length, FRAMES)
        };
        let [before_bus, after_bus] = [read(&worker.listen_transmitters[0]), read(&worker.listen_transmitters[1])];
        let master = read(&worker.transmitters[0]);
        for side in 0..2 {
            let master_gain = if solo { [left_gain, right_gain][side] * fader } else { 0.0 };
            for (frame_index, sample) in samples.iter().enumerate() {
                let input = f64::from(*sample as f32);
                for (bus, gain, name) in [(&before_bus, before_gains[side], "PFL"), (&after_bus, after_gains[side], "AFL"), (&master, master_gain, "MASTER")] {
                    assert!((f64::from(bus[side][frame_index]) - input * gain).abs() < 1e-6, "{name} side {side} frame {frame_index}: {} not {}", bus[side][frame_index], input * gain);
                }
            }
        }
        assert_eq!(crate::listening_flow(), heard);
        worker.opener.ask();
        worker.pass();
        worker.opener.desk().look(Instant::now(), &mut FadersClerk);
        let told = std::path::Path::new(&engine().shared_memory_base_folder()).join(crate::listen::LISTEN_FILE);
        // The file names each active bus on its own line, PFL first: the first line is the bus that is heard.
        let written = std::fs::read_to_string(told).expect("the monitor controller is told");
        assert_eq!((written.lines().next().unwrap_or_default(), written.as_str()), (heard.unwrap_or_default(), crate::active_buses().text().as_str()));
    }
    *lock(rack()) = crate::Rack::new();
}

/// The inserts, the PFL (pre-fader listen) places, AFL (after-fader listen) and a track together, sample by sample. Every
/// insert gives back a level of its own. Each PFL place takes the strip from its own place. AFL, the track and MASTER take
/// what comes back from the POST FADER INSERT, with no second fader. Another strip soloed in place mutes MASTER, not the
/// track and not the listen busses.
#[test]
fn each_listen_place_takes_the_strip_from_its_own_place() {
    if alone(module_path!(), "each_listen_place_takes_the_strip_from_its_own_place", &[]) {
        return;
    }
    const FRAMES: usize = 480;
    let _alone = rack_in_use();
    *lock(rack()) = crate::Rack::new();
    let source = source_flow("wbs-faders-test-source", 1);
    lock(rack()).strips[0].flow = source.flow_id.clone();
    REVISION.fetch_add(1, Ordering::Release);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    for transmitter in worker.transmitters.iter().chain(&worker.listen_transmitters) {
        transmitter.birth();
        transmitter.set_clock_locked(false);
    }
    worker.pass();
    worker.opener.desk().look(Instant::now(), &mut FadersClerk);
    worker.pass();
    let sends: [Arc<MxlFlow>; INSERT_SLOTS] = std::array::from_fn(|slot| source_flow(&format!("wbs-faders-test-send-{slot}"), 1));
    let returns: [Arc<MxlFlow>; INSERT_SLOTS] = std::array::from_fn(|slot| source_flow(&format!("wbs-faders-test-return-{slot}"), 1));
    for slot in 0..INSERT_SLOTS {
        lock(rack()).sends[0][slot] = Some(sends[slot].clone());
        worker.returns[slot].reader = opened(&returns[slot]);
    }
    let input = 0.5;
    // By slot: EQUALISER, COMPRESSOR, INSERT, `PRE EQ INSERT`, POST FADER INSERT.
    let levels = [0.125, 0.25, 0.0625, 0.375, 0.75];
    let fader = crate::fader_gain(-6.0);
    let (left, _right) = crate::pan_law(0.0);
    let places = [(ListenPoint::Input, input), (ListenPoint::BeforeEqualiser, levels[3]), (ListenPoint::AfterEqualiser, levels[0]), (ListenPoint::BeforeFader, levels[2])];
    let cases = [false, true].into_iter().flat_map(|soloed| [false, true].into_iter().flat_map(move |after_fader| places.into_iter().map(move |(point, heard_before)| (soloed, after_fader, point, heard_before))));
    for (soloed, after_fader, point, heard_before) in cases {
        {
            let mut state = lock(rack());
            state.listen_point = point;
            state.solo_in_place = true;
            state.strips[1].solo = soloed;
            let strip = &mut state.strips[0];
            strip.level_decibels = -6.0;
            (strip.inserts, strip.point, strip.before_equaliser, strip.after_fader) = ([true, true], true, true, after_fader);
            (strip.before_fader_listen, strip.after_fader_listen) = (true, true);
            strip.tracks.assigned.put(0, true);
            // Every gain is where it goes: no ramp in this block.
            strip.coefficients = strip.coefficients_after_fader(soloed, if after_fader { 1.0 } else { fader }, &crate::before_fader_rule::RULES_AT_THE_START);
            strip.after_fader_gain = after_fader.then_some(fader);
            strip.listen_gains = crate::listen::listen_gains(strip, 1.0, true);
            strip.tracks.settle(if after_fader { 1.0 } else { fader }, strip.pan);
        }
        worker.lead.reset(Instant::now());
        worker.clock = wbs_mxl::ClockedWriter::default();
        worker.inputs[0].reader.as_mut().expect("the input is open").keep(0);
        for (slot, flow) in returns.iter().enumerate() {
            worker.returns[slot].reader.as_mut().expect("the return is open").keep(0);
            flow.write_planar(&[vec![levels[slot]; FRAMES]]);
        }
        source.write_planar(&[vec![input; FRAMES]]);
        std::thread::sleep(Duration::from_millis(30));
        worker.pass();
        let what = format!("PFL at {}, POST FADER INSERT {after_fader}, another soloed {soloed}", point.name());
        let last = |flow: &MxlFlow| {
            let length = flow.buffer_length;
            f64::from(flow.read_planar((flow.write_head() + length - 1) % length, 1)[0][0])
        };
        let after = if after_fader { levels[4] } else { levels[2] * fader };
        assert_near(last(&worker.listen_transmitters[0]), heard_before, &format!("PFL: {what}"));
        assert_near(last(&worker.listen_transmitters[1]), after * left, &format!("AFL: {what}"));
        assert_near(last(&worker.transmitters[0]), if soloed { 0.0 } else { after * left }, &format!("MASTER: {what}"));
        let track = worker.tracks.channels()[0].last().copied().expect("a block");
        assert_near(track, after, &format!("TRACK 1: {what}"));
    }
    *lock(rack()) = crate::Rack::new();
}

/// A coefficient goes the same part of the way in each frame, and the next block goes on from where this one ended.
#[test]
fn a_gain_ramps_to_its_target_across_blocks() {
    let mut current = [0.0; COEFFICIENT_COUNT];
    let targets = [1.0; COEFFICIENT_COUNT];
    let mut rows = Vec::new();
    ramp_rows(&mut current, &targets, 0.5, 2, &mut rows);
    assert_eq!(rows, vec![[0.5; COEFFICIENT_COUNT], [0.75; COEFFICIENT_COUNT]]);
    assert_eq!(current, [0.75; COEFFICIENT_COUNT]);
    ramp_rows(&mut current, &targets, 0.5, 1, &mut rows);
    assert_eq!(rows, vec![[0.875; COEFFICIENT_COUNT]]);
    assert_eq!(current, [0.875; COEFFICIENT_COUNT]);
}

/// A running return replaces the signal, at the width of the signal; a slot that is out, or has no send, leaves it.
#[test]
fn an_insert_return_replaces_the_signal_sample_by_sample() {
    if alone(module_path!(), "an_insert_return_replaces_the_signal_sample_by_sample", &[]) {
        return;
    }
    const FRAMES: usize = 480;
    let _alone = rack_in_use();
    let send = source_flow("wbs-faders-test-send", 2);
    let back = source_flow("wbs-faders-test-return", 1);
    let mut returns: Vec<Input> = (0..INSERT_SLOTS).map(|_| Input::new(Instant::now())).collect();
    returns[0].reader = opened(&back);
    let returned = ramp_signal(FRAMES, -0.25);
    back.write_planar(std::slice::from_ref(&returned));
    let sends = [Some(send.clone()), None, None, None, None];
    let dry = vec![ramp_signal(FRAMES, 0.5), ramp_signal(FRAMES, 0.75)];

    let mut signal = dry.clone();
    run_inserts(&[0, 1, 2], [false, true, true, false, false], &sends, &mut returns, 0, Instant::now(), &mut signal);
    assert_eq!(signal, dry, "slot 0 is out, slots 1 and 2 have no send");

    run_inserts(&[0, 1, 2], [true, false, false, false, false], &sends, &mut returns, 0, Instant::now(), &mut signal);
    let expected: Vec<f64> = returned.iter().map(|sample| f64::from(*sample as f32)).collect();
    assert_eq!(signal, vec![expected.clone(), expected]);
    let sent = send.read_planar(0, FRAMES);
    for (channel, channel_samples) in dry.iter().enumerate() {
        assert!(channel_samples.iter().zip(&sent[channel]).all(|(sample, got)| *sample as f32 == *got), "send channel {channel}");
    }
}

/// The slots are in series: what comes back from one slot goes out on the send of the next. A return that has not
/// moved for 300 milliseconds leaves the signal dry.
#[test]
fn inserts_are_in_series_and_a_stopped_return_leaves_the_signal_dry() {
    if alone(module_path!(), "inserts_are_in_series_and_a_stopped_return_leaves_the_signal_dry", &[]) {
        return;
    }
    const FRAMES: usize = 480;
    let _alone = rack_in_use();
    let sends = [Some(source_flow("wbs-faders-test-first-send", 1)), Some(source_flow("wbs-faders-test-second-send", 1)), None, None, None];
    let backs = [source_flow("wbs-faders-test-first-return", 1), source_flow("wbs-faders-test-second-return", 1)];
    let returned = [ramp_signal(FRAMES, -0.25), ramp_signal(FRAMES, -0.75)];
    for (back, samples) in backs.iter().zip(&returned) {
        back.write_planar(std::slice::from_ref(samples));
    }
    let open_returns = || -> Vec<Input> {
        let mut returns: Vec<Input> = (0..INSERT_SLOTS).map(|_| Input::new(Instant::now())).collect();
        for (slot, back) in backs.iter().enumerate() {
            returns[slot].reader = opened(back);
        }
        returns
    };
    let as_read = |samples: &[f64]| -> Vec<f64> { samples.iter().map(|sample| f64::from(*sample as f32)).collect() };
    let dry = vec![ramp_signal(FRAMES, 0.5)];

    let mut signal = dry.clone();
    run_inserts(&[0, 1, 2], [true, true, false, false, false], &sends, &mut open_returns(), 0, Instant::now(), &mut signal);
    assert_eq!(signal, vec![as_read(&returned[1])], "the last slot gives the signal");
    let second_send = sends[1].as_ref().expect("the second slot has a send").read_planar(0, FRAMES);
    assert!(returned[0].iter().zip(&second_send[0]).all(|(sample, got)| *sample as f32 == *got), "the second send carries the first return");

    let mut stopped = open_returns();
    stopped[0].head = stopped[0].reader.as_ref().and_then(HeldReader::head);
    stopped[0].moved = Instant::now() - Duration::from_millis(301);
    let mut signal = dry.clone();
    run_inserts(&[0, 1, 2], [true, false, false, false, false], &sends, &mut stopped, 0, Instant::now(), &mut signal);
    assert_eq!(signal, dry);
}

/// The frames of one block of the order tests.
const ORDER_FRAMES: usize = 480;

/// What one block of channel 1 gave: what went out on each send (by slot), the left side of MASTER and of AUXILIARY 1 and 2.
struct Heard {
    sent: [f64; INSERT_SLOTS],
    master: f64,
    before_fader_send: f64,
    after_fader_send: f64,
}

/// Mixes one block of channel 1 with the five points switched as `switched`. The input is 0.5. `returns[slot]` is the
/// steady value that comes back into that slot (None: nothing is routed there). The fader is at −6 decibels, AUXILIARY 1
/// is PRE-FADER and AUXILIARY 2 post fader, both at 0 decibels.
fn one_block(name: &str, switched: [bool; INSERT_SLOTS], returns: [Option<f32>; INSERT_SLOTS]) -> Heard {
    *lock(rack()) = crate::Rack::new();
    let source = source_flow(&format!("wbs-test-{name}-source"), 1);
    source.write_planar(&[vec![0.5; ORDER_FRAMES]]);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    worker.inputs[0].reader = opened_from_start(&source);
    let sends: [Arc<MxlFlow>; INSERT_SLOTS] = std::array::from_fn(|slot| source_flow(&format!("wbs-test-{name}-send-{slot}"), 1));
    for (slot, value) in returns.iter().enumerate() {
        let Some(value) = value else { continue };
        let back = source_flow(&format!("wbs-test-{name}-return-{slot}"), 1);
        back.write_planar(&[vec![f64::from(*value); ORDER_FRAMES]]);
        worker.returns[slot].reader = opened_from_start(&back);
    }
    {
        let mut state = lock(rack());
        let strip = &mut state.strips[0];
        strip.flow = source.flow_id.clone();
        strip.level_decibels = -6.0;
        strip.inserts = [switched[0], switched[1]];
        (strip.point, strip.before_equaliser, strip.after_fader) = (switched[2], switched[3], switched[4]);
        strip.auxiliary_sends[0] = crate::AuxiliarySend { level_decibels: 0.0, before_fader: true, on: true, pan: None, rear: 0.0 };
        strip.auxiliary_sends[1] = crate::AuxiliarySend { level_decibels: 0.0, before_fader: false, on: true, pan: None, rear: 0.0 };
        // The gains are where they go: no ramp in this block.
        strip.coefficients = strip.coefficients();
        state.sends[0] = std::array::from_fn(|slot| Some(sends[slot].clone()));
    }
    worker.inputs[0].take(ORDER_FRAMES);
    worker.mix(Block { place: 0, frame_count: ORDER_FRAMES });
    let last = |samples: &[f64]| samples[ORDER_FRAMES - 1];
    let heard = Heard {
        sent: std::array::from_fn(|slot| f64::from(sends[slot].read_planar(0, ORDER_FRAMES)[0][ORDER_FRAMES - 1])),
        master: last(&worker.buses[0][0]),
        before_fader_send: last(&worker.auxiliaries[0].channels()[0]),
        after_fader_send: last(&worker.auxiliaries[1].channels()[0]),
    };
    *lock(rack()) = crate::Rack::new();
    heard
}

/// Gives a reader of `flow` that reads what is in it from the first sample.
fn opened_from_start(flow: &MxlFlow) -> Option<HeldReader> {
    let mut reader = HeldReader::new(Reader::open(&flow.flow_id)?)?;
    reader.keep(flow.write_head());
    Some(reader)
}

fn assert_near(got: f64, expected: f64, what: &str) {
    assert!((got - expected).abs() < 1e-6, "{what}: {got} not {expected}");
}

/// The order of the signal of a strip: `PRE EQ INSERT` → EQUALISER → COMPRESSOR → INSERT (before the fader) → fader →
/// POST FADER INSERT → PAN and the assigns. Each return is its own value, so each send shows what came before it.
#[test]
fn the_three_insert_points_stand_in_the_order_of_the_signal() {
    if alone(module_path!(), "the_three_insert_points_stand_in_the_order_of_the_signal", &[]) {
        return;
    }
    let _alone = rack_in_use();
    let fader = crate::fader_gain(-6.0);
    let (pan_left, _) = crate::pan_law(0.0);
    let heard = one_block("order", [true; INSERT_SLOTS], [Some(0.2), Some(0.3), Some(0.4), Some(0.1), Some(0.25)]);
    assert_near(heard.sent[3], 0.5, "the PRE EQ INSERT takes the input");
    assert_near(heard.sent[0], f64::from(0.1f32), "the EQUALISER takes what comes back from the PRE EQ INSERT");
    assert_near(heard.sent[1], f64::from(0.2f32), "the COMPRESSOR takes the EQUALISER");
    assert_near(heard.sent[2], f64::from(0.3f32), "the INSERT before the fader takes the COMPRESSOR");
    assert_near(heard.sent[4], f64::from(0.4f32) * fader, "the POST FADER INSERT takes the signal after the fader");
    assert_near(heard.master, f64::from(0.25f32) * pan_left, "MASTER takes what comes back after the fader, with no second fader");
    assert_near(heard.before_fader_send, f64::from(0.4f32) * pan_left, "a PRE-FADER send takes the signal after the INSERT before the fader");
    assert_near(heard.after_fader_send, f64::from(0.25f32) * pan_left, "a post-fader send takes what comes back after the fader");
}

/// A point that is out, or in with nothing routed to it, leaves every output as it was.
#[test]
fn an_empty_or_off_insert_point_passes_the_signal_unchanged() {
    if alone(module_path!(), "an_empty_or_off_insert_point_passes_the_signal_unchanged", &[]) {
        return;
    }
    let _alone = rack_in_use();
    let fader = crate::fader_gain(-6.0);
    let (pan_left, _) = crate::pan_law(0.0);
    let off = one_block("off", [false; INSERT_SLOTS], [None; INSERT_SLOTS]);
    let empty = one_block("empty", [true; INSERT_SLOTS], [None; INSERT_SLOTS]);
    // Switched out, a return that runs is not heard.
    let out = one_block("out", [false; INSERT_SLOTS], [Some(0.9); INSERT_SLOTS]);
    for (heard, what) in [(&off, "off"), (&empty, "in and empty"), (&out, "out")] {
        assert_near(heard.master, 0.5 * fader * pan_left, what);
        assert_near(heard.before_fader_send, 0.5 * pan_left, what);
        assert_near(heard.after_fader_send, 0.5 * fader * pan_left, what);
    }
}

/// The POST FADER INSERT moves the fader from the coefficients into the signal and back. Neither move may be heard, and
/// a ramp of the fader with nothing routed there sounds as it does with the point out.
#[test]
fn the_post_fader_point_goes_in_and_out_without_a_step() {
    if alone(module_path!(), "the_post_fader_point_goes_in_and_out_without_a_step", &[]) {
        return;
    }
    let _alone = rack_in_use();
    *lock(rack()) = crate::Rack::new();
    let source = source_flow("wbs-test-step-source", 1);
    let mut worker = Worker::new(RUNNING_CLOCKS, Opener::new(PLACES));
    worker.inputs[0].reader = opened_from_start(&source);
    {
        let mut state = lock(rack());
        let strip = &mut state.strips[0];
        strip.flow = source.flow_id.clone();
        strip.level_decibels = -6.0;
        strip.coefficients = strip.coefficients();
    }
    let mut block = |after_fader: bool| -> Vec<f64> {
        lock(rack()).strips[0].after_fader = after_fader;
        source.write_planar(&[vec![0.5; ORDER_FRAMES]]);
        worker.inputs[0].take(ORDER_FRAMES);
        worker.mix(Block { place: 0, frame_count: ORDER_FRAMES });
        worker.buses[0][0].clone()
    };
    let settled = 0.5 * crate::fader_gain(-6.0) * crate::pan_law(0.0).0;
    for after_fader in [false, true, true, false] {
        for (frame_index, sample) in block(after_fader).iter().enumerate() {
            assert_near(*sample, settled, &format!("point {after_fader}, frame {frame_index}"));
        }
    }
    // A fader move with the point in ends where it ends with the point out, and moves in small steps.
    block(true);
    lock(rack()).strips[0].level_decibels = 0.0;
    let moved = block(true);
    assert!(moved.windows(2).all(|pair| pair[1] >= pair[0] && pair[1] - pair[0] < 0.001), "a smooth ramp");
    assert_near(moved[ORDER_FRAMES - 1], 0.5 * crate::pan_law(0.0).0 * (1.0 - (1.0 - crate::fader_gain(-6.0)) * (1.0 - worker.step).powi(ORDER_FRAMES as i32)), "the end of the ramp");
    *lock(rack()) = crate::Rack::new();
}

/// Replays the auxiliary input as it was measured on the live Tap (Tap #62): blocks each 20 milliseconds, then each 60 milliseconds, the
/// clock input giving its frames in bursts of up to 80 milliseconds ahead of the clock. No block may go back from the end of
/// the one before, and none may end more than 40 milliseconds ahead (the flow sets a head 50 milliseconds ahead back to the clock).
#[test]
fn a_bursty_clock_input_never_sets_the_outputs_back() {
    let start = Instant::now();
    let mut lead = wbs_rackio::lead::Lead::new(RATE, start);
    let mut clock = wbs_mxl::ClockedWriter::default();
    let mut media_now = 10_000_000_000u64;
    let (mut have, mut elapsed_milliseconds, mut end) = (0usize, 0u64, None::<u64>);
    // (milliseconds since the block before, frames that came into the clock input meanwhile), as logged.
    let steps = [(20, 960), (20, 960), (60, 3863), (60, 937), (20, 747), (20, 1005), (60, 2855), (20, 1053), (20, 3851), (60, 2964), (40, 94), (20, 1012), (60, 2851), (20, 848)];
    // Start where the input is most behind (after its 4th step): its bursts then go 64 milliseconds ahead of the first block.
    for (step_index, &(step_milliseconds, got)) in steps.iter().cycle().skip(5).take(20_000).enumerate() {
        elapsed_milliseconds += step_milliseconds;
        media_now += step_milliseconds * RATE as u64 / 1000;
        // An input that gives more than real time for a while gives less later: over a cycle it is on the clock.
        have += got;
        let frame_count = block_frames(&mut lead, &clock, &[Some(have)], media_now, start + Duration::from_millis(elapsed_milliseconds));
        if frame_count == 0 {
            continue;
        }
        let place = clock.place(media_now, frame_count, RATE);
        if let Some(previous_end) = end {
            assert!(place >= previous_end, "block {step_index} went back {} ms", (previous_end - place) as f64 / 48.0);
        }
        assert!(place + frame_count as u64 <= media_now + RATE as u64 * wbs_mxl::HOLD_MILLISECONDS / 1000, "block {step_index} more than 40 ms ahead");
        end = Some(place + frame_count as u64);
        have -= frame_count;
    }
}

/// Checks that a flow gives its name, and that an id, no name and the flow of an older pick leave the last one.
#[test]
fn keep_name_never_takes_an_id() {
    let mut label = String::from("OLD");
    assert!(!keep_name("a", &mut label, "a", "a".into()));
    assert!(!keep_name("a", &mut label, "a", String::new()));
    assert!(!keep_name("b", &mut label, "a", "REAPER".into()));
    assert_eq!(label, "OLD");
    assert!(keep_name("a", &mut label, "a", "REAPER".into()));
    assert!(!keep_name("a", &mut label, "a", "REAPER".into()));
    assert_eq!(label, "REAPER");
}
