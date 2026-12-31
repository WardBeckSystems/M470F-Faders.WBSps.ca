// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The worker thread of the rack: it reads a block from each input and each insert return, mixes the strips and the
//! sub-groups, and writes the three transmitters, the two listen transmitters and the summing outputs.
//!
//! The thread opens no file and allocates nothing once it runs: the opener thread (wbs_rackio opener.rs, clerk.rs) opens
//! and closes the inputs and makes the summing outputs, and each buffer stays from pass to pass
//! (WardBeckSystems/WBSps.ca-Site-building-tools#64; allocation_tests.rs is the proof).
//!
//! Why a separate file: the thread is one job, apart from the API (Application Programming Interface, lib.rs) and the gain laws (mix.rs). lib.rs starts
//! `worker` from `start`.

use crate::auxiliary::{add_send, as_surround, mono_fold, send_matrix, SendMatrix, WIDEST};
use crate::clerk::{summing_outputs_are_right, FadersClerk, FIRST_FEED, FIRST_RETURN, FIRST_TALK, INPUTS, PLACES, RETURNS, TALKS};
use crate::inserts::Slot;
use crate::listen::{add_listen, listen_gains, note_listening, LISTEN_OUTPUTS};
use crate::mix::fold_frame;
use crate::tracks::{TrackBusses, FEEDS};
use crate::{apply, auxiliary_widths, rack, sensitivity_to_gain, AuxiliarySend, Rack, Strip, AFTER_FADER_SLOT, AUXILIARIES, BEFORE_FADER_ORDER, BEFORE_FADER_SLOT, COEFFICIENT_COUNT, FIRST_AUXILIARY_COEFFICIENT, INSERT_SLOTS, OUTPUTS, RAMP_SECONDS, RATE, REVISION, STRIPS, SUBS, TALK};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::block_loop::{self, BlockWorker, Seen};
use wbs_rackio::opener::Opener;
use wbs_rackio::pace::{loud, loud64, Pace, MIXER_REST};
use wbs_rackio::{hold_peak, lock, Buffers, HeldReader, MAXIMUM_BLOCK, RING_SECONDS};

/// The two clocks that the worker reads. Why: a test gives its own, so that a run gives the same blocks each time.
#[derive(Clone, Copy)]
struct Clocks {
    now: fn() -> Instant,
    /// The media clock, in samples at the rate given.
    media_now: fn(u32) -> u64,
}

/// The clocks of the running rack.
const RUNNING_CLOCKS: Clocks = Clocks { now: Instant::now, media_now: wbs_mxl::media_now };

/// One input of the worker. The opener has the name of its flow.
struct Input {
    reader: Option<HeldReader>,
    /// The reader holds the block of this pass.
    has_block: bool,
    /// The opener thread opens the flow now.
    is_waiting: bool,
    /// The last head that the reader saw, and the time when it last moved.
    head: Option<usize>,
    moved: Instant,
}

impl Input {
    /// Makes an input that is not open.
    fn new(now: Instant) -> Input {
        Input { reader: None, has_block: false, is_waiting: false, head: None, moved: now }
    }
    /// Takes an opened reader, and gives the one before it back.
    fn hold(&mut self, reader: HeldReader, now: Instant) -> Option<HeldReader> {
        (self.has_block, self.head, self.moved) = (false, None, now);
        self.reader.replace(reader)
    }
    /// Lets the reader go when its writer closed the flow or made it again (for example, a rack module made its output
    /// again at another width).
    fn give_up_replaced(&mut self) -> Option<HeldReader> {
        self.has_block = false;
        self.reader.take_if(|reader| reader.is_let_go())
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
    /// Why: the worker reads only what came since the last block.
    fn available(&mut self) -> usize {
        self.reader.as_mut().and_then(HeldReader::available).unwrap_or(0)
    }
    /// Reads the new frames of each channel, at most `frame_count`, with silence up to `frame_count` (no channels when
    /// the flow is not open or was made again). Why: the worker mixes one block at a time.
    fn take(&mut self, frame_count: usize) -> &[Vec<f32>] {
        let available_frames = self.available().min(frame_count);
        // Do not read a flow that the engine made again after it opened. A read of the old (closed) flow makes its
        // files again at the old size under the new writer (a rack module that makes its output again: SIGBUS in its
        // worker). The check is immediately before the read, so that the time window is as small as possible.
        self.has_block = self.reader.as_ref().is_some_and(|reader| !reader.is_let_go());
        match &mut self.reader {
            Some(reader) if self.has_block => reader.read(available_frames, frame_count),
            _ => &[],
        }
    }
    /// Gives the block of this pass, or `silence` while the opener thread opens the flow (no channels: no flow).
    ///
    /// Why: the gains of a source that its writer makes again go on with their ramp, and its inserts go on.
    fn block_or<'block>(&'block self, silence: &'block [Vec<f32>]) -> &'block [Vec<f32>] {
        match self.block() {
            [] if self.is_waiting => silence,
            block => block,
        }
    }
    /// Gives the block of this pass (no channels: none).
    fn block(&self) -> &[Vec<f32>] {
        self.reader.as_ref().filter(|_| self.has_block).map_or(&[], HeldReader::block)
    }
}

/// Makes the three transmitters once, and gives them. Why: the router and the receivers need them before audio comes.
fn ensure_outputs() -> [Arc<MxlFlow>; 3] {
    let mut state = lock(rack());
    std::array::from_fn(|output_index| transmitter(&mut state.outputs[output_index], OUTPUTS[output_index]))
}

/// Makes the PFL (pre-fader listen) and AFL (after-fader listen) transmitters once, and gives them.
fn ensure_listen_outputs() -> [Arc<MxlFlow>; 2] {
    let mut state = lock(rack());
    std::array::from_fn(|place| transmitter(&mut state.listen_outputs[place], LISTEN_OUTPUTS[place]))
}

/// Gives the transmitter in `held`, or makes it: flow id, label, channels.
fn transmitter(held: &mut Option<Arc<MxlFlow>>, (id, label, channels): (&str, &str, usize)) -> Arc<MxlFlow> {
    if let Some(flow) = held {
        return flow.clone();
    }
    let media_engine = engine();
    let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), id, label, RATE, channels, RATE as usize * RING_SECONDS, 256, "rack"));
    wbs_mxl::register_flow(flow.clone());
    wbs_log::information("faders", &format!("writing {id} ({channels} ch)"));
    *held = Some(flow.clone());
    flow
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

