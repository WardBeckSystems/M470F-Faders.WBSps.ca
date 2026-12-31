// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The worker thread of the rack: it reads a block from each input and each insert return, mixes the strips and the
//! sub-groups, and writes the three transmitters and the summing outputs.
//!
//! Why a separate file: the thread is one job, apart from the API (Application Programming Interface, lib.rs) and the gain laws (mix.rs). lib.rs starts
//! `worker` from `start`.

use crate::inserts::{set_insert_label, Slot};
use crate::auxiliary::{add_send, as_surround, mono_fold, send_matrix, SendMatrix};
use crate::{apply, auxiliary_widths, AuxiliarySend, AUXILIARIES, FIRST_AUXILIARY_COEFFICIENT, summing_output, summing_outputs_wanted, fold, rack, sensitivity_to_gain, Rack, GROUPS, INSERT_NAME, COEFFICIENT_COUNT, OUTPUTS, RAMP_SECONDS, RATE, REVISION, STRIPS, SUBS, TALK, INSERT_SLOTS};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::block_loop::{self, BlockWorker, Every, Seen};
use wbs_rackio::pace::{loud64, Pace, MIXER_REST};
use wbs_rackio::{lock, peaks, Reader, MAXIMUM_BLOCK, MAXIMUM_CHANNELS, RING_SECONDS};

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

/// The two clocks that the worker reads. Why: a test gives its own, so that a run gives the same blocks each time.
#[derive(Clone, Copy)]
struct Clocks {
    now: fn() -> Instant,
    /// The media clock, in samples at the rate given.
    media_now: fn(u32) -> u64,
}

/// The clocks of the running rack.
const RUNNING_CLOCKS: Clocks = Clocks { now: Instant::now, media_now: wbs_mxl::media_now };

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
    fn new(flow_source: &str, now: Instant) -> Input {
        Input { source: flow_source.to_string(), reader: None, cursor: 0, head: None, moved: now }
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
    fn alive(&mut self, now: Instant) -> bool {
        let Some(reader) = &self.reader else { return false };
        let head = reader.head();
        if head != self.head {
            self.head = head;
            self.moved = now;
        }
        head.is_some() && now.saturating_duration_since(self.moved) < Duration::from_millis(300)
    }
    /// Gives the number of new frames (at most `MAXIMUM_BLOCK`). When the reader is too far behind, it jumps ahead.
    ///
    /// Why: the worker reads only what came since the last block. A closed flow lets the reader go.
    fn avail(&mut self) -> usize {
        let Some(reader) = &self.reader else { return 0 };
        let Some(head) = reader.head() else {
            self.reader = None;
            return 0;
        };
        let ring_length = reader.ring_length().max(1);
        let mut available = (head + ring_length - self.cursor) % ring_length;
        if available > MAXIMUM_BLOCK {
            self.cursor = (head + ring_length - MAXIMUM_BLOCK) % ring_length;
            available = MAXIMUM_BLOCK;
        }
        available
    }
    /// Lets all but the newest `n` frames go. Why: what waited in an input while it was not the clock is old audio.
    fn keep(&mut self, frame_count: usize) {
        if let Some((head, ring_length)) = self.reader.as_ref().and_then(|current_reader| current_reader.head().map(|current_head| (current_head, current_reader.ring_length().max(1)))) {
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
        let ring_length = reader.ring_length().max(1);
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
    let widths = auxiliary_widths(&state.groups);
    for (output_index, wanted) in want.iter().enumerate() {
        let width = if output_index < SUBS { 1 } else { widths[output_index - SUBS] };
        // A new width: close the old flow, so that it is made again below.
        if state.summing_outputs[output_index].as_ref().is_some_and(|flow| flow.channel_count != width) {
            if let Some(flow) = state.summing_outputs[output_index].take() {
                wbs_mxl::unregister_flow(&flow.flow_id);
                flow.close();
            }
        }
        match (*wanted, state.summing_outputs[output_index].is_some()) {
            (true, false) => {
                let (id, output_label) = summing_output(output_index);
                let media_engine = engine();
                let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), &id, &output_label, RATE, width, RATE as usize * RING_SECONDS, 256, "rack"));
                wbs_mxl::register_flow(flow.clone());
                wbs_log::information("faders", &format!("summing output {id} ({output_label}) made"));
                state.summing_outputs[output_index] = Some(flow);
            }
            (false, true) => {
                if let Some(flow) = state.summing_outputs[output_index].take() {
                    wbs_mxl::unregister_flow(&flow.flow_id);
                    flow.close();
                    wbs_log::information("faders", &format!("summing output {} closed (nothing routed to it)", flow.flow_id));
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
        let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), id, label, RATE, channels, RATE as usize * RING_SECONDS, 256, "rack"));
        wbs_mxl::register_flow(flow.clone());
        wbs_log::information("faders", &format!("writing {id} ({channels} ch)"));
        state.outputs[output_index] = Some(flow.clone());
        flow
    })
}

