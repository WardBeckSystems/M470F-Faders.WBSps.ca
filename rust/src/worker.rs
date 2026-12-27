// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The worker thread of the rack: it reads a block from each input and each insert return, mixes the strips and the
//! sub-groups, and writes the three transmitters and the summing outputs.
//!
//! Why a separate file: the thread is one job, apart from the API (Application Programming Interface, lib.rs) and the gain laws (mix.rs). lib.rs starts
//! `worker` from `start`.

use crate::inserts::{set_insert_label, Slot};
use crate::{apply, summing_output, summing_outputs_wanted, fold, rack, sensitivity_to_gain, stereo, Rack, GROUPS, INSERT_NAME, COEFFICIENT_COUNT, OUTPUTS, RAMP_SECONDS, RATE, REVISION, STRIPS, SUBS, TALK, INSERT_SLOTS};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::pace::{loud64, Pace, MIXER_REST};
use wbs_rackio::{lock, peaks, Reader, MAX_BLOCK, MAX_CHANNELS, RING_S};

/// Puts the name `now` of the flow `src` in `label`, when the strip or sub-group still has that flow. A flow with no name
/// of its own gives its id, and that is no name. Gives true when the name changed.
///
/// Why: the last known name is saved, and the face shows it when the source is gone (XTM (Ward-Beck XTM console)#161).
fn keep_name(flow: &str, label: &mut String, source_flow: &str, now: String) -> bool {
    if flow != source_flow || now.is_empty() || now == source_flow || now == *label {
        return false;
    }
    *label = now;
    true
}

/// One input of the worker: its flow and the read position.
struct Input {
    source: String,
    reader: Option<Reader>,
    cursor: usize,
    /// The last head that the reader saw, and the time when it last moved.
    head: Option<usize>,
    moved: Instant,
}

impl Input {
    /// Makes an input for the flow `src`, not open yet.
    fn new(flow_source: &str) -> Input {
        Input { source: flow_source.to_string(), reader: None, cursor: 0, head: None, moved: Instant::now() }
    }
    /// Tells if the engine made this flow again (for example, a rack module made its output again at another width).
    /// Then the reader holds the old, closed flow.
    ///
    /// Why: a read of a closed flow makes its files again at the old size under the new writer. The worker must let
    /// the reader go without a read, and open the flow again.
    fn replaced(&self) -> bool {
        match &self.reader {
            Some(Reader::Own(own_flow)) => engine().flow(&self.source).is_none_or(|current_flow| !Arc::ptr_eq(&current_flow, own_flow)),
            _ => false,
        }
    }
    /// Tells if the flow is open and moved in the last 300 milliseconds.
    ///
    /// Why: the worker does not wait for a module that stopped. The insert then passes the dry signal.
    fn alive(&mut self) -> bool {
        let Some(reader) = &self.reader else { return false };
        let head = reader.head();
        if head != self.head {
            self.head = head;
            self.moved = Instant::now();
        }
        head.is_some() && self.moved.elapsed() < Duration::from_millis(300)
    }
    /// Gives the number of new frames (at most `MAX_BLOCK`). When the reader is too far behind, it jumps ahead.
    ///
    /// Why: the worker reads only what came since the last block. A closed flow lets the reader go.
    fn avail(&mut self) -> usize {
        let Some(reader) = &self.reader else { return 0 };
        let Some(head) = reader.head() else {
            self.reader = None;
            return 0;
        };
        let ring_length = reader.len().max(1);
        let mut available = (head + ring_length - self.cursor) % ring_length;
        if available > MAX_BLOCK {
            self.cursor = (head + ring_length - MAX_BLOCK) % ring_length;
            available = MAX_BLOCK;
        }
        available
    }
    /// Lets all but the newest `n` frames go. Why: what waited in an input while it was not the clock is old audio.
    fn keep(&mut self, frame_count: usize) {
        if let Some((head, ring_length)) = self.reader.as_ref().and_then(|current_reader| current_reader.head().map(|current_head| (current_head, current_reader.len().max(1)))) {
            self.cursor = (head + ring_length - frame_count.min(ring_length)) % ring_length;
        }
    }
    /// Reads `n` frames of each channel (empty when the flow was made again). Why: the worker mixes one block at a time.
    fn take(&mut self, frame_count: usize) -> Vec<Vec<f64>> {
        // Do not read a flow that the engine made again after it opened. A read of the old (closed) flow makes its
        // files again at the old size under the new writer (a rack module that makes its output again: SIGBUS in its
        // worker). The check is immediately before the read, so that the time window is as small as possible.
        if self.replaced() {
            self.reader = None;
            return Vec::new();
        }
        let Some(reader) = &self.reader else { return Vec::new() };
        let ring_length = reader.len().max(1);
        let channels = reader.read(self.cursor, frame_count);
        self.cursor = (self.cursor + frame_count) % ring_length;
        channels.into_iter().map(|channel| channel.into_iter().map(f64::from).collect()).collect()
    }
}