/// One AUXILIARY bus: room for 5.1, and its width now (2 or 6 channels).
struct AuxiliaryBus {
    buffers: Buffers<f64>,
    width: usize,
}

impl AuxiliaryBus {
    fn channels(&self) -> &[Vec<f64>] {
        self.buffers.first(self.width)
    }
    fn channels_mutable(&mut self) -> &mut [Vec<f64>] {
        self.buffers.first_mutable(self.width)
    }
}

/// The buffers of one source on its way to the buses, used by one strip or sub-group after the other.
struct Workspace {
    /// The coefficients of each frame.
    rows: Vec<[f64; COEFFICIENT_COUNT]>,
    /// The strip (one or two channels), or the folded stereo of a sub-group.
    signal: Buffers<f64>,
    /// A sub-group wider than stereo as 5.1.
    surround: Buffers<f64>,
    /// The strip at the PFL (pre-fader listen) place, when that is before its last insert.
    before: Buffers<f64>,
    /// The send gain of each frame.
    levels: Vec<f64>,
    /// The strip after its fader, on its way through the POST FADER INSERT.
    faded: Buffers<f64>,
    /// One silent channel of the block.
    silence: Buffers<f32>,
}

/// The auxiliary sends of one strip or sub-group, for one source of its signal.
struct Sends<'a> {
    sends: &'a [AuxiliarySend; AUXILIARIES],
    /// Only the sends with this PRE-FADER setting (None: all of them).
    tap: Option<bool>,
    /// Where each send sits now.
    places: &'a mut [(f64, f64); AUXILIARIES],
    /// The PAN that a send without its own follows.
    pan: f64,
}

/// Adds one source into each AUXILIARY bus that it sends to. `rows` are the ramped coefficients of the block (their
/// auxiliary entries are the send gains). `levels` is a buffer.
fn send_to_auxiliaries(source: &[Vec<f64>], from_strip: Sends, rows: &[[f64; COEFFICIENT_COUNT]], levels: &mut Vec<f64>, buses: &mut [AuxiliaryBus]) {
    let Sends { sends, tap, places, pan: strip_pan } = from_strip;
    for (auxiliary_index, (send, bus)) in sends.iter().zip(buses).enumerate() {
        if tap.is_some_and(|before_fader| before_fader != send.before_fader) {
            continue;
        }
        let target = (send.pan.unwrap_or(strip_pan), send.rear);
        let before = std::mem::replace(&mut places[auxiliary_index], target);
        levels.clear();
        levels.extend(rows.iter().map(|row| row[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index]));
        if levels.iter().all(|level| *level == 0.0) {
            continue;
        }
        let matrix = |place: (f64, f64)| -> SendMatrix { send_matrix(source.len(), bus.width, place.0, place.1) };
        let (from, to) = (matrix(before), matrix(target));
        add_send(source, bus.channels_mutable(), &from, &to, levels);
    }
}

/// One block that the worker mixes now. Its samples are in the readers of the inputs.
#[derive(Clone, Copy)]
struct Block {
    /// The place of the block in every output, on the TAI (International Atomic Time) media clock.
    place: u64,
    frame_count: usize,
}

