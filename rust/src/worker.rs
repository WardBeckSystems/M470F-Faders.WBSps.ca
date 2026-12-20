// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The worker thread of the rack: it reads a block from each input and each insert return, mixes the strips and the
//! sub-groups, and writes the three transmitters and the summing outputs.
//!
//! Why a separate file: the thread is one job, apart from the API (lib.rs) and the gain laws (mix.rs). lib.rs starts
//! `worker` from `start`.

use crate::inserts::{set_ins_label, Slot};
use crate::{apply, summing_output, summing_outputs_wanted, fold, rack, sens_gain, stereo, Rack, GROUPS, INSERT_NAME, COEFFICIENT_COUNT, OUTS, RAMP_SECONDS, RATE, REVISION, STRIPS, SUBS, TALK, INSERT_SLOTS};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::pace::{loud64, Pace, MIXER_REST};
use wbs_rackio::{lock, peaks, Reader, MAX_BLOCK, MAX_CHANNELS, RING_S};

/// Puts the name `now` of the flow `src` in `label`, when the strip or sub-group still has that flow. A flow with no name
/// of its own gives its id, and that is no name. Gives true when the name changed.
///
/// Why: the last known name is saved, and the face shows it when the source is gone (XTM#161).
fn keep_name(flow: &str, label: &mut String, src: &str, now: String) -> bool {
    if flow != src || now.is_empty() || now == src || now == *label {
        return false;
    }
    *label = now;
    true
}

/// One input of the worker: its flow and the read position.
struct In {
    src: String,
    r: Option<Reader>,
    cursor: usize,
    /// The last head that the reader saw, and the time when it last moved.
    head: Option<usize>,
    moved: Instant,
}

impl In {
    /// Makes an input for the flow `src`, not open yet.
    fn new(src: &str) -> In {
        In { src: src.to_string(), r: None, cursor: 0, head: None, moved: Instant::now() }
    }
    /// Tells if the engine made this flow again (for example, a rack module made its output again at another width).
    /// Then the reader holds the old, closed flow.
    ///
    /// Why: a read of a closed flow makes its files again at the old size under the new writer. The worker must let
    /// the reader go without a read, and open the flow again.
    fn replaced(&self) -> bool {
        match &self.r {
            Some(Reader::Own(f)) => engine().flow(&self.src).is_none_or(|g| !Arc::ptr_eq(&g, f)),
            _ => false,
        }
    }
    /// Tells if the flow is open and moved in the last 300 ms.
    ///
    /// Why: the worker does not wait for a module that stopped. The insert then passes the dry signal.
    fn alive(&mut self) -> bool {
        let Some(r) = &self.r else { return false };
        let h = r.head();
        if h != self.head {
            self.head = h;
            self.moved = Instant::now();
        }
        h.is_some() && self.moved.elapsed() < Duration::from_millis(300)
    }
    /// Gives the number of new frames (max. MAX_BLOCK). When the reader is too far behind, it jumps ahead.
    ///
    /// Why: the worker reads only what came since the last block. A closed flow lets the reader go.
    fn avail(&mut self) -> usize {
        let Some(r) = &self.r else { return 0 };
        let Some(head) = r.head() else {
            self.r = None;
            return 0;
        };
        let len = r.len().max(1);
        let mut a = (head + len - self.cursor) % len;
        if a > MAX_BLOCK {
            self.cursor = (head + len - MAX_BLOCK) % len;
            a = MAX_BLOCK;
        }
        a
    }
    /// Lets all but the newest `n` frames go. Why: what waited in an input while it was not the clock is old audio.
    fn keep(&mut self, n: usize) {
        if let Some((h, len)) = self.r.as_ref().and_then(|r| r.head().map(|h| (h, r.len().max(1)))) {
            self.cursor = (h + len - n.min(len)) % len;
        }
    }
    /// Reads `n` frames of each channel (empty when the flow was made again). Why: the worker mixes one block at a time.
    fn take(&mut self, n: usize) -> Vec<Vec<f64>> {
        // Do not read a flow that the engine made again after it opened. A read of the old (closed) flow makes its
        // files again at the old size under the new writer (a rack module that makes its output again: SIGBUS in its
        // worker). The check is immediately before the read, so that the time window is as small as possible.
        if self.replaced() {
            self.r = None;
            return Vec::new();
        }
        let Some(r) = &self.r else { return Vec::new() };
        let len = r.len().max(1);
        let c = r.read(self.cursor, n);
        self.cursor = (self.cursor + n) % len;
        c.into_iter().map(|ch| ch.into_iter().map(f64::from).collect()).collect()
    }
}