/// Gives the frames to mix in this block: what the clock input gives (wbs_rackio lead.rs), but no more than keeps
/// the outputs within `HOLD_MILLISECONDS` (40 milliseconds) of the clock's `now_m` (`ClockedWriter::room`). The rest waits in the input.
///
/// Why: an input that came in a burst (a writer that rests 20 milliseconds on silence) put the head of the outputs more than
/// 50 milliseconds ahead of the clock; the flow set it back, 9 … 20 milliseconds behind where it was, and every intercom reader of
/// FADERS auxiliary 1 … 4 held each time (Tap #62: 114 holds overnight).
fn block_frames(lead: &mut wbs_rackio::lead::Lead, clock: &wbs_mxl::ClockedWriter, available: &[Option<usize>], media_now: u64, now: Instant) -> usize {
    lead.frames(available, MAXIMUM_BLOCK.min(clock.room(media_now, RATE)), now)
}

/// The three output buses of one block: the masters, the SUBs and the auxiliaries, each a list of channels.
type Buses = [Vec<Vec<f64>>; 3];

/// The AUXILIARY buses at their widths (2 or 6 channels): bus, channel, frame.
type AuxiliaryBuses = Vec<Vec<Vec<f64>>>;

/// Adds one source into each AUXILIARY bus that it sends to. `rows` are the ramped coefficients of the block (their
/// auxiliary entries are the send gains), `places` where each send sits now, `strip_pan` the PAN that a send follows.
fn send_to_auxiliaries(source: &[Vec<f64>], sends: &[AuxiliarySend; AUXILIARIES], places: &mut [(f64, f64); AUXILIARIES], strip_pan: f64, rows: &[[f64; COEFFICIENT_COUNT]], buses: &mut AuxiliaryBuses) {
    let mut levels = vec![0.0; rows.len()];
    for (auxiliary_index, (send, bus)) in sends.iter().zip(buses).enumerate() {
        let target = (send.pan.unwrap_or(strip_pan), send.rear);
        let before = std::mem::replace(&mut places[auxiliary_index], target);
        for (level, row) in levels.iter_mut().zip(rows) {
            *level = row[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index];
        }
        if levels.iter().all(|level| *level == 0.0) {
            continue;
        }
        let matrix = |place: (f64, f64)| -> SendMatrix { send_matrix(source.len(), bus.len(), place.0, place.1) };
        let (from, to) = (matrix(before), matrix(target));
        add_send(source, bus, &from, &to, &levels);
    }
}

/// One block that the worker mixes now.
struct Block {
    /// The place of the block in every output, on the TAI (International Atomic Time) media clock.
    place: u64,
    frame_count: usize,
    /// The channels of each input: the strips, then the sub-groups. An input that is not open has none.
    inputs: Vec<Vec<Vec<f64>>>,
}