/// What the worker thread keeps from one pass to the next.
///
/// Why: `pass` (wbs_rackio `BlockWorker`) does one block and comes back, so a test can drive the mix one pass at a time.
struct Worker {
    clocks: Clocks,
    seen_revision: Seen,
    inputs: Vec<Input>,
    /// The returns of the inserts (equaliser, COMPRESSOR, the INSERT points): `INSERT_SLOTS` in a row for each strip, then for each
    /// sub-group, so the return of slot `slot` of strip `strip` is at strip * INSERT_SLOTS + slot, and that of sub-group
    /// `group` at (STRIPS + group) * INSERT_SLOTS + slot. No flow is wanted while the insert is out.
    returns: Vec<Input>,
    /// The thread that opens and closes the inputs, the returns and the talk (clerk.rs has the places).
    opener: Opener,
    /// The return flow of each insert, in the order of `returns`. Why: a change of the settings makes no names.
    return_names: Vec<String>,
    lead: wbs_rackio::lead::Lead,
    /// The place of each block in the outputs, on the TAI (International Atomic Time) media clock. Why: every output, send and summing output of
    /// the bucket gets the block at the same place, and no place goes back (Tap #62).
    clock: wbs_mxl::ClockedWriter,
    /// The part of the way to its target that a ramped gain goes in one frame.
    step: f64,
    transmitters: [Arc<MxlFlow>; 3],
    /// The buses of the block. The summing outputs of the auxiliaries are written from `auxiliaries`.
    buses: Buses,
    auxiliaries: Vec<AuxiliaryBus>,
    /// The PFL (pre-fader listen) and AFL (after-fader listen) transmitters and their buses of the block.
    listen_transmitters: [Arc<MxlFlow>; 2],
    listen_buses: [Vec<Vec<f64>>; 2],
    workspace: Workspace,
    /// Talk into the auxiliary buses from the matrix of the INTERCOM (user, 2026-12-09: "I would like to be able to talk to
    /// the auxiliary busses from the matrix"). The auxiliary 1 … 4 crosspoints of COMS, wbs-coms-aux<n>, are added into each auxiliary
    /// before its M479.
    talk: Vec<Input>,
    /// The direct feeds of the track busses, and the 32 track busses of the block (tracks.rs).
    feeds: Vec<Input>,
    tracks: TrackBusses,
    /// The pace: 2 milliseconds while sound comes in or goes out, 20 milliseconds once all was silent for 4 s (Ward-Beck-Audio-Tap#38).
    /// Why: with nothing routed the bucket mixed silence 450 times a second, 11 % of one core on an idle Tap.
    pace: Pace,
}

impl Worker {
    /// Makes the worker with no input open yet, and the three transmitters.
    fn new(clocks: Clocks, mut opener: Opener) -> Worker {
        let now = (clocks.now)();
        for talk_index in 0..TALKS {
            opener.want(FIRST_TALK + talk_index, &format!("wbs-coms-aux{}", talk_index + 1), now);
        }
        let inputs = |count: usize| -> Vec<Input> { (0..count).map(|_| Input::new(now)).collect() };
        let samples = || Vec::with_capacity(MAXIMUM_BLOCK);
        Worker {
            clocks,
            seen_revision: Seen::new(),
            inputs: inputs(INPUTS),
            returns: inputs(RETURNS),
            opener,
            return_names: (0..RETURNS).map(|return_index| Slot::of(return_index / INSERT_SLOTS).return_flow(return_index % INSERT_SLOTS)).collect(),
            lead: wbs_rackio::lead::Lead::new(RATE, now),
            clock: wbs_mxl::ClockedWriter::default(),
            step: 1.0 - (-1.0 / (RAMP_SECONDS * RATE as f64)).exp(),
            transmitters: ensure_outputs(),
            listen_transmitters: ensure_listen_outputs(),
            listen_buses: std::array::from_fn(|place| (0..LISTEN_OUTPUTS[place].2).map(|_| samples()).collect()),
            buses: std::array::from_fn(|bus_index| (0..OUTPUTS[bus_index].2).map(|_| samples()).collect()),
            auxiliaries: (0..AUXILIARIES).map(|_| AuxiliaryBus { buffers: Buffers::new(WIDEST), width: 2 }).collect(),
            workspace: Workspace { rows: Vec::with_capacity(MAXIMUM_BLOCK), signal: Buffers::new(2), surround: Buffers::new(WIDEST), before: Buffers::new(2), levels: samples(), faded: Buffers::new(2), silence: Buffers::new(1) },
            talk: inputs(TALKS),
            feeds: inputs(FEEDS),
            tracks: TrackBusses::new(),
            pace: Pace::new(now, Duration::from_millis(2), MIXER_REST),
        }
    }

    /// Takes the inputs that were opened since the last pass, each from its head.
    fn take_opened(&mut self) {
        let now = (self.clocks.now)();
        let Worker { opener, inputs, returns, talk, feeds, .. } = self;
        opener.meet(|place, reader| {
            let input = match place {
                FIRST_FEED.. => &mut feeds[place - FIRST_FEED],
                FIRST_TALK.. => {
                    TALK[place - FIRST_TALK].store(true, Ordering::Relaxed);
                    &mut talk[place - FIRST_TALK]
                }
                FIRST_RETURN.. => &mut returns[place - FIRST_RETURN],
                _ => &mut inputs[place],
            };
            input.hold(reader, now)
        });
    }