/// Makes each summing output that has a signal routed to it now, and closes each one that has none.
///
/// Why: the summing outputs exist only while a signal is routed to them (user, 2026-12-06: "all the S1- and Auxes
/// should be created dynamically").
fn sync_dyn_outs() {
    let mut r = lock(rack());
    let want = summing_outputs_wanted(&r.strips, &r.groups);
    for (j, w) in want.iter().enumerate() {
        match (*w, r.summing_outputs[j].is_some()) {
            (true, false) => {
                let (id, label) = summing_output(j);
                let e = engine();
                let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), &id, &label, RATE, 1, RATE as usize * RING_S, 256, "rack"));
                wbs_mxl::register_flow(f.clone());
                wbs_log::info("faders", &format!("summing output {id} ({label}) made"));
                r.summing_outputs[j] = Some(f);
            }
            (false, true) => {
                if let Some(f) = r.summing_outputs[j].take() {
                    wbs_mxl::unregister_flow(&f.flow_id);
                    f.close();
                    wbs_log::info("faders", &format!("summing output {} closed (nothing routed to it)", f.flow_id));
                }
            }
            _ => {}
        }
    }
}

/// Makes the three transmitters once, and gives them. Why: the router and the receivers need them before audio comes.
fn ensure_outs() -> [Arc<MxlFlow>; 3] {
    let mut r = lock(rack());
    std::array::from_fn(|i| {
        if let Some(f) = &r.outs[i] {
            return f.clone();
        }
        let (id, label, ch) = OUTS[i];
        let e = engine();
        let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), id, label, RATE, ch, RATE as usize * RING_S, 256, "rack"));
        wbs_mxl::register_flow(f.clone());
        wbs_log::info("faders", &format!("writing {id} ({ch} ch)"));
        r.outs[i] = Some(f.clone());
        f
    })
}

/// Gives the frames to mix in this block: what the clock input gives (wbs_rackio lead.rs), but no more than keeps
/// the outputs within `HOLD_MS` (40 ms) of the clock's `now_m` (`ClockedWriter::room`). The rest waits in the input.
///
/// Why: an input that came in a burst (a writer that rests 20 ms on silence) put the head of the outputs more than
/// 50 ms ahead of the clock; the flow set it back, 9 … 20 ms behind where it was, and every intercom reader of
/// FADERS AUX 1 … 4 held each time (Tap #62: 114 holds overnight).
fn block_frames(lead: &mut wbs_rackio::lead::Lead, clock: &wbs_mxl::ClockedWriter, avail: &[Option<usize>], now_m: u64, now: Instant) -> usize {
    lead.frames(avail, MAX_BLOCK.min(clock.room(now_m, RATE)), now)
}