/// What the worker thread keeps from one pass to the next.
///
/// Why: `pass` (wbs_rackio `BlockWorker`) does one block and comes back, so a test can drive the mix one pass at a time.
struct Worker {
    clocks: Clocks,
    seen_revision: Seen,
    inputs: Vec<Input>,
    /// The returns of the inserts (equaliser, COMPRESSOR, INSERT): `INSERT_SLOTS` in a row for each strip, then for each
    /// sub-group, so the return of slot `slot` of strip `strip` is at strip * INSERT_SLOTS + slot, and that of sub-group
    /// `group` at (STRIPS + group) * INSERT_SLOTS + slot. The flow is "" while the insert is out.
    returns: Vec<Input>,
    /// Opens the inputs and the returns that are not open, at most once a second.
    tries: Every,
    lead: wbs_rackio::lead::Lead,
    /// The place of each block in the outputs, on the TAI (International Atomic Time) media clock. Why: every output, send and summing output of
    /// the bucket gets the block at the same place, and no place goes back (Tap #62).
    clock: wbs_mxl::ClockedWriter,
    /// The part of the way to its target that a ramped gain goes in one frame.
    step: f64,
    transmitters: [Arc<MxlFlow>; 3],
    /// The AUXILIARY buses of the last block, for their summing outputs.
    auxiliaries: AuxiliaryBuses,
    /// Talk into the auxiliary buses from the matrix of the INTERCOM (user, 2026-12-09: "I would like to be able to talk to
    /// the auxiliary busses from the matrix"). The auxiliary 1 … 4 crosspoints of COMS, wbs-coms-aux<n>, are added into each auxiliary
    /// before its M479.
    talk: Vec<Input>,
    /// Opens the talk flows that are not open, at most once a second.
    talk_tries: Every,
    /// The pace: 2 milliseconds while sound comes in or goes out, 20 milliseconds once all was silent for 4 s (Ward-Beck-Audio-Tap#38).
    /// Why: with nothing routed the bucket mixed silence 450 times a second, 11 % of one core on an idle Tap.
    pace: Pace,
}

impl Worker {
    /// Makes the worker with no input open yet, and the three transmitters.
    fn new(clocks: Clocks) -> Worker {
        let now = (clocks.now)();
        Worker {
            clocks,
            seen_revision: Seen::new(),
            inputs: Vec::new(),
            returns: (0..(STRIPS + GROUPS) * INSERT_SLOTS).map(|_| Input::new("", now)).collect(),
            tries: Every::new(Duration::from_secs(1)),
            lead: wbs_rackio::lead::Lead::new(RATE, now),
            clock: wbs_mxl::ClockedWriter::default(),
            step: 1.0 - (-1.0 / (RAMP_SECONDS * RATE as f64)).exp(),
            transmitters: ensure_outputs(),
            auxiliaries: Vec::new(),
            talk: (1..=4).map(|auxiliary_number| Input::new(&format!("wbs-coms-aux{auxiliary_number}"), now)).collect(),
            talk_tries: Every::new(Duration::from_secs(1)),
            pace: Pace::new(now, Duration::from_millis(2), MIXER_REST),
        }
    }