    /// After a change by the user (a new revision): asks for the flows that the inputs and the returns have now.
    fn follow_settings(&mut self) {
        if !self.seen_revision.changed(&REVISION) {
            return;
        }
        let now = (self.clocks.now)();
        self.pace.wake(now); // a change by the user runs at the short pace at once
        let Worker { opener, inputs, returns, return_names, feeds, .. } = self;
        let mut follow = |place: usize, input: &mut Input, wanted: &str| {
            if opener.source(place) != wanted {
                if let Some(reader) = std::mem::replace(input, Input::new(now)).reader {
                    opener.give_back(reader);
                }
                opener.want(place, wanted, now);
            }
        };
        let state = lock(rack());
        // The inputs of the strips, then of the sub-groups (sub-group `group` at STRIPS + group).
        let wanted_flows = state.strips.iter().map(|strip| &strip.flow).chain(state.groups.iter().map(|group| &group.flow));
        for (input_index, (input, wanted)) in inputs.iter_mut().zip(wanted_flows).enumerate() {
            follow(input_index, input, wanted);
        }
        for (return_index, (input, name)) in returns.iter_mut().zip(return_names).enumerate() {
            let is_wired = Slot::of(return_index / INSERT_SLOTS).wired(&state, return_index % INSERT_SLOTS);
            follow(FIRST_RETURN + return_index, input, if is_wired { name } else { "" });
        }
        for (feed_index, (input, feed)) in feeds.iter_mut().zip(&state.tracks.feeds).enumerate() {
            follow(FIRST_FEED + feed_index, input, &feed.flow);
        }
        drop(state);
        opener.ask(); // the error text follows the settings
    }

    /// Gives the readers of the flows that were made again back before a read, and wants the new ones.
    fn release_replaced(&mut self) {
        let now = (self.clocks.now)();
        let Worker { opener, inputs, returns, talk, feeds, .. } = self;
        for (place, input) in inputs.iter_mut().chain(returns).chain(talk).chain(feeds).enumerate() {
            if let Some(reader) = input.give_up_replaced() {
                *input = Input::new(now);
                opener.again(place, reader, now);
                if (FIRST_TALK..FIRST_FEED).contains(&place) {
                    TALK[place - FIRST_TALK].store(false, Ordering::Relaxed);
                }
            }
        }
    }

    /// Asks for the summing outputs that are due. Why: a flow is made with files, so the opener thread makes it.
    fn ask_for_summing_outputs(&mut self) {
        let is_right = {
            let state = lock(rack());
            summing_outputs_are_right(&state) && crate::tracks::outputs_are_right(&state)
        };
        if !is_right {
            self.opener.ask();
        }
    }

    /// Reads the block that is due now from the inputs, or gives None when there is nothing to mix yet.
    ///
    /// The clock: an input that gives frames in real time, else the wall clock (wbs_rackio lead.rs). Why not the first
    /// open input: channel 1 can be the equaliser of our own sub-group, and then the bucket waited for itself (2026-12-16).
    fn next_block(&mut self) -> Option<Block> {
        let now = (self.clocks.now)();
        let available: [Option<usize>; INPUTS] = std::array::from_fn(|input_index| {
            let input = &mut self.inputs[input_index];
            // An input that the opener thread opens now counts as an open one with no frames, so that it stays the clock.
            input.is_waiting = input.reader.is_none() && self.opener.is_waiting(input_index, now);
            (input.reader.is_some() || input.is_waiting).then(|| input.available())
        });
        let clock_before = self.lead.at();
        let media_now = (self.clocks.media_now)(RATE);
        let frame_count = block_frames(&mut self.lead, &self.clock, &available, media_now, now);
        if let Some(clock_input) = self.lead.at().filter(|_| self.lead.at() != clock_before) {
            // What waited in the input while it was not the clock is old audio.
            if let Some(reader) = &mut self.inputs[clock_input].reader {
                reader.keep(frame_count);
            }
        }
        if frame_count == 0 {
            return None;
        }
        let place = self.clock.place(media_now, frame_count, RATE);
        for input in &mut self.inputs {
            input.take(frame_count);
        }
        Some(Block { place, frame_count })
    }

    /// Mixes one block onto the buses, under one lock of the rack: the strips, the sub-groups, the talk, the auxiliary
    /// masters, and the meters of the buses.
    fn mix(&mut self, block: Block) {
        let mut state = lock(rack());
        if note_listening(&state.strips, state.solo_in_place) {
            self.opener.ask(); // its thread tells the monitor controller
        }
        for channel in self.buses.iter_mut().flatten().chain(self.listen_buses.iter_mut().flatten()) {
            channel.clear();
            channel.resize(block.frame_count, 0.0);
        }
        for (bus, width) in self.auxiliaries.iter_mut().zip(auxiliary_widths(&state.groups)) {
            bus.width = width;
            bus.buffers.silent(width, block.frame_count);
        }
        self.workspace.silence.silent(1, block.frame_count);
        self.tracks.clear(block.frame_count);
        self.mix_strips(&mut state, block);
        self.mix_groups(&mut state, block);
        self.add_talk(block.frame_count);
        apply_auxiliary_masters(&mut state, self.step, &mut self.auxiliaries);
        for (bus, mono) in self.auxiliaries.iter().zip(&mut self.buses[2]) {
            mono_fold(bus.channels(), mono);
        }
        for (bus, held) in self.buses.iter().zip(&mut state.bus_peak) {
            held_peaks(held, bus, 1.0);
        }
        for (bus, held) in self.listen_buses.iter().zip(&mut state.listen_peak) {
            held_peaks(held, bus, 1.0);
        }
        self.mix_tracks(&mut state, block.frame_count);
    }