/// Makes each summing output that has a signal routed to it now, and closes each one that has none.
///
/// Why: the summing outputs exist only while a signal is routed to them (user, 2026-12-06: "all the S1- and Auxes
/// should be created dynamically").
fn sync_summing_outputs() {
    let mut state = lock(rack());
    let want = summing_outputs_wanted(&state.strips, &state.groups);
    for (output_index, wanted) in want.iter().enumerate() {
        match (*wanted, state.summing_outputs[output_index].is_some()) {
            (true, false) => {
                let (id, output_label) = summing_output(output_index);
                let media_engine = engine();
                let flow = Arc::new(MxlFlow::new(&media_engine.shm_base_dir(), &media_engine.domain_id(), &id, &output_label, RATE, 1, RATE as usize * RING_S, 256, "rack"));
                wbs_mxl::register_flow(flow.clone());
                wbs_log::info("faders", &format!("summing output {id} ({output_label}) made"));
                state.summing_outputs[output_index] = Some(flow);
            }
            (false, true) => {
                if let Some(flow) = state.summing_outputs[output_index].take() {
                    wbs_mxl::unregister_flow(&flow.flow_id);
                    flow.close();
                    wbs_log::info("faders", &format!("summing output {} closed (nothing routed to it)", flow.flow_id));
                }
            }
            _ => {}
        }
    }
}

/// Makes the three transmitters once, and gives them. Why: the router and the receivers need them before audio comes.
fn ensure_outputs() -> [Arc<MxlFlow>; 3] {
    let mut state = lock(rack());
    std::array::from_fn(|output_index| {
        if let Some(flow) = &state.outputs[output_index] {
            return flow.clone();
        }
        let (id, label, channels) = OUTPUTS[output_index];
        let media_engine = engine();
        let flow = Arc::new(MxlFlow::new(&media_engine.shm_base_dir(), &media_engine.domain_id(), id, label, RATE, channels, RATE as usize * RING_S, 256, "rack"));
        wbs_mxl::register_flow(flow.clone());
        wbs_log::info("faders", &format!("writing {id} ({channels} ch)"));
        state.outputs[output_index] = Some(flow.clone());
        flow
    })
}

/// Gives the frames to mix in this block: what the clock input gives (wbs_rackio lead.rs), but no more than keeps
/// the outputs within `HOLD_MS` (40 milliseconds) of the clock's `now_m` (`ClockedWriter::room`). The rest waits in the input.
///
/// Why: an input that came in a burst (a writer that rests 20 milliseconds on silence) put the head of the outputs more than
/// 50 milliseconds ahead of the clock; the flow set it back, 9 … 20 milliseconds behind where it was, and every intercom reader of
/// FADERS auxiliary 1 … 4 held each time (Tap #62: 114 holds overnight).
fn block_frames(lead: &mut wbs_rackio::lead::Lead, clock: &wbs_mxl::ClockedWriter, available: &[Option<usize>], media_now: u64, now: Instant) -> usize {
    lead.frames(available, MAX_BLOCK.min(clock.room(media_now, RATE)), now)
}

/// Moves each coefficient of `current` towards its target, one step for each frame, and gives the coefficients of
/// each frame. Why: a fader move must not click; the strips and the sub-groups ramp the same way.
fn ramp(current: &mut [f64; COEFFICIENT_COUNT], targets: &[f64; COEFFICIENT_COUNT], step: f64, frame_count: usize) -> Vec<[f64; COEFFICIENT_COUNT]> {
    let mut ramp_rows = vec![[0.0; COEFFICIENT_COUNT]; frame_count];
    let mut coefficients = *current;
    for row in ramp_rows.iter_mut() {
        for coefficient_index in 0..COEFFICIENT_COUNT {
            coefficients[coefficient_index] += (targets[coefficient_index] - coefficients[coefficient_index]) * step;
        }
        *row = coefficients;
    }
    *current = coefficients;
    ramp_rows
}