    /// Opens the talk flows of the INTERCOM, at most once a second, and tells which are read.
    fn open_talk(&mut self) {
        if !self.talk.iter().any(|talk_input| talk_input.reader.is_none()) || !self.talk_tries.due((self.clocks.now)()) {
            return;
        }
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

    /// After a change by the user (a new revision): takes the flows that the inputs and the returns have now.
    fn follow_settings(&mut self) {
        if !self.seen_revision.changed(&REVISION) {
            return;
        }
        let now = (self.clocks.now)();
        self.pace.wake(now); // a change by the user runs at the short pace at once
        // The inputs of the strips, then of the sub-groups (sub-group `group` at STRIPS + group).
        let wanted_flows: Vec<String> = { let state = lock(rack()); state.strips.iter().map(|strip| strip.flow.clone()).chain(state.groups.iter().map(|group| group.flow.clone())).collect() };
        if self.inputs.len() != wanted_flows.len() {
            self.inputs = wanted_flows.iter().map(|flow| Input::new(flow, now)).collect();
        }
        for (input, wanted) in self.inputs.iter_mut().zip(&wanted_flows) {
            if input.source != *wanted {
                *input = Input::new(wanted, now);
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
                *input = Input::new(wanted, now);
            }
        }
        self.tries.now();
        if wanted_flows.iter().all(String::is_empty) {
            lock(rack()).error.clear();
        }
    }

    /// A flow was made again: lets it go before a read. `open_missing` opens it again.
    fn release_replaced(&mut self) {
        let now = (self.clocks.now)();
        for input in self.inputs.iter_mut().chain(self.returns.iter_mut()) {
            if input.replaced() {
                *input = Input::new(&input.source.clone(), now);
                self.tries.now();
            }
        }
    }

    /// Opens the returns and the inputs that have a flow and are not open, at most once a second, and keeps what is
    /// wrong for the face.
    fn open_missing(&mut self) {
        let missing = |input: &Input| !input.source.is_empty() && input.reader.is_none();
        let any_missing = self.inputs.iter().any(missing) || self.returns.iter().any(missing);
        if any_missing && self.tries.due((self.clocks.now)()) {
            let mut problems = self.open_returns();
            let named = self.open_inputs(&mut problems);
            lock(rack()).error = problems.join("; ");
            if named {
                crate::store::save(); // the name stays beside its flow for the day that the source is gone
            }
        } else if !any_missing {
            let mut state = lock(rack());
            if !state.error.is_empty() && !state.error.contains("Hz") {
                state.error.clear();
            }
        }
    }

    /// Opens the returns of the inserts. Gives what is wrong with those that stay shut.
    fn open_returns(&mut self) -> Vec<String> {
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
        problems
    }

    /// Opens the inputs of the strips and the sub-groups, and adds what is wrong to `problems`. Gives true when a
    /// name of a source changed.
    fn open_inputs(&mut self, problems: &mut Vec<String>) -> bool {
        let mut named = false;
        for (input_index, input) in self.inputs.iter_mut().enumerate() {
            if input.source.is_empty() || input.reader.is_some() {
                continue;
            }
            let owner_name = if input_index < STRIPS { format!("CH {}", input_index + 1) } else { format!("SUB-GROUP {}", input_index - STRIPS + 1) };
            match Reader::open(&input.source) {
                Some(opened) if (1..=MAXIMUM_CHANNELS).contains(&opened.channels()) => {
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
                Some(opened) => problems.push(format!("{owner_name}: {} channels (1 … {MAXIMUM_CHANNELS})", opened.channels())),
                None => problems.push(format!("{owner_name}: {} not found", input.source)),
            }
        }
        named
    }

    /// Gives the block that is due now, read from the inputs, or None when there is nothing to mix yet.
    ///
    /// The clock: an input that gives frames in real time, else the wall clock (wbs_rackio lead.rs). Why not the first
    /// open input: channel 1 can be the equaliser of our own sub-group, and then the bucket waited for itself (2026-12-16).
    fn next_block(&mut self) -> Option<Block> {
        let available: Vec<Option<usize>> = self.inputs.iter_mut().map(|input| if input.reader.is_some() { Some(input.avail()) } else { None }).collect();
        let clock_before = self.lead.at();
        let media_now = (self.clocks.media_now)(RATE);
        let frame_count = block_frames(&mut self.lead, &self.clock, &available, media_now, (self.clocks.now)());
        if let Some(clock_input) = self.lead.at().filter(|_| self.lead.at() != clock_before) {
            self.inputs[clock_input].keep(frame_count);
        }
        if frame_count == 0 {
            return None;
        }
        let place = self.clock.place(media_now, frame_count, RATE);
        let inputs = self
            .inputs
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
            .collect();
        Some(Block { place, frame_count, inputs })
    }

    /// Mixes one block onto the buses, under one lock of the rack: the strips, the sub-groups, the talk, the auxiliary
    /// masters, and the meters of the buses.
    fn mix(&mut self, block: &Block) -> Buses {
        let mut buses: Buses = std::array::from_fn(|bus_index| vec![vec![0.0; block.frame_count]; OUTPUTS[bus_index].2]);
        let mut state = lock(rack());
        let mut auxiliaries: AuxiliaryBuses = auxiliary_widths(&state.groups).iter().map(|width| vec![vec![0.0; block.frame_count]; *width]).collect();
        self.mix_strips(&mut state, block, &mut buses, &mut auxiliaries);
        self.mix_groups(&mut state, block, &mut buses, &mut auxiliaries);
        self.add_talk(block.frame_count, &mut auxiliaries);
        apply_auxiliary_masters(&mut state, self.step, &mut auxiliaries);
        buses[2] = auxiliaries.iter().map(|bus| mono_fold(bus, block.frame_count)).collect();
        self.auxiliaries = auxiliaries;
        let bus_peak = &mut state.bus_peak;
        for (bus_index, bus) in buses.iter().enumerate() {
            let levels: Vec<Vec<f32>> = bus.iter().map(|channel| channel.iter().map(|sample| *sample as f32).collect()).collect();
            peaks(&levels, &mut bus_peak[bus_index]);
        }
        buses
    }

    /// The strips: the gains ramped, SENSITIVITY, the inserts, the meter, and onto the buses.
    fn mix_strips(&mut self, state: &mut Rack, block: &Block, buses: &mut Buses, auxiliaries: &mut AuxiliaryBuses) {
        let frame_count = block.frame_count;
        let any_solo = state.strips.iter().any(|strip| strip.solo);
        let Rack { strips, sends, group_control_amplifiers: gcas, .. } = state;
        for (strip_index, input) in block.inputs.iter().take(STRIPS).enumerate() {
            let strip = &mut strips[strip_index];
            let amplifier_gain = crate::group_control_amplifier_gain(gcas, strip);
            let targets = strip.coefficients_with_amplifier(any_solo, amplifier_gain);
            if input.is_empty() {
                // No flow is assigned (or no audio comes): no DSP (Digital Signal Processing). The gains go to their targets for the next audio.
                strip.coefficients = targets;
                strip.peak.clear();
                continue;
            }
            let rows = ramp_rows(&mut strip.coefficients, &targets, self.step, frame_count);
            // SENSITIVITY (ramped across the block), at the width of the strip.
            let (gain_before, gain_after) = (strip.sensitivity_gain, sensitivity_to_gain(strip.sensitivity_decibels));
            strip.sensitivity_gain = gain_after;
            let width = if strip.stereo { 2 } else { 1 };
            let mut signal: Vec<Vec<f64>> = (0..width)
                .map(|channel_index| {
                    let source_channel = input.get(channel_index).unwrap_or(&input[0]);
                    source_channel.iter().enumerate().map(|(frame_index, sample)| sample * (gain_before + (gain_after - gain_before) * (frame_index + 1) as f64 / frame_count as f64)).collect()
                })
                .collect();
            let switched = [strip.inserts[0], strip.inserts[1], strip.point];
            let now = (self.clocks.now)();
            let returns = &mut self.returns[strip_index * INSERT_SLOTS..][..INSERT_SLOTS];
            run_inserts(switched, &sends[strip_index], returns, block.place, now, &mut signal);
            let left = &signal[0];
            let right = if width > 1 { &signal[1] } else { &signal[0] };
            let post_gain = strip.post() * amplifier_gain;
            let metered: Vec<Vec<f32>> = if strip.stereo { vec![left.iter().map(|sample| (sample * post_gain) as f32).collect(), right.iter().map(|sample| (sample * post_gain) as f32).collect()] } else { vec![left.iter().map(|sample| (sample * post_gain) as f32).collect()] };
            peaks(&metered, &mut strip.peak);
            apply(left, right, &rows, buses);
            send_to_auxiliaries(&signal, &strip.auxiliary_sends, &mut strip.auxiliary_places, strip.pan, &rows, auxiliaries);
        }
    }

    /// The sub-groups (M473): each sub-group adds the SUB of the console with the same number here, in the same block (no flow, no network),
    /// and its own flow if one is patched. It folds to stereo and goes at its level onto the masters and (mono)
    /// the auxiliaries.
    fn mix_groups(&mut self, state: &mut Rack, block: &Block, buses: &mut Buses, auxiliaries: &mut AuxiliaryBuses) {
        let frame_count = block.frame_count;
        let Rack { groups, sends, .. } = state;
        for (group_index, input) in block.inputs.iter().skip(STRIPS).enumerate() {
            let Some(group) = groups.get_mut(group_index) else { continue };
            let targets = group.coefficients();
            // The gains ramp to their targets. Why skip work: eight groups ramped 18 gains and summed onto every bus
            // over every frame of silence, most of an idle bucket's cost (Tap #38). Settled gains (within 1e-9:
            // the ramp only nears its target) need no ramp, and a silent block adds nothing (`apply` below).
            let settled = group.coefficients.iter().zip(&targets).all(|(current, target)| (current - target).abs() < 1e-9);
            let ramp: Option<Vec<[f64; COEFFICIENT_COUNT]>> = if settled {
                group.coefficients = targets;
                None
            } else {
                Some(ramp_rows(&mut group.coefficients, &targets, self.step, frame_count))
            };
            let sub = buses[1][group_index].clone();
            // A flow wider than stereo goes to the auxiliaries as 5.1, before the inserts (they are stereo).
            let surround = (input.len() > 2).then(|| {
                let mut wide = as_surround(input, frame_count);
                for channel in wide.iter_mut().take(2) {
                    channel.iter_mut().zip(&sub).for_each(|(sample, sub_sample)| *sample += sub_sample);
                }
                wide
            });
            let post_gain = group.post();
            let (left, right) = if input.is_empty() {
                peaks(&[sub.iter().map(|sample| (sample * post_gain) as f32).collect()], &mut group.peak);
                (sub.clone(), sub)
            } else {
                let metered: Vec<Vec<f32>> = input.iter().map(|channel| channel.iter().map(|sample| (sample * post_gain) as f32).collect()).collect();
                peaks(&metered, &mut group.peak);
                let (mut left_sum, mut right_sum) = fold(input, frame_count);
                for frame_index in 0..frame_count {
                    left_sum[frame_index] += sub[frame_index];
                    right_sum[frame_index] += sub[frame_index];
                }
                (left_sum, right_sum)
            };
            // Its inserts, on the folded stereo before its level.
            let mut stereo_signal = vec![left, right];
            let switched = [group.inserts[0], group.inserts[1], group.point];
            let now = (self.clocks.now)();
            let returns = &mut self.returns[(STRIPS + group_index) * INSERT_SLOTS..][..INSERT_SLOTS];
            run_inserts(switched, &sends[STRIPS + group_index], returns, block.place, now, &mut stereo_signal);
            if loud64(&stereo_signal) || surround.as_deref().is_some_and(loud64) {
                let rows = ramp.unwrap_or_else(|| vec![targets; frame_count]);
                apply(&stereo_signal[0], &stereo_signal[1], &rows, buses);
                // SUB alone or a mono flow is a mono source; a stereo flow stays stereo.
                let source = match surround {
                    Some(wide) => wide,
                    None if input.len() < 2 => vec![stereo_signal[0].clone()],
                    None => stereo_signal,
                };
                send_to_auxiliaries(&source, &group.auxiliary_sends, &mut group.auxiliary_places, 0.0, &rows, auxiliaries);
            }
        }
    }

    /// The talk of the INTERCOM into each auxiliary (before its master).
    fn add_talk(&mut self, frame_count: usize, auxiliaries: &mut AuxiliaryBuses) {
        let now = (self.clocks.now)();
        for (auxiliary_index, talk_input) in self.talk.iter_mut().enumerate() {
            if talk_input.replaced() {
                *talk_input = Input::new(&talk_input.source.clone(), now);
                TALK[auxiliary_index].store(false, Ordering::Relaxed);
                continue;
            }
            if talk_input.reader.is_none() {
                continue;
            }
            let available_frames = talk_input.avail().min(frame_count);
            if let Some(talk_channel) = talk_input.take(available_frames).into_iter().next() {
                let bus = &mut auxiliaries[auxiliary_index];
                let matrix = send_matrix(1, bus.len(), 0.0, 0.0);
                let mut source = talk_channel;
                source.resize(frame_count, 0.0);
                add_send(std::slice::from_ref(&source), bus, &matrix, &matrix, &vec![1.0; frame_count]);
            }
        }
    }

    /// Writes the three transmitters, then each SUB and auxiliary on its own summing output, while a signal is routed
    /// to it.
    fn write_outputs(&mut self, place: u64, buses: &Buses) {
        for (transmitter, bus) in self.transmitters.iter().zip(buses) {
            wbs_mxl::write_planar_at(transmitter, place, bus);
        }
        sync_summing_outputs();
        let summing_flows = lock(rack()).summing_outputs.clone();
        for (output_index, output_slot) in summing_flows.iter().enumerate() {
            if let Some(summing_flow) = output_slot {
                if output_index < SUBS {
                    wbs_mxl::write_planar_at(summing_flow, place, std::slice::from_ref(&buses[1][output_index]));
                } else if let Some(bus) = self.auxiliaries.get(output_index - SUBS).filter(|bus| bus.len() == summing_flow.channel_count) {
                    wbs_mxl::write_planar_at(summing_flow, place, bus);
                }
            }
        }
    }
}

impl BlockWorker for Worker {
    const SLEEPS_WITH_THE_TAP: bool = true;

    /// Starts from now, with each input at its head. Why: what came while the Tap slept is old audio.
    fn resume(&mut self) {
        self.lead.reset((self.clocks.now)());
        for input in self.inputs.iter_mut().chain(self.returns.iter_mut()).chain(self.talk.iter_mut()) {
            if let Some(reader) = &input.reader {
                input.cursor = reader.head().unwrap_or(input.cursor);
            }
        }
    }

    /// Follows the settings, lets the flows that were made again go, and opens what is missing.
    fn rewire(&mut self) {
        self.open_talk();
        self.follow_settings();
        self.release_replaced();
        self.open_missing();
    }

    /// Mixes the block that is due and writes the buses. Gives the time to wait before the next pass.
    fn mix_block(&mut self) -> Duration {
        let Some(block) = self.next_block() else {
            return block_loop::wait_without_a_block(&self.pace);
        };
        let buses = self.mix(&block);
        // Sound in a strip, a sub-group or out on a bus keeps the short pace (the talk and the returns end on a bus).
        let heard = block.inputs.iter().any(|input| loud64(input)) || buses.iter().any(|bus| loud64(bus));
        self.write_outputs(block.place, &buses);
        self.pace.after(heard, (self.clocks.now)())
    }
}

/// Ramps each coefficient to its target, one frame at a time. Gives the coefficients of every frame and leaves those
/// of the last frame in `current`.
fn ramp_rows(current: &mut [f64; COEFFICIENT_COUNT], targets: &[f64; COEFFICIENT_COUNT], step: f64, frame_count: usize) -> Vec<[f64; COEFFICIENT_COUNT]> {
    let mut rows = vec![[0.0; COEFFICIENT_COUNT]; frame_count];
    for row in rows.iter_mut() {
        for coefficient_index in 0..COEFFICIENT_COUNT {
            current[coefficient_index] += (targets[coefficient_index] - current[coefficient_index]) * step;
        }
        *row = *current;
    }
    rows
}

/// The inserts of a strip or a sub-group: Equaliser, then COMPRESSOR, then the INSERT point. The signal goes out on the
/// send and comes back from the module or the ROUTER return, at the same width. It stays dry if the module does not run
/// or nothing is routed there.
fn run_inserts(switched: [bool; INSERT_SLOTS], sends: &[Option<Arc<MxlFlow>>; INSERT_SLOTS], returns: &mut [Input], place: u64, now: Instant, signal: &mut Vec<Vec<f64>>) {
    for slot in 0..INSERT_SLOTS {
        if !switched[slot] {
            continue;
        }
        let Some(send) = &sends[slot] else { continue };
        wbs_mxl::write_planar_at(send, place, signal);
        let insert_return = &mut returns[slot];
        if insert_return.alive(now) {
            let (width, frame_count) = (signal.len(), signal[0].len());
            let available_frames = insert_return.avail().min(frame_count);
            let mut returned = insert_return.take(available_frames);
            if returned.is_empty() {
                continue;
            }
            for channel in &mut returned {
                channel.resize(frame_count, 0.0);
            }
            *signal = (0..width).map(|channel_index| returned.get(channel_index).unwrap_or(&returned[0]).clone()).collect();
        }
    }
}

/// The auxiliary masters (M479), ramped.
fn apply_auxiliary_masters(state: &mut Rack, step: f64, buses: &mut AuxiliaryBuses) {
    let Rack { auxiliary_masters, auxiliary_gains, .. } = state;
    for (auxiliary_index, bus) in buses.iter_mut().enumerate() {
        let target_gain = auxiliary_masters[auxiliary_index].gain();
        let start_gain = auxiliary_gains[auxiliary_index];
        for channel in bus.iter_mut() {
            let mut gain = start_gain;
            for sample in channel.iter_mut() {
                gain += (target_gain - gain) * step;
                *sample *= gain;
            }
            auxiliary_gains[auxiliary_index] = gain;
        }
    }
}

/// Runs the rack on this thread, in the loop that the audio workers share (wbs_rackio `block_loop`): it opens the inputs
/// and the returns, reads a block, mixes the strips and the sub-groups, and writes the buses. It never returns.
///
/// Why: the mix must run all the time, also while no face shows it. An input that gives audio in real time is the clock
/// (wbs_rackio lead.rs); without one, the wall clock is the clock.
pub(crate) fn worker() {
    block_loop::run(|| Worker::new(RUNNING_CLOCKS), None);
}

/// The unit tests of the worker: the last known name of a flow, the place of each block, and one pass, sample by sample.
#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;

/// The recorded blocks of a run that is the same each time.
#[cfg(test)]
#[path = "recording_tests.rs"]
mod recording_tests;