    /// The strips: the gains ramped, SENSITIVITY, the inserts, the meter, and onto the buses.
    fn mix_strips(&mut self, state: &mut Rack, block: Block) {
        let frame_count = block.frame_count;
        let solo_in_place = state.solo_in_place;
        let any_solo = solo_in_place && state.strips.iter().any(|strip| strip.solo);
        let listen_point = state.listen_point;
        let rules = crate::before_fader_rule::rules_of(state);
        let Rack { strips, sends, group_control_amplifiers: gcas, .. } = state;
        let now = (self.clocks.now)();
        let Worker { inputs, returns, buses, auxiliaries, listen_buses, workspace, tracks, step, .. } = self;
        for (strip_index, input) in inputs.iter().take(STRIPS).enumerate() {
            let (strip, input) = (&mut strips[strip_index], input.block_or(workspace.silence.first(1)));
            let amplifier_gain = crate::group_control_amplifier_gain(gcas, strip);
            let targets = set_fader_place(strip, Solo { any_solo, solo_in_place }, amplifier_gain, &rules);
            if input.is_empty() {
                // No flow is assigned (or no audio comes): no DSP (Digital Signal Processing). The gains go to their targets for the next audio.
                strip.coefficients = targets;
                strip.listen_gains = listen_gains(strip, amplifier_gain, solo_in_place);
                strip.after_fader_gain = strip.after_fader.then(|| strip.post() * amplifier_gain);
                strip.peak.clear();
                continue;
            }
            ramp_rows(&mut strip.coefficients, &targets, *step, frame_count, &mut workspace.rows);
            let width = if strip.stereo { 2 } else { 1 };
            let signal = workspace.signal.silent(width, frame_count);
            trim(strip, input, signal);
            let switched = strip.switches();
            let returns = &mut returns[strip_index * INSERT_SLOTS..][..INSERT_SLOTS];
            // The inserts before the PFL (pre-fader listen) place, the copy that PFL takes, then the others.
            let (before_listen, after_listen) = BEFORE_FADER_ORDER.split_at(listen_point.slots_before());
            run_inserts(before_listen, switched, &sends[strip_index], returns, block.place, now, signal);
            let before = workspace.before.silent(width, frame_count);
            before.iter_mut().zip(signal.iter()).for_each(|(copy, channel)| copy.copy_from_slice(channel));
            run_inserts(after_listen, switched, &sends[strip_index], returns, block.place, now, signal);
            let post_gain = strip.post() * amplifier_gain;
            // What is after the fader, the gain that is still to go on it, and the auxiliary sends that take it.
            let (after, after_gain, tap): (&[Vec<f64>], f64, Option<bool>) = match strip.after_fader_gain {
                None => (&*signal, post_gain, None),
                Some(mut fader_gain_now) => {
                    // The POST FADER INSERT: the PRE-FADER sends take the signal from before the fader, all else what comes back.
                    send_to_auxiliaries(signal, Sends { sends: &strip.auxiliary_sends, tap: Some(true), places: &mut strip.auxiliary_places, pan: strip.pan }, &workspace.rows, &mut workspace.levels, auxiliaries);
                    let faded = workspace.faded.silent(width, frame_count);
                    apply_fader(signal, &mut fader_gain_now, post_gain, *step, faded);
                    strip.after_fader_gain = Some(fader_gain_now);
                    run_inserts(&[AFTER_FADER_SLOT], switched, &sends[strip_index], returns, block.place, now, faded);
                    (&*faded, 1.0, Some(false))
                }
            };
            held_peaks(&mut strip.peak, after, after_gain);
            apply(&after[0], &after[width - 1], &workspace.rows, buses);
            let listen_targets = listen_gains(strip, amplifier_gain, solo_in_place);
            add_listen([&before[0], &before[width - 1]], [&after[0], &after[width - 1]], &mut strip.listen_gains, &listen_targets, *step, listen_buses);
            tracks.add_strip(after, &mut strip.tracks, after_gain, strip.pan, *step);
            send_to_auxiliaries(after, Sends { sends: &strip.auxiliary_sends, tap, places: &mut strip.auxiliary_places, pan: strip.pan }, &workspace.rows, &mut workspace.levels, auxiliaries);
        }
    }