/// Gives `channel` with the SENSITIVITY gain, which goes from `gain_before` to `gain_after` in equal steps across the
/// `frame_count` frames of the block. Why: a turn of SENSITIVITY must not click.
fn ramp_sensitivity(channel: &[f64], gain_before: f64, gain_after: f64, frame_count: usize) -> Vec<f64> {
    channel.iter().enumerate().map(|(frame_index, sample)| sample * (gain_before + (gain_after - gain_before) * (frame_index + 1) as f64 / frame_count as f64)).collect()
}

/// Takes `signal` through the inserts that are switched in: the equaliser, then the COMPRESSOR, then the INSERT point.
/// The signal goes out on the send and comes back from the module or the ROUTER return. It stays dry if the module does
/// not run or nothing is routed there. The width of the signal does not change.
///
/// Why: the strips and the sub-groups have the same three inserts.
fn through_inserts(mut signal: Vec<Vec<f64>>, switched_in: [bool; INSERT_SLOTS], sends: &[Option<Arc<MxlFlow>>; INSERT_SLOTS], returns: &mut [Input], frame_count: usize, place: u64) -> Vec<Vec<f64>> {
    for slot in 0..INSERT_SLOTS {
        if !switched_in[slot] {
            continue;
        }
        let Some(send) = &sends[slot] else { continue };
        wbs_mxl::write_planar_at(send, place, &signal);
        let insert_return = &mut returns[slot];
        if insert_return.alive() {
            let available_frames = insert_return.avail().min(frame_count);
            let mut returned = insert_return.take(available_frames);
            if returned.is_empty() {
                continue;
            }
            for channel in &mut returned {
                channel.resize(frame_count, 0.0);
            }
            signal = (0..signal.len()).map(|channel_index| returned.get(channel_index).unwrap_or(&returned[0]).clone()).collect();
        }
    }
    signal
}

/// What the worker thread keeps from one block to the next.
///
/// Why: the loop is in parts (`rewire`, `reopen`, `next_block`, `mix_block`, `write_block`), and each part uses some of
/// this.
struct Worker {
    /// The REVISION that the inputs and the returns were last wired for.
    seen_revision: u64,
    /// The inputs of the strips, then of the sub-groups (at STRIPS + the group index).
    inputs: Vec<Input>,
    /// The returns of the inserts (equaliser, COMPRESSOR, INSERT): INSERT_SLOTS for each strip, then for each
    /// sub-group. The flow is "" while the insert is out.
    returns: Vec<Input>,
    /// The last time that the closed inputs and returns were opened.
    tries: Instant,
    /// Talk into the auxiliary buses from the matrix of the INTERCOM (user, 2026-12-09: "I would like to be able to talk
    /// to the auxiliary busses from the matrix"). The auxiliary 1 … 4 crosspoints of COMS, wbs-coms-aux<n>, are added into
    /// each auxiliary before its M479.
    talk: Vec<Input>,
    /// The last time that the closed talk inputs were opened.
    talk_try: Instant,
    lead: wbs_rackio::lead::Lead,
    /// The place of each block in the outputs, on the TAI (International Atomic Time) media clock. Why: every output, send
    /// and summing output of the bucket gets the block at the same place, and no place goes back (Tap #62).
    clock: wbs_mxl::ClockedWriter,
    /// The part of the way to its target that a gain goes in one frame.
    step: f64,
    transmitters: [Arc<MxlFlow>; 3],
    /// The pace: 2 milliseconds while sound comes in or goes out, 20 milliseconds once all was silent for 4 s
    /// (Ward-Beck-Audio-Tap#38). Why: with nothing routed the bucket mixed silence 450 times a second, 11 % of one core on
    /// an idle Tap.
    pace: Pace,
}