/// Runs the rack: it opens the inputs and the returns, reads a block, mixes the strips and the sub-groups, and writes
/// the buses. It never returns.
///
/// Why: the mix must run all the time, also while no face shows it. An input that gives audio in real time is the clock
/// (wbs_rackio lead.rs); without one, the wall clock is the clock.
pub(crate) fn worker() {
    // Real-time first: a 1 ms loop must not wait behind the load (Ward-Beck-Audio-Tap#34).
    let _ = wbs_rackio::rt::promote(wbs_rackio::rt::PRIO);
    let mut rev = u64::MAX;
    let mut ins: Vec<In> = Vec::new();
    // The returns of the inserts (EQ, COMPRESSOR, INSERT): strip k, slot w at k * W + w; sub-group g at
    // (STRIPS + g) * W + w. The flow is "" while the insert is out.
    let mut rets: Vec<In> = (0..(STRIPS + GROUPS) * INSERT_SLOTS).map(|_| In::new("")).collect();
    let mut tries = Instant::now() - Duration::from_secs(10);
    let mut lead = wbs_rackio::lead::Lead::new(RATE, Instant::now());
    // The place of each block in the outputs, on the TAI media clock. Why: every output, send and summing output of
    // the bucket gets the block at the same place, and no place goes back (Tap #62).
    let mut clock = wbs_mxl::ClockedWriter::default();
    let step = 1.0 - (-1.0 / (RAMP_SECONDS * RATE as f64)).exp();
    let outs = ensure_outs();
    // Talk into the AUX buses from the matrix of the INTERCOM (user, 2026-12-09: "I would like to be able to talk to
    // the AUX busses from the matrix"). The AUX 1 … 4 crosspoints of COMS, wbs-coms-aux<n>, are added into each AUX
    // before its M479.
    let mut talk: Vec<In> = (1..=4).map(|a| In::new(&format!("wbs-coms-aux{a}"))).collect();
    let mut talk_try = Instant::now() - Duration::from_secs(10);
    // The pace: 2 ms while sound comes in or goes out, 20 ms once all was silent for 4 s (Ward-Beck-Audio-Tap#38).
    // Why: with nothing routed the bucket mixed silence 450 times a second, 11 % of one core on an idle Tap.
    let mut pace = Pace::new(Instant::now(), Duration::from_millis(2), MIXER_REST);
    loop {
        // Asleep (#36: nothing needs the Tap): wait here. Then start from now, with each input at its head.
        if wbs_rackio::demand::wait_awake() {
            lead.reset(Instant::now());
            for i in ins.iter_mut().chain(rets.iter_mut()).chain(talk.iter_mut()) {
                if let Some(r) = &i.r {
                    i.cursor = r.head().unwrap_or(i.cursor);
                }
            }
        }
        if talk.iter().any(|t| t.r.is_none()) && talk_try.elapsed() >= Duration::from_secs(1) {
            talk_try = Instant::now();
            for t in talk.iter_mut().filter(|t| t.r.is_none()) {
                if let Some(rd) = Reader::open(&t.src) {
                    t.cursor = rd.head().unwrap_or(0);
                    t.r = Some(rd);
                }
            }
            for (a, t) in talk.iter().enumerate() {
                TALK[a].store(t.r.is_some(), Ordering::Relaxed);
            }
        }
        let now_rev = REVISION.load(Ordering::Acquire);
        if now_rev != rev {
            rev = now_rev;
            pace.wake(Instant::now()); // a change by the user runs at the short pace at once
            // The inputs of the strips, then of the sub-groups (at STRIPS + g).
            let want: Vec<String> = { let r = lock(rack()); r.strips.iter().map(|s| s.flow.clone()).chain(r.groups.iter().map(|g| g.flow.clone())).collect() };
            if ins.len() != want.len() {
                ins = want.iter().map(|s| In::new(s)).collect();
            }
            for (i, w) in ins.iter_mut().zip(&want) {
                if i.src != *w {
                    *i = In::new(w);
                }
            }
            let ret_want: Vec<String> = {
                let r = lock(rack());
                (0..(STRIPS + GROUPS) * INSERT_SLOTS)
                    .map(|i| {
                        let at = Slot::of(i / INSERT_SLOTS);
                        if at.wired(&r, i % INSERT_SLOTS) { at.ret(i % INSERT_SLOTS) } else { String::new() }
                    })
                    .collect()
            };
            for (i, w) in rets.iter_mut().zip(&ret_want) {
                if i.src != *w {
                    *i = In::new(w);
                }
            }
            tries = Instant::now() - Duration::from_secs(10);
            if want.iter().all(String::is_empty) {
                lock(rack()).error.clear();
            }
        }
        // A flow was made again: let it go before a read. The code below opens it again.
        for i in ins.iter_mut().chain(rets.iter_mut()) {
            if i.replaced() {
                *i = In::new(&i.src.clone());
                tries = Instant::now() - Duration::from_secs(10);
            }
        }
        if (ins.iter().any(|i| !i.src.is_empty() && i.r.is_none()) || rets.iter().any(|i| !i.src.is_empty() && i.r.is_none())) && tries.elapsed() >= Duration::from_secs(1) {
            tries = Instant::now();
            let mut why: Vec<String> = Vec::new();
            for (i, x) in rets.iter_mut().enumerate() {
                if x.src.is_empty() || x.r.is_some() {
                    continue;
                }
                let (at, w) = (Slot::of(i / INSERT_SLOTS), i % INSERT_SLOTS);
                match Reader::open(&x.src) {
                    Some(rd) => {
                        x.cursor = rd.head().unwrap_or(0);
                        if w == 2 {
                            set_ins_label(at, rd.label());
                        }
                        x.r = Some(rd);
                    }
                    None if w == 2 => {
                        set_ins_label(at, String::new());
                        why.push(format!("{} INSERT: {} not found (dry)", at.name(), x.src))
                    }
                    None => why.push(format!("{} {}: {} not running (dry)", at.name(), INSERT_NAME[w], at.module(w))),
                }
            }
            let mut named = false;
            for (k, i) in ins.iter_mut().enumerate() {
                if i.src.is_empty() || i.r.is_some() {
                    continue;
                }
                let who = if k < STRIPS { format!("CH {}", k + 1) } else { format!("SUB-GROUP {}", k - STRIPS + 1) };
                match Reader::open(&i.src) {
                    Some(rd) if (1..=MAX_CHANNELS).contains(&rd.channels()) => {
                        if rd.rate() != RATE {
                            why.push(format!("{who}: {} Hz (the bucket runs at 48 kHz)", rd.rate()));
                        }
                        i.cursor = rd.head().unwrap_or(0);
                        {
                            let mut guard = lock(rack());
                            let r = &mut *guard;
                            let (flow, label) = if k < STRIPS {
                                let s = &mut r.strips[k];
                                (&s.flow, &mut s.label)
                            } else {
                                let g = &mut r.groups[k - STRIPS];
                                g.channels = rd.channels();
                                (&g.flow, &mut g.label)
                            };
                            named |= keep_name(flow, label, &i.src, rd.label());
                        }
                        i.r = Some(rd);
                    }
                    Some(rd) => why.push(format!("{who}: {} channels (1 … {MAX_CHANNELS})", rd.channels())),
                    None => why.push(format!("{who}: {} not found", i.src)),
                }
            }
            lock(rack()).error = why.join("; ");
            if named {
                crate::store::save(); // the name stays beside its flow for the day that the source is gone
            }
        } else if ins.iter().chain(rets.iter()).all(|i| i.src.is_empty() || i.r.is_some()) {
            let mut r = lock(rack());
            if !r.error.is_empty() && !r.error.contains("Hz") {
                r.error.clear();
            }
        }
        // The clock: an input that gives frames in real time, else the wall clock (wbs_rackio lead.rs). Why not the first
        // open input: channel 1 can be the EQ of our own sub-group, and then the bucket waited for itself (2026-12-16).
        let avail: Vec<Option<usize>> = ins.iter_mut().map(|i| if i.r.is_some() { Some(i.avail()) } else { None }).collect();
        let was = lead.at();
        let now_m = wbs_mxl::media_now(RATE);
        let n = block_frames(&mut lead, &clock, &avail, now_m, Instant::now());
        if let Some(i) = lead.at().filter(|_| lead.at() != was) {
            ins[i].keep(n);
        }
        if n == 0 {
            std::thread::sleep(if pace.resting(Instant::now()) { MIXER_REST } else { Duration::from_millis(5) });
            continue;
        }
        let at = clock.place(now_m, n, RATE);
        let blocks: Vec<Vec<Vec<f64>>> = ins
            .iter_mut()
            .map(|i| {
                if i.r.is_some() {
                    let a = i.avail().min(n);
                    let mut b = i.take(a);
                    for c in &mut b {
                        c.resize(n, 0.0);
                    }
                    b
                } else {
                    Vec::new()
                }
            })
            .collect();
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|i| vec![vec![0.0; n]; OUTS[i].2]);
        {
            let mut r = lock(rack());
            let any_solo = r.strips.iter().any(|s| s.solo);
            let Rack { strips, groups, sends, group_control_amplifiers: gcas, .. } = &mut *r;
            for (k, blk) in blocks.iter().take(STRIPS).enumerate() {
                let s = &mut strips[k];
                let gg = crate::group_control_amplifier_gain(gcas, s);
                let t = s.coefficients_with_amplifier(any_solo, gg);
                if blk.is_empty() {
                    // No flow is assigned (or no audio comes): no DSP. The gains go to their targets for the next audio.
                    s.coefficients = t;
                    s.peak.clear();
                    continue;
                }
                // Ramp each coefficient to its target.
                let mut c = vec![[0.0; COEFFICIENT_COUNT]; n];
                let mut x = s.coefficients;
                for row in c.iter_mut() {
                    for j in 0..COEFFICIENT_COUNT {
                        x[j] += (t[j] - x[j]) * step;
                    }
                    *row = x;
                }
                s.coefficients = x;
                if blk.is_empty() {
                    s.peak.clear();
                    continue;
                }
                // SENSITIVITY (ramped across the block), at the width of the strip.
                let (g0, g1) = (s.sensitivity_gain, sens_gain(s.sensitivity_decibels));
                s.sensitivity_gain = g1;
                let w = if stereo(k) { 2 } else { 1 };
                let mut sig: Vec<Vec<f64>> = (0..w)
                    .map(|c| {
                        let src = blk.get(c).unwrap_or(&blk[0]);
                        src.iter().enumerate().map(|(i, v)| v * (g0 + (g1 - g0) * (i + 1) as f64 / n as f64)).collect()
                    })
                    .collect();
                // The inserts: EQ, then COMPRESSOR, then the INSERT point. The signal goes out on the send and comes back
                // from the module or the ROUTER return. It stays dry if the module does not run or nothing is routed there.
                for wh in 0..INSERT_SLOTS {
                    if !(if wh < 2 { s.ins[wh] } else { s.point }) {
                        continue;
                    }
                    let Some(f) = &sends[k][wh] else { continue };
                    wbs_mxl::write_planar_at(f, at, &sig);
                    let x = &mut rets[k * INSERT_SLOTS + wh];
                    if x.alive() {
                        let a = x.avail().min(n);
                        let mut b = x.take(a);
                        if b.is_empty() {
                            continue;
                        }
                        for c in &mut b {
                            c.resize(n, 0.0);
                        }
                        sig = (0..w).map(|c| b.get(c).unwrap_or(&b[0]).clone()).collect();
                    }
                }
                let l = &sig[0];
                let rr = if w > 1 { &sig[1] } else { &sig[0] };
                let f = s.post() * gg;
                let metered: Vec<Vec<f32>> = if stereo(k) { vec![l.iter().map(|v| (v * f) as f32).collect(), rr.iter().map(|v| (v * f) as f32).collect()] } else { vec![l.iter().map(|v| (v * f) as f32).collect()] };
                peaks(&metered, &mut s.peak);
                apply(l, rr, &c, &mut buses);
            }
            // The sub-groups (M473): group n adds SUB n of the console here, in the same block (no flow, no network),
            // and its own flow if one is patched. It folds to stereo and goes at its level onto the masters and (mono)
            // the auxes.
            for (gi, blk) in blocks.iter().skip(STRIPS).enumerate() {
                let Some(g) = groups.get_mut(gi) else { continue };
                let t = g.coefficients();
                // The gains ramp to their targets. Why skip work: eight groups ramped 18 gains and summed onto every bus
                // over every frame of silence, most of an idle bucket's cost (Tap #38). Settled gains (within 1e-9:
                // the ramp only nears its target) need no ramp, and a silent block adds nothing (`apply` below).
                let settled = g.coefficients.iter().zip(&t).all(|(x, y)| (x - y).abs() < 1e-9);
                let ramp: Option<Vec<[f64; COEFFICIENT_COUNT]>> = if settled {
                    g.coefficients = t;
                    None
                } else {
                    let mut c = vec![[0.0; COEFFICIENT_COUNT]; n];
                    let mut x = g.coefficients;
                    for row in c.iter_mut() {
                        for j in 0..COEFFICIENT_COUNT {
                            x[j] += (t[j] - x[j]) * step;
                        }
                        *row = x;
                    }
                    g.coefficients = x;
                    Some(c)
                };
                let sub = buses[1][gi].clone();
                let f = g.post();
                let (l, rr) = if blk.is_empty() {
                    peaks(&[sub.iter().map(|v| (v * f) as f32).collect()], &mut g.peak);
                    (sub.clone(), sub)
                } else {
                    let metered: Vec<Vec<f32>> = blk.iter().map(|ch| ch.iter().map(|v| (v * f) as f32).collect()).collect();
                    peaks(&metered, &mut g.peak);
                    let (mut l, mut rr) = fold(blk, n);
                    for i in 0..n {
                        l[i] += sub[i];
                        rr[i] += sub[i];
                    }
                    (l, rr)
                };
                // Its inserts: EQ, then COMPRESSOR, then the INSERT point, on the folded stereo before its level. The
                // signal goes out on the send and comes back from the module or the ROUTER return (dry if none).
                let mut st = vec![l, rr];
                for wh in 0..INSERT_SLOTS {
                    if !(if wh < 2 { g.ins[wh] } else { g.point }) {
                        continue;
                    }
                    let Some(f) = &sends[STRIPS + gi][wh] else { continue };
                    wbs_mxl::write_planar_at(f, at, &st);
                    let x = &mut rets[(STRIPS + gi) * INSERT_SLOTS + wh];
                    if x.alive() {
                        let a = x.avail().min(n);
                        let mut b = x.take(a);
                        if b.is_empty() {
                            continue;
                        }
                        for c in &mut b {
                            c.resize(n, 0.0);
                        }
                        st = (0..2).map(|c| b.get(c).unwrap_or(&b[0]).clone()).collect();
                    }
                }
                if loud64(&st) {
                    let c = ramp.unwrap_or_else(|| vec![t; n]);
                    apply(&st[0], &st[1], &c, &mut buses);
                }
            }
            // The talk of the INTERCOM into each AUX (before its master).
            for (a, t) in talk.iter_mut().enumerate() {
                if t.replaced() { *t = In::new(&t.src.clone()); TALK[a].store(false, Ordering::Relaxed); continue; }
                if t.r.is_none() { continue; }
                let got = t.avail().min(n);
                if let Some(c) = t.take(got).into_iter().next() {
                    for (o, v) in buses[2][a].iter_mut().zip(c) { *o += v; }
                }
            }
            // The AUX masters (M479), ramped.
            let Rack { auxiliary_masters: aux_masters, auxiliary_gains: aux_g, .. } = &mut *r;
            for a in 0..4 {
                let t = aux_masters[a].gain();
                let mut g = aux_g[a];
                for v in buses[2][a].iter_mut() {
                    g += (t - g) * step;
                    *v *= g;
                }
                aux_g[a] = g;
            }
            let bus_peak = &mut r.bus_peak;
            for (i, b) in buses.iter().enumerate() {
                let f: Vec<Vec<f32>> = b.iter().map(|c| c.iter().map(|v| *v as f32).collect()).collect();
                peaks(&f, &mut bus_peak[i]);
            }
        }
        // Sound in a strip, a sub-group or out on a bus keeps the short pace (the talk and the returns end on a bus).
        let heard = blocks.iter().any(|b| loud64(b)) || buses.iter().any(|b| loud64(b));
        for (f, b) in outs.iter().zip(&buses) {
            wbs_mxl::write_planar_at(f, at, b);
        }
        // Each SUB and AUX on its own summing output, while a signal is routed to it.
        sync_dyn_outs();
        let dyn_outs = lock(rack()).summing_outputs.clone();
        for (j, f) in dyn_outs.iter().enumerate() {
            if let Some(f) = f {
                let ch = if j < SUBS { &buses[1][j] } else { &buses[2][j - SUBS] };
                wbs_mxl::write_planar_at(f, at, std::slice::from_ref(ch));
            }
        }
        std::thread::sleep(pace.after(heard, Instant::now()));
    }
}