    /// The sub-groups (M473): each sub-group adds the SUB of the console with the same number here, in the same block (no flow, no network),
    /// and its own flow if one is patched. It folds to stereo and goes at its level onto the masters and (mono)
    /// the auxiliaries.
    fn mix_groups(&mut self, state: &mut Rack, block: Block) {
        let frame_count = block.frame_count;
        let rules = crate::before_fader_rule::rules_of(state);
        let Rack { groups, sends, .. } = state;
        let now = (self.clocks.now)();
        let Worker { inputs, returns, buses, auxiliaries, workspace, step, .. } = self;
        let Workspace { rows, signal, surround, levels, silence, .. } = workspace;
        for (group_index, (group, input)) in groups.iter_mut().zip(&inputs[STRIPS..]).enumerate() {
            let input = input.block_or(silence.first(1));
            let targets = group.coefficients_with_rules(&rules);
            // The gains ramp to their targets. Why skip work: eight groups ramped 18 gains and summed onto every bus
            // over every frame of silence, most of an idle bucket's cost (Tap #38). Settled gains (within 1e-9:
            // the ramp only nears its target) need no ramp, and a silent block adds nothing (`apply` below).
            let is_settled = group.coefficients.iter().zip(&targets).all(|(current, target)| (current - target).abs() < 1e-9);
            if is_settled {
                group.coefficients = targets;
            } else {
                ramp_rows(&mut group.coefficients, &targets, *step, frame_count, rows);
            }
            let sub = &buses[1][group_index];
            // A flow wider than stereo goes to the auxiliaries as 5.1, before the inserts (they are stereo).
            let is_wide = input.len() > 2;
            let surround = surround.silent(WIDEST, if is_wide { frame_count } else { 0 });
            if is_wide {
                as_surround(input, surround);
                for channel in surround.iter_mut().take(2) {
                    channel.iter_mut().zip(sub).for_each(|(sample, sub_sample)| *sample += sub_sample);
                }
            }
            let post_gain = group.post();
            if input.is_empty() {
                held_peaks(&mut group.peak, std::slice::from_ref(sub), post_gain);
            } else {
                held_peaks(&mut group.peak, input, post_gain);
            }
            // Its inserts, on the folded stereo before its level.
            let stereo_signal = signal.silent(2, frame_count);
            fold_with_sub(input, sub, stereo_signal);
            let switched = [group.inserts[0], group.inserts[1], group.point, false, false];
            let returns = &mut returns[(STRIPS + group_index) * INSERT_SLOTS..][..INSERT_SLOTS];
            run_inserts(&[0, 1, BEFORE_FADER_SLOT], switched, &sends[STRIPS + group_index], returns, block.place, now, stereo_signal);
            if loud64(stereo_signal) || loud64(surround) {
                if is_settled {
                    rows.clear();
                    rows.resize(frame_count, targets);
                }
                apply(&stereo_signal[0], &stereo_signal[1], rows, buses);
                // SUB alone or a mono flow is a mono source; a stereo flow stays stereo.
                let source = match input.len() {
                    0 | 1 => &stereo_signal[..1],
                    2 => stereo_signal,
                    _ => surround,
                };
                send_to_auxiliaries(source, Sends { sends: &group.auxiliary_sends, tap: None, places: &mut group.auxiliary_places, pan: 0.0 }, rows, levels, auxiliaries);
            }
        }
    }

    /// The direct feeds onto the track busses, then the level and CUT of each track, and the meters.
    fn mix_tracks(&mut self, state: &mut Rack, frame_count: usize) {
        let Worker { feeds, tracks, step, .. } = self;
        for (input, feed) in feeds.iter_mut().zip(&mut state.tracks.feeds) {
            tracks.add_feed(input.take(frame_count), feed, *step);
        }
        tracks.apply_masters(&mut state.tracks, *step);
        held_peaks(&mut state.tracks.peak, tracks.channels(), 1.0);
    }

    /// The talk of the INTERCOM into each auxiliary (before its master).
    fn add_talk(&mut self, frame_count: usize) {
        let Worker { talk, auxiliaries, workspace, .. } = self;
        for (talk_input, bus) in talk.iter_mut().zip(auxiliaries) {
            let Some(talk_channel) = talk_input.take(frame_count).first() else { continue };
            let source = workspace.signal.silent(1, frame_count);
            source[0].iter_mut().zip(talk_channel).for_each(|(sample, talk_sample)| *sample = f64::from(*talk_sample));
            workspace.levels.clear();
            workspace.levels.resize(frame_count, 1.0);
            let matrix = send_matrix(1, bus.width, 0.0, 0.0);
            add_send(source, bus.channels_mutable(), &matrix, &matrix, &workspace.levels);
        }
    }