impl Worker {
    /// Makes the transmitters, and a worker with nothing wired yet.
    fn new() -> Worker {
        Worker {
            seen_revision: u64::MAX,
            inputs: Vec::new(),
            returns: (0..(STRIPS + GROUPS) * INSERT_SLOTS).map(|_| Input::new("")).collect(),
            tries: Instant::now() - Duration::from_secs(10),
            talk: (1..=4).map(|auxiliary_number| Input::new(&format!("wbs-coms-aux{auxiliary_number}"))).collect(),
            talk_try: Instant::now() - Duration::from_secs(10),
            lead: wbs_rackio::lead::Lead::new(RATE, Instant::now()),
            clock: wbs_mxl::ClockedWriter::default(),
            step: 1.0 - (-1.0 / (RAMP_SECONDS * RATE as f64)).exp(),
            transmitters: ensure_outputs(),
            pace: Pace::new(Instant::now(), Duration::from_millis(2), MIXER_REST),
        }
    }

    /// Runs one pass: wakes, wires and opens what changed, and mixes and writes one block when there is one. Gives how
    /// long the thread rests before the next pass.
    ///
    /// Why: `worker` keeps only the loop and the rest.
    fn pass(&mut self) -> Duration {
        self.wait_awake();
        self.open_talk();
        self.rewire();
        self.reopen();
        let Some((frame_count, place)) = self.next_block() else {
            return if self.pace.resting(Instant::now()) { MIXER_REST } else { Duration::from_millis(5) };
        };
        let blocks = self.read_blocks(frame_count);
        let buses = self.mix_block(&blocks, frame_count, place);
        // Sound in a strip, a sub-group or out on a bus keeps the short pace (the talk and the returns end on a bus).
        let heard = blocks.iter().any(|block| loud64(block)) || buses.iter().any(|bus| loud64(bus));
        self.write_block(&buses, place);
        self.pace.after(heard, Instant::now())
    }

    /// Asleep (#36: nothing needs the Tap): waits here. Then starts from now, with each input at its head.
    fn wait_awake(&mut self) {
        if wbs_rackio::demand::wait_awake() {
            self.lead.reset(Instant::now());
            for input in self.inputs.iter_mut().chain(self.returns.iter_mut()).chain(self.talk.iter_mut()) {
                if let Some(reader) = &input.reader {
                    input.cursor = reader.head().unwrap_or(input.cursor);
                }
            }
        }
    }

    /// Opens the talk inputs that are closed, at most one time each second.
    fn open_talk(&mut self) {
        if self.talk.iter().any(|talk_input| talk_input.reader.is_none()) && self.talk_try.elapsed() >= Duration::from_secs(1) {
            self.talk_try = Instant::now();
            for talk_input in self.talk.iter_mut().filter(|talk_input| talk_input.reader.is_none()) {
                if let Some(opened) = Reader::open(&talk_input.source) {
                    talk_input.cursor = opened.head().unwrap_or(0);
                    talk_input.reader = Some(opened);
                }
            }
            for (auxiliary_index, talk_input) in self.talk.iter().enumerate() {
                TALK[auxiliary_index].store(talk_input.reader.is_some(), Ordering::Relaxed);
            }
        }
    }

    /// After a change (REVISION): points the inputs and the returns at the flows that the rack wants now.
    fn rewire(&mut self) {
        let revision_now = REVISION.load(Ordering::Acquire);
        if revision_now == self.seen_revision {
            return;
        }
        self.seen_revision = revision_now;
        self.pace.wake(Instant::now()); // a change by the user runs at the short pace at once
        // The inputs of the strips, then of the sub-groups (at STRIPS + the group index).
        let wanted_flows: Vec<String> = { let state = lock(rack()); state.strips.iter().map(|strip| strip.flow.clone()).chain(state.groups.iter().map(|group| group.flow.clone())).collect() };
        if self.inputs.len() != wanted_flows.len() {
            self.inputs = wanted_flows.iter().map(|flow| Input::new(flow)).collect();
        }
        for (input, wanted) in self.inputs.iter_mut().zip(&wanted_flows) {
            if input.source != *wanted {
                *input = Input::new(wanted);
            }
        }
        let wanted_returns: Vec<String> = {
            let state = lock(rack());
            (0..(STRIPS + GROUPS) * INSERT_SLOTS)
                .map(|slot_index| {
                    let at = Slot::of(slot_index / INSERT_SLOTS);
                    if at.wired(&state, slot_index % INSERT_SLOTS) { at.return_flow(slot_index % INSERT_SLOTS) } else { String::new() }
                })
                .collect()
        };
        for (input, wanted) in self.returns.iter_mut().zip(&wanted_returns) {
            if input.source != *wanted {
                *input = Input::new(wanted);
            }
        }
        self.tries = Instant::now() - Duration::from_secs(10);
        if wanted_flows.iter().all(String::is_empty) {
            lock(rack()).error.clear();
        }
    }