/// The unit tests of the worker: the last known name of a flow, and the place of each block.
#[cfg(test)]
mod tests {
    use super::{block_frames, keep_name, RATE};
    use std::time::{Duration, Instant};

    /// Replays the AUX input as it was measured on the live Tap (Tap #62): blocks each 20 ms, then each 60 ms, the
    /// clock input giving its frames in bursts of up to 80 ms ahead of the clock. No block may go back from the end of
    /// the one before, and none may end more than 40 ms ahead (the flow sets a head 50 ms ahead back to the clock).
    #[test]
    fn a_bursty_clock_input_never_sets_the_outputs_back() {
        let t0 = Instant::now();
        let mut lead = wbs_rackio::lead::Lead::new(RATE, t0);
        let mut clock = wbs_mxl::ClockedWriter::default();
        let mut now_m = 10_000_000_000u64;
        let (mut have, mut ms, mut end) = (0usize, 0u64, None::<u64>);
        // (ms since the block before, frames that came into the clock input meanwhile), as logged.
        let steps = [(20, 960), (20, 960), (60, 3863), (60, 937), (20, 747), (20, 1005), (60, 2855), (20, 1053), (20, 3851), (60, 2964), (40, 94), (20, 1012), (60, 2851), (20, 848)];
        // Start where the input is most behind (after its 4th step): its bursts then go 64 ms ahead of the first block.
        for (k, &(dt, got)) in steps.iter().cycle().skip(5).take(20_000).enumerate() {
            ms += dt;
            now_m += dt * RATE as u64 / 1000;
            // An input that gives more than real time for a while gives less later: over a cycle it is on the clock.
            have += got;
            let n = block_frames(&mut lead, &clock, &[Some(have)], now_m, t0 + Duration::from_millis(ms));
            if n == 0 {
                continue;
            }
            let at = clock.place(now_m, n, RATE);
            if let Some(e) = end {
                assert!(at >= e, "block {k} went back {} ms", (e - at) as f64 / 48.0);
            }
            assert!(at + n as u64 <= now_m + RATE as u64 * wbs_mxl::HOLD_MS / 1000, "block {k} more than 40 ms ahead");
            end = Some(at + n as u64);
            have -= n;
        }
    }

    /// Checks that a flow gives its name, and that an id, no name and the flow of an older pick leave the last one.
    #[test]
    fn keep_name_never_takes_an_id() {
        let mut l = String::from("OLD");
        assert!(!keep_name("a", &mut l, "a", "a".into()));
        assert!(!keep_name("a", &mut l, "a", String::new()));
        assert!(!keep_name("b", &mut l, "a", "REAPER".into()));
        assert_eq!(l, "OLD");
        assert!(keep_name("a", &mut l, "a", "REAPER".into()));
        assert!(!keep_name("a", &mut l, "a", "REAPER".into()));
        assert_eq!(l, "REAPER");
    }
}