    /// Writes the three transmitters, then each SUB and auxiliary on its own summing output, while a signal is routed
    /// to it.
    fn write_outputs(&self, place: u64) {
        for (transmitter, bus) in self.transmitters.iter().chain(&self.listen_transmitters).zip(self.buses.iter().chain(&self.listen_buses)) {
            wbs_mxl::write_planar_at(transmitter, place, bus);
        }
        // Under the lock: the opener thread takes a flow out under it before it closes the flow (clerk.rs).
        let state = lock(rack());
        self.tracks.write(&state.tracks, place);
        for (output_index, output_slot) in state.summing_outputs.iter().enumerate() {
            let Some(summing_flow) = output_slot else { continue };
            let bus = if output_index < SUBS { std::slice::from_ref(&self.buses[1][output_index]) } else { self.auxiliaries[output_index - SUBS].channels() };
            if bus.len() == summing_flow.channel_count {
                wbs_mxl::write_planar_at(summing_flow, place, bus);
            }
        }
    }
}

impl BlockWorker for Worker {
    const SLEEPS_WITH_THE_TAP: bool = true;

    /// Starts from now, with each input at its head. Why: what came while the Tap slept is old audio.
    fn resume(&mut self) {
        self.lead.reset((self.clocks.now)());
        for input in self.inputs.iter_mut().chain(self.returns.iter_mut()).chain(self.talk.iter_mut()).chain(self.feeds.iter_mut()) {
            if let Some(reader) = &mut input.reader {
                reader.start_at_head();
            }
        }
    }

    /// Follows the settings, gives the flows that were made again back, and takes what was opened.
    fn rewire(&mut self) {
        self.follow_settings();
        self.release_replaced();
        self.ask_for_summing_outputs();
        self.take_opened();
    }

    /// Mixes the block that is due and writes the buses. Gives the time to wait before the next pass.
    fn mix_block(&mut self) -> Duration {
        let Some(block) = self.next_block() else {
            return block_loop::wait_without_a_block(&self.pace);
        };
        self.mix(block);
        // Sound in a strip, a sub-group or out on a bus keeps the short pace (the talk and the returns end on a bus).
        let heard = self.inputs.iter().chain(&self.feeds).any(|input| loud(input.block())) || self.buses.iter().any(|bus| loud64(bus));
        self.write_outputs(block.place);
        self.pace.after(heard, (self.clocks.now)())
    }
}

/// Ramps each coefficient to its target, one frame at a time. Writes the coefficients of every frame into `rows` and
/// leaves those of the last frame in `current`.
fn ramp_rows(current: &mut [f64; COEFFICIENT_COUNT], targets: &[f64; COEFFICIENT_COUNT], step: f64, frame_count: usize, rows: &mut Vec<[f64; COEFFICIENT_COUNT]>) {
    rows.clear();
    rows.resize(frame_count, [0.0; COEFFICIENT_COUNT]);
    for row in rows.iter_mut() {
        for coefficient_index in 0..COEFFICIENT_COUNT {
            current[coefficient_index] += (targets[coefficient_index] - current[coefficient_index]) * step;
        }
        *row = *current;
    }
}

/// Sets the held peaks of a block after `gain`, one for each channel.
fn held_peaks<Sample: Copy + Into<f64>>(held: &mut Vec<f32>, channels: &[Vec<Sample>], gain: f64) {
    held.resize(channels.len(), 0.0);
    for (held_peak, channel) in held.iter_mut().zip(channels) {
        hold_peak(held_peak, channel.iter().map(|sample| ((*sample).into() * gain) as f32), channel.len(), RATE);
    }
}

/// Writes the flow of a sub-group, folded to stereo, plus its SUB into `stereo` (the SUB alone when it has no flow).
fn fold_with_sub(input: &[Vec<f32>], sub: &[f64], stereo: &mut [Vec<f64>]) {
    let [left, right] = stereo else { return };
    if input.is_empty() {
        left.copy_from_slice(sub);
        right.copy_from_slice(sub);
        return;
    }
    for (frame_index, sub_sample) in sub.iter().enumerate() {
        let (left_sample, right_sample) = fold_frame(input, frame_index);
        (left[frame_index], right[frame_index]) = (left_sample + sub_sample, right_sample + sub_sample);
    }
}

/// The state of SOLO in one pass: a strip is soloed in place, and the mode of SOLO.
#[derive(Clone, Copy)]
struct Solo {
    any_solo: bool,
    solo_in_place: bool,
}

/// Gives the coefficient targets of a strip, and moves the fader when its POST FADER INSERT went in or out: into the
/// signal (`after_fader_gain`) or back into the coefficients.
///
/// Why: both places give the same product, so the gains snap over at once; a ramp between them would put the fader on
/// the signal twice for its 10 milliseconds.
fn set_fader_place(strip: &mut Strip, solo: Solo, amplifier_gain: f64, rules: &[crate::BeforeFaderRule; AUXILIARIES]) -> [f64; COEFFICIENT_COUNT] {
    let Solo { any_solo, solo_in_place } = solo;
    let post_gain = strip.post() * amplifier_gain;
    let targets = strip.coefficients_after_fader(any_solo, if strip.after_fader { 1.0 } else { post_gain }, rules);
    if strip.after_fader != strip.after_fader_gain.is_some() {
        strip.coefficients = targets;
        strip.after_fader_gain = strip.after_fader.then_some(post_gain);
        // AFL (after-fader listen) has the fader in its gains too, so it snaps over with them (a key that is out stays).
        if strip.listen_gains[1..].iter().any(|gain| *gain != 0.0) {
            let targets = listen_gains(strip, amplifier_gain, solo_in_place);
            strip.listen_gains[1..].copy_from_slice(&targets[1..]);
        }
        // The track gains have the fader in them too.
        strip.tracks.snap(if strip.after_fader { 1.0 } else { post_gain }, strip.pan);
    }
    targets
}