    /// Lets go each input whose flow was made again, and opens what is closed, at most one time each second.
    fn reopen(&mut self) {
        // A flow was made again: let it go before a read. The code below opens it again.
        for input in self.inputs.iter_mut().chain(self.returns.iter_mut()) {
            if input.replaced() {
                *input = Input::new(&input.source.clone());
                self.tries = Instant::now() - Duration::from_secs(10);
            }
        }
        if (self.inputs.iter().any(|input| !input.source.is_empty() && input.reader.is_none()) || self.returns.iter().any(|input| !input.source.is_empty() && input.reader.is_none())) && self.tries.elapsed() >= Duration::from_secs(1) {
            self.open_missing();
        } else if self.inputs.iter().chain(self.returns.iter()).all(|input| input.source.is_empty() || input.reader.is_some()) {
            let mut state = lock(rack());
            if !state.error.is_empty() && !state.error.contains("Hz") {
                state.error.clear();
            }
        }
    }

    /// Opens each return and input that has a flow and no reader, and puts what failed in the error line of the rack.
    fn open_missing(&mut self) {
        self.tries = Instant::now();
        let mut problems: Vec<String> = Vec::new();
        for (return_index, insert_return) in self.returns.iter_mut().enumerate() {
            if insert_return.source.is_empty() || insert_return.reader.is_some() {
                continue;
            }
            let (owner, slot) = (Slot::of(return_index / INSERT_SLOTS), return_index % INSERT_SLOTS);
            match Reader::open(&insert_return.source) {
                Some(opened) => {
                    insert_return.cursor = opened.head().unwrap_or(0);
                    if slot == 2 {
                        set_insert_label(owner, opened.label());
                    }
                    insert_return.reader = Some(opened);
                }
                None if slot == 2 => {
                    set_insert_label(owner, String::new());
                    problems.push(format!("{} INSERT: {} not found (dry)", owner.name(), insert_return.source))
                }
                None => problems.push(format!("{} {}: {} not running (dry)", owner.name(), INSERT_NAME[slot], owner.module(slot))),
            }
        }
        let mut named = false;
        for (input_index, input) in self.inputs.iter_mut().enumerate() {
            if input.source.is_empty() || input.reader.is_some() {
                continue;
            }
            let owner_name = if input_index < STRIPS { format!("CH {}", input_index + 1) } else { format!("SUB-GROUP {}", input_index - STRIPS + 1) };
            match Reader::open(&input.source) {
                Some(opened) if (1..=MAX_CHANNELS).contains(&opened.channels()) => {
                    if opened.rate() != RATE {
                        problems.push(format!("{owner_name}: {} Hz (the bucket runs at 48 kHz)", opened.rate()));
                    }
                    input.cursor = opened.head().unwrap_or(0);
                    {
                        let mut guard = lock(rack());
                        let state = &mut *guard;
                        let (flow, label) = if input_index < STRIPS {
                            let strip = &mut state.strips[input_index];
                            (&strip.flow, &mut strip.label)
                        } else {
                            let group = &mut state.groups[input_index - STRIPS];
                            group.channels = opened.channels();
                            (&group.flow, &mut group.label)
                        };
                        named |= keep_name(flow, label, &input.source, opened.label());
                    }
                    input.reader = Some(opened);
                }
                Some(opened) => problems.push(format!("{owner_name}: {} channels (1 … {MAX_CHANNELS})", opened.channels())),
                None => problems.push(format!("{owner_name}: {} not found", input.source)),
            }
        }
        lock(rack()).error = problems.join("; ");
        if named {
            crate::store::save(); // the name stays beside its flow for the day that the source is gone
        }
    }

    /// Gives the length and the place of the next block, or None when no frame is due.
    ///
    /// The clock: an input that gives frames in real time, else the wall clock (wbs_rackio lead.rs). Why not the first
    /// open input: channel 1 can be the equaliser of our own sub-group, and then the bucket waited for itself (2026-12-16).
    fn next_block(&mut self) -> Option<(usize, u64)> {
        let available: Vec<Option<usize>> = self.inputs.iter_mut().map(|input| if input.reader.is_some() { Some(input.avail()) } else { None }).collect();
        let clock_before = self.lead.at();
        let media_now = wbs_mxl::media_now(RATE);
        let frame_count = block_frames(&mut self.lead, &self.clock, &available, media_now, Instant::now());
        if let Some(clock_input) = self.lead.at().filter(|_| self.lead.at() != clock_before) {
            self.inputs[clock_input].keep(frame_count);
        }
        if frame_count == 0 {
            return None;
        }
        Some((frame_count, self.clock.place(media_now, frame_count, RATE)))
    }

    /// Reads `frame_count` frames of each open input (silence where it has fewer; empty for a closed input).
    fn read_blocks(&mut self, frame_count: usize) -> Vec<Vec<Vec<f64>>> {
        self.inputs
            .iter_mut()
            .map(|input| {
                if input.reader.is_some() {
                    let available_frames = input.avail().min(frame_count);
                    let mut channels = input.take(available_frames);
                    for channel in &mut channels {
                        channel.resize(frame_count, 0.0);
                    }
                    channels
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    /// Mixes one block onto the buses MASTER, SUB and AUXILIARY: the strips, the sub-groups, the talk, then the
    /// AUXILIARY masters. It writes the insert sends on the way, and keeps the peaks of the buses.
    fn mix_block(&mut self, blocks: &[Vec<Vec<f64>>], frame_count: usize, place: u64) -> [Vec<Vec<f64>>; 3] {
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|bus_index| vec![vec![0.0; frame_count]; OUTPUTS[bus_index].2]);
        let mut state = lock(rack());
        self.mix_strips(&mut state, blocks, &mut buses, frame_count, place);
        self.mix_groups(&mut state, blocks, &mut buses, frame_count, place);
        self.add_talk(&mut buses, frame_count);
        self.apply_auxiliary_masters(&mut state, &mut buses);
        let bus_peak = &mut state.bus_peak;
        for (bus_index, bus) in buses.iter().enumerate() {
            let levels: Vec<Vec<f32>> = bus.iter().map(|channel| channel.iter().map(|sample| *sample as f32).collect()).collect();
            peaks(&levels, &mut bus_peak[bus_index]);
        }
        buses
    }

    /// Adds each strip that has audio onto the buses.
    fn mix_strips(&mut self, state: &mut Rack, blocks: &[Vec<Vec<f64>>], buses: &mut [Vec<Vec<f64>>; 3], frame_count: usize, place: u64) {
        let any_solo = state.strips.iter().any(|strip| strip.solo);
        let Rack { strips, sends, group_control_amplifiers: amplifiers, .. } = state;
        for (strip_index, block) in blocks.iter().take(STRIPS).enumerate() {
            let strip = &mut strips[strip_index];
            let amplifier_gain = crate::group_control_amplifier_gain(amplifiers, strip);
            let targets = strip.coefficients_with_amplifier(any_solo, amplifier_gain);
            if block.is_empty() {
                // No flow is assigned (or no audio comes): no DSP (Digital Signal Processing). The gains go to their targets for the next audio.
                strip.coefficients = targets;
                strip.peak.clear();
                continue;
            }
            // Ramp each coefficient to its target.
            let ramp_rows = ramp(&mut strip.coefficients, &targets, self.step, frame_count);
            // SENSITIVITY (ramped across the block), at the width of the strip.
            let (gain_before, gain_after) = (strip.sensitivity_gain, sensitivity_to_gain(strip.sensitivity_decibels));
            strip.sensitivity_gain = gain_after;
            let width = if stereo(strip_index) { 2 } else { 1 };
            let signal: Vec<Vec<f64>> = (0..width)
                .map(|channel_index| {
                    let source_channel = block.get(channel_index).unwrap_or(&block[0]);
                    ramp_sensitivity(source_channel, gain_before, gain_after, frame_count)
                })
                .collect();
            let switched_in = [strip.inserts[0], strip.inserts[1], strip.point];
            let returns = &mut self.returns[strip_index * INSERT_SLOTS..][..INSERT_SLOTS];
            let signal = through_inserts(signal, switched_in, &sends[strip_index], returns, frame_count, place);
            let left = &signal[0];
            let right = if width > 1 { &signal[1] } else { &signal[0] };
            let post_gain = strip.post() * amplifier_gain;
            let metered: Vec<Vec<f32>> = if stereo(strip_index) { vec![left.iter().map(|sample| (sample * post_gain) as f32).collect(), right.iter().map(|sample| (sample * post_gain) as f32).collect()] } else { vec![left.iter().map(|sample| (sample * post_gain) as f32).collect()] };
            peaks(&metered, &mut strip.peak);
            apply(left, right, &ramp_rows, buses);
        }
    }

    /// Adds the sub-groups (M473) onto the masters and the auxiliaries. Group n adds SUB n of the console here, in the same
    /// block (no flow, no network), and its own flow if one is patched. It folds to stereo and goes at its level onto the
    /// masters and (mono) the auxiliaries. Why after the strips: SUB n must be full.
    fn mix_groups(&mut self, state: &mut Rack, blocks: &[Vec<Vec<f64>>], buses: &mut [Vec<Vec<f64>>; 3], frame_count: usize, place: u64) {
        let Rack { groups, sends, .. } = state;
        for (group_index, block) in blocks.iter().skip(STRIPS).enumerate() {
            let Some(group) = groups.get_mut(group_index) else { continue };
            let targets = group.coefficients();
            // The gains ramp to their targets. Why skip work: eight groups ramped 18 gains and summed onto every bus
            // over every frame of silence, most of an idle bucket's cost (Tap #38). Settled gains (within 1e-9:
            // the ramp only nears its target) need no ramp, and a silent block adds nothing (`apply` below).
            let settled = group.coefficients.iter().zip(&targets).all(|(current, target)| (current - target).abs() < 1e-9);
            let ramp_rows: Option<Vec<[f64; COEFFICIENT_COUNT]>> = if settled {
                group.coefficients = targets;
                None
            } else {
                Some(ramp(&mut group.coefficients, &targets, self.step, frame_count))
            };
            let sub = buses[1][group_index].clone();
            let post_gain = group.post();
            let (left, right) = if block.is_empty() {
                peaks(&[sub.iter().map(|sample| (sample * post_gain) as f32).collect()], &mut group.peak);
                (sub.clone(), sub)
            } else {
                let metered: Vec<Vec<f32>> = block.iter().map(|channel| channel.iter().map(|sample| (sample * post_gain) as f32).collect()).collect();
                peaks(&metered, &mut group.peak);
                let (mut left_sum, mut right_sum) = fold(block, frame_count);
                for frame_index in 0..frame_count {
                    left_sum[frame_index] += sub[frame_index];
                    right_sum[frame_index] += sub[frame_index];
                }
                (left_sum, right_sum)
            };
            // Its inserts are on the folded stereo before its level.
            let switched_in = [group.inserts[0], group.inserts[1], group.point];
            let returns = &mut self.returns[(STRIPS + group_index) * INSERT_SLOTS..][..INSERT_SLOTS];
            let stereo_signal = through_inserts(vec![left, right], switched_in, &sends[STRIPS + group_index], returns, frame_count, place);
            if loud64(&stereo_signal) {
                let rows = ramp_rows.unwrap_or_else(|| vec![targets; frame_count]);
                apply(&stereo_signal[0], &stereo_signal[1], &rows, buses);
            }
        }
    }

    /// Adds the talk of the INTERCOM into each auxiliary (before its master).
    fn add_talk(&mut self, buses: &mut [Vec<Vec<f64>>; 3], frame_count: usize) {
        for (auxiliary_index, talk_input) in self.talk.iter_mut().enumerate() {
            if talk_input.replaced() { *talk_input = Input::new(&talk_input.source.clone()); TALK[auxiliary_index].store(false, Ordering::Relaxed); continue; }
            if talk_input.reader.is_none() { continue; }
            let available_frames = talk_input.avail().min(frame_count);
            if let Some(talk_channel) = talk_input.take(available_frames).into_iter().next() {
                for (bus_sample, talk_sample) in buses[2][auxiliary_index].iter_mut().zip(talk_channel) { *bus_sample += talk_sample; }
            }
        }
    }

    /// Applies the AUXILIARY masters (M479), ramped.
    fn apply_auxiliary_masters(&mut self, state: &mut Rack, buses: &mut [Vec<Vec<f64>>; 3]) {
        let Rack { auxiliary_masters, auxiliary_gains, .. } = state;
        for auxiliary_index in 0..4 {
            let target_gain = auxiliary_masters[auxiliary_index].gain();
            let mut gain = auxiliary_gains[auxiliary_index];
            for sample in buses[2][auxiliary_index].iter_mut() {
                gain += (target_gain - gain) * self.step;
                *sample *= gain;
            }
            auxiliary_gains[auxiliary_index] = gain;
        }
    }

    /// Writes the block to the three transmitters, then each SUB and auxiliary on its own summing output, while a signal
    /// is routed to it.
    fn write_block(&mut self, buses: &[Vec<Vec<f64>>; 3], place: u64) {
        for (transmitter, bus) in self.transmitters.iter().zip(buses) {
            wbs_mxl::write_planar_at(transmitter, place, bus);
        }
        sync_summing_outputs();
        let summing_flows = lock(rack()).summing_outputs.clone();
        for (output_index, output_slot) in summing_flows.iter().enumerate() {
            if let Some(summing_flow) = output_slot {
                let bus_signal = if output_index < SUBS { &buses[1][output_index] } else { &buses[2][output_index - SUBS] };
                wbs_mxl::write_planar_at(summing_flow, place, std::slice::from_ref(bus_signal));
            }
        }
    }
}

/// Runs the rack: it opens the inputs and the returns, reads a block, mixes the strips and the sub-groups, and writes
/// the buses. It never returns.
///
/// Why: the mix must run all the time, also while no face shows it. An input that gives audio in real time is the clock
/// (wbs_rackio lead.rs); without one, the wall clock is the clock.
pub(crate) fn worker() {
    // Real-time first: a 1 millisecond loop must not wait behind the load (Ward-Beck-Audio-Tap#34).
    let _ = wbs_rackio::rt::promote(wbs_rackio::rt::PRIO);
    let mut worker = Worker::new();
    loop {
        let rest = worker.pass();
        std::thread::sleep(rest);
    }
}

/// The unit tests of the worker: the last known name of a flow, the place of each block, and the gain ramps.
#[cfg(test)]
mod tests {
    use super::{block_frames, keep_name, ramp, ramp_sensitivity, COEFFICIENT_COUNT, RATE};
    use std::time::{Duration, Instant};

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
            assert!(place + frame_count as u64 <= media_now + RATE as u64 * wbs_mxl::HOLD_MS / 1000, "block {step_index} more than 40 ms ahead");
            end = Some(place + frame_count as u64);
            have -= frame_count;
        }
    }

    /// A coefficient goes the same part of the way in each frame, and the next block goes on from where this one ended.
    #[test]
    fn a_gain_ramps_to_its_target_across_blocks() {
        let mut current = [0.0; COEFFICIENT_COUNT];
        let targets = [1.0; COEFFICIENT_COUNT];
        let first = ramp(&mut current, &targets, 0.5, 2);
        assert_eq!(first, vec![[0.5; COEFFICIENT_COUNT], [0.75; COEFFICIENT_COUNT]]);
        assert_eq!(current, [0.75; COEFFICIENT_COUNT]);
        let second = ramp(&mut current, &targets, 0.5, 1);
        assert_eq!(second, vec![[0.875; COEFFICIENT_COUNT]]);
        assert_eq!(current, [0.875; COEFFICIENT_COUNT]);
    }

    /// SENSITIVITY goes in equal steps and reaches the new gain on the last frame of the block.
    #[test]
    fn sensitivity_ramps_across_the_block() {
        assert_eq!(ramp_sensitivity(&[1.0, 1.0, 1.0, -1.0], 1.0, 3.0, 4), vec![1.5, 2.0, 2.5, -3.0]);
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
}