/// Writes the input of a strip into `signal` with its SENSITIVITY, ramped across the block, at the width of the strip.
fn trim(strip: &mut Strip, input: &[Vec<f32>], signal: &mut [Vec<f64>]) {
    let (gain_before, gain_after) = (strip.sensitivity_gain, sensitivity_to_gain(strip.sensitivity_decibels));
    strip.sensitivity_gain = gain_after;
    for (channel_index, channel) in signal.iter_mut().enumerate() {
        let source_channel = input.get(channel_index).unwrap_or(&input[0]);
        let frame_count = channel.len();
        for (frame_index, (trimmed, sample)) in channel.iter_mut().zip(source_channel).enumerate() {
            *trimmed = f64::from(*sample) * (gain_before + (gain_after - gain_before) * (frame_index + 1) as f64 / frame_count as f64);
        }
    }
}

/// Writes `signal` after the fader into `faded`. `gain` ramps to `target`, one step each frame, the same for each channel.
fn apply_fader(signal: &[Vec<f64>], gain: &mut f64, target: f64, step: f64, faded: &mut [Vec<f64>]) {
    let start = *gain;
    for (channel, faded_channel) in signal.iter().zip(faded) {
        *gain = start;
        for (sample, faded_sample) in channel.iter().zip(faded_channel) {
            *gain += (target - *gain) * step;
            *faded_sample = sample * *gain;
        }
    }
}

/// Runs the slots of `order`, one after the other, on a strip or a sub-group. The signal goes out on the send and comes
/// back from the module or the ROUTER return, at the same width. It stays dry if the slot is out, the module does not run
/// or nothing is routed there.
fn run_inserts(order: &[usize], switched: [bool; INSERT_SLOTS], sends: &[Option<Arc<MxlFlow>>; INSERT_SLOTS], returns: &mut [Input], place: u64, now: Instant, signal: &mut [Vec<f64>]) {
    for &slot in order {
        if !switched[slot] {
            continue;
        }
        let Some(send) = &sends[slot] else { continue };
        wbs_mxl::write_planar_at(send, place, signal);
        let insert_return = &mut returns[slot];
        if !insert_return.alive(now) {
            continue;
        }
        let frame_count = signal[0].len();
        let returned = insert_return.take(frame_count);
        if returned.is_empty() {
            continue;
        }
        for (channel_index, channel) in signal.iter_mut().enumerate() {
            let returned_channel = returned.get(channel_index).unwrap_or(&returned[0]);
            channel.iter_mut().zip(returned_channel).for_each(|(sample, returned_sample)| *sample = f64::from(*returned_sample));
        }
    }
}

/// The auxiliary masters (M479), ramped.
fn apply_auxiliary_masters(state: &mut Rack, step: f64, buses: &mut [AuxiliaryBus]) {
    let Rack { auxiliary_masters, auxiliary_gains, .. } = state;
    for (auxiliary_index, bus) in buses.iter_mut().enumerate() {
        let target_gain = auxiliary_masters[auxiliary_index].gain();
        let start_gain = auxiliary_gains[auxiliary_index];
        for channel in bus.channels_mutable() {
            let mut gain = start_gain;
            for sample in channel.iter_mut() {
                gain += (target_gain - gain) * step;
                *sample *= gain;
            }
            auxiliary_gains[auxiliary_index] = gain;
        }
    }
}

/// Runs the rack on this thread, in the loop that the audio workers share (wbs_rackio `block_loop`): it reads a block, mixes the strips and the sub-groups, and writes the buses. It never returns.
///
/// Why: the mix must run all the time, also while no face shows it. An input that gives audio in real time is the clock
/// (wbs_rackio lead.rs); without one, the wall clock is the clock.
pub(crate) fn worker() {
    // Started before this thread gets real-time priority: a new thread takes the scheduling of the one that makes it.
    let opener = Opener::start("faders-open", PLACES, FadersClerk);
    block_loop::run(|| Worker::new(RUNNING_CLOCKS, opener), None);
}

/// The unit tests of the worker: the last known name of a flow, the place of each block, and one pass, sample by sample.
#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;

/// The recorded blocks of a run that is the same each time.
#[cfg(test)]
#[path = "recording_tests.rs"]
mod recording_tests;

/// The proof that a warm pass allocates nothing and opens no file.
#[cfg(test)]
#[path = "allocation_tests.rs"]
mod allocation_tests;
