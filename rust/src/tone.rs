// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! TONE OFF (XTM (Ward-Beck XTM console) issue 403): which strips and sub-groups carry line-up tone, and the one key
//! that takes the tone off every path of the console.
//!
//! Why a separate file: this is one rule. A test generator that runs puts the mark "tone" on its flow
//! (`wbs_plugin::path::Hop::carries`). A strip carries tone when a marked flow is upstream of its input or of the flow
//! that brings it to the buses (an INSERT return). The generators keep running: other users keep their tone.
//!
//! - **The look.** The thread `faders-tone` looks once a second while a source is picked, and at once after a change
//!   of a source or an insert. The rack is not locked during a look: the look reads a copy (`crate::status`) and then
//!   asks the signal paths. It does not enter the console's own outputs (MASTER, SUB, AUXILIARY, the insert sends): an
//!   effect return goes quiet with its source, so it is not tone of its own.
//! - **TONE OFF** (`tone_off`): it closes what the last look marked, looks one time more, and closes what is new.
//!   A strip: CHANNEL ON goes off, its input stays picked. A sub-group with the tone on its own flow: that flow is taken
//!   off, its strips play on. A sub-group with the tone on its INSERT return: INSERT goes out. INTERCOM talk with
//!   tone on an AUXILIARY is not changed: it is named in `left`.
//! - Time code, the game horn and the carts have no mark: they are not tone.

use crate::{lock, rack, Rack, Slot, REVISION};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use wbs_plugin::path::{Hop, Input};

/// The mark of a flow that carries line-up tone. Why: the generators and this look use the same word.
pub const MARK: &str = "tone";

/// The slot of the INSERT point of a sub-group (inserts.rs). Why: TONE OFF takes that INSERT out.
const GROUP_INSERT_SLOT: usize = 2;

/// The time between two looks. Why: a look reads the whole rack and asks the paths: once a second is enough for a
/// mark on a face.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// What one look found. A name is the name of the generator ("POD-33 REF 1"); "" is no tone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// For each strip: the generator upstream of it.
    pub strips: Vec<String>,
    /// For each sub-group: the generator on the flow of its own.
    pub group_flows: Vec<String>,
    /// For each sub-group: the generator on its INSERT return.
    pub group_returns: Vec<String>,
    /// For each AUXILIARY: the generator on the INTERCOM talk that its bus takes now.
    pub talk: Vec<String>,
    /// A look was made. Why: before the first look, a face must not say "no tone".
    pub looked: bool,
}

impl Found {
    /// Gives the generator on strip `strip_index` ("": none). Why: the reply marks each channel.
    pub fn strip(&self, strip_index: usize) -> &str {
        self.strips.get(strip_index).map_or("", String::as_str)
    }
    /// Gives the generator on sub-group `group_index`: on its own flow, else on its INSERT return ("": none).
    /// Why: the reply marks each sub-group.
    pub fn group(&self, group_index: usize) -> &str {
        let own = self.group_flows.get(group_index).map_or("", String::as_str);
        if own.is_empty() { self.group_returns.get(group_index).map_or("", String::as_str) } else { own }
    }
}

/// The flows where the look starts, read from one status of the rack.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sources {
    /// For each strip: its input and the flow that brings it to the buses (empty: no source picked).
    pub strips: Vec<Vec<String>>,
    /// For each sub-group: the flow of its own ("": none).
    pub group_flows: Vec<String>,
    /// For each sub-group: its INSERT return while a signal comes back ("": none).
    pub group_returns: Vec<String>,
    /// For each AUXILIARY: the INTERCOM talk flow that the bus takes now ("": none).
    pub talk: Vec<String>,
}

impl Sources {
    /// Tells if no flow is picked anywhere. Why: a look then asks no path.
    pub fn is_empty(&self) -> bool {
        self.strips.iter().all(Vec::is_empty) && self.group_flows.iter().chain(&self.group_returns).chain(&self.talk).all(String::is_empty)
    }
}

/// Gives the text at `key` of a status object ("" when it is not there). Why: `sources` reads four of them.
fn text_at(owner: &Value, key: &str) -> String {
    owner[key].as_str().unwrap_or("").to_string()
}

/// Gives the start flows of one strip of the status: its input, and the flow that brings it to the buses when that
/// is another one (an INSERT return, or its EQUALISER or COMPRESSOR module). Why: tone can come in at an INSERT.
fn strip_sources(channel: &Value) -> Vec<String> {
    // The flow that is heard: the playback flow of a strip on playback, else the flow of the input in use.
    let input = if channel["replay"].as_bool().unwrap_or(false) {
        text_at(channel, "replay_flow")
    } else if channel["input_in_use"].as_u64() == Some(2) {
        channel["second"]["flow"].as_str().unwrap_or_default().to_string()
    } else {
        text_at(channel, "flow")
    };
    if input.is_empty() {
        return Vec::new();
    }
    let out = crate::plugin::strip_out(channel);
    if out.is_empty() || out == input { vec![input] } else { vec![input, out] }
}

/// Gives the INSERT return of one sub-group of the status while a signal comes back, else "".
/// Why: tone can come in at the INSERT of a sub-group.
fn group_return(group: &Value, group_index: usize) -> String {
    let comes_back = group["ins"].as_bool().unwrap_or(false) && !text_at(group, "ins_label").is_empty();
    if comes_back { crate::group_insert_return_flow(group_index) } else { String::new() }
}

/// Gives where a look starts, from the status `status` (GET /api/faders). Why: the look then needs no lock.
pub fn sources(status: &Value) -> Sources {
    let list = |key: &str| status[key].as_array().cloned().unwrap_or_default();
    let groups = list("groups");
    Sources {
        strips: list("channels").iter().map(strip_sources).collect(),
        group_flows: groups.iter().map(|group| text_at(group, "flow")).collect(),
        group_returns: groups.iter().enumerate().map(|(group_index, group)| group_return(group, group_index)).collect(),
        talk: list("aux_masters").iter().enumerate().map(|(master_index, master)| if master["talk"].as_bool().unwrap_or(false) { format!("wbs-coms-aux{}", master_index + 1) } else { String::new() }).collect(),
    }
}

/// Gives the name of the generator that writes `flow`, from its hop: the words after "generator: " of its origin,
/// else the flow id. Why: the tooltip of the mark names the generator.
fn generator_name(flow: &str, lookup: &dyn Fn(&str) -> Option<Hop>) -> String {
    lookup(flow)
        .and_then(|hop| {
            hop.inputs.into_iter().find_map(|input| match input {
                Input::Origin(origin) => Some(origin.strip_prefix("generator: ").unwrap_or(&origin).to_string()),
                Input::Flow(_) => None,
            })
        })
        .unwrap_or_else(|| flow.to_string())
}

/// Looks for tone upstream of each source of `sources`, with the path lookup `lookup`. Each flow is asked one time in
/// a look. `own_output` tells the flows that the walk does not enter (the outputs of the console).
///
/// Why: `look` gives it the registered paths. The tests give their own lookup.
pub fn look_with(sources: &Sources, own_output: &dyn Fn(&str) -> bool, lookup: &dyn Fn(&str) -> Option<Hop>) -> Found {
    let asked: RefCell<HashMap<String, Option<Hop>>> = RefCell::new(HashMap::new());
    let remembered = |flow: &str| -> Option<Hop> {
        if let Some(known) = asked.borrow().get(flow) {
            return known.clone();
        }
        let answer = lookup(flow);
        asked.borrow_mut().insert(flow.to_string(), answer.clone());
        answer
    };
    let tone_of = |starts: &[String]| -> String {
        if starts.iter().all(String::is_empty) {
            return String::new();
        }
        wbs_plugin::path::marked_upstream_with(starts, MARK, own_output, &remembered).first().map(|flow| generator_name(flow, &remembered)).unwrap_or_default()
    };
    let each = |flows: &[String]| -> Vec<String> { flows.iter().map(|flow| tone_of(std::slice::from_ref(flow))).collect() };
    Found { strips: sources.strips.iter().map(|starts| tone_of(starts)).collect(), group_flows: each(&sources.group_flows), group_returns: each(&sources.group_returns), talk: each(&sources.talk), looked: true }
}

/// What the last look found. Why: the reply, the route of the key and TONE OFF read it; the look writes it.
static FOUND: Mutex<Option<Found>> = Mutex::new(None);

/// Gives what the last look found (nothing, not looked, before the first look). Why: the only reader of `FOUND`.
pub fn found() -> Found {
    FOUND.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone().unwrap_or_default()
}

/// Keeps `now` as what the last look found. Why: the only writer of `FOUND`.
fn keep(now: Found) {
    *FOUND.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(now);
}

/// Looks now, from the rack and the registered paths, and keeps the answer. The caller must not hold the lock of the
/// rack: the look takes it for a copy, and the paths of the rack take it too.
///
/// Why: the thread `faders-tone` and TONE OFF call it.
pub fn look() -> Found {
    let sources = sources(&crate::status());
    let now = if sources.is_empty() { Found { looked: true, ..Found::default() } } else { look_with(&sources, &crate::own_out, &wbs_plugin::path::hop) };
    keep(now.clone());
    now
}

/// What a press of TONE OFF closes, or closed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Closed {
    /// The numbers (from 1) of the channels whose CHANNEL ON goes off.
    pub channels: Vec<usize>,
    /// The numbers (from 1) of the sub-groups whose own flow is taken off or whose INSERT goes out.
    pub groups: Vec<usize>,
    /// What carries tone and is not changed ("AUXILIARY 2: INTERCOM").
    pub left: Vec<String>,
}

/// Gives what a press would close in rack `state` with the marks `marks`: each marked strip whose CHANNEL ON is on, each
/// marked sub-group, and the INTERCOM talk that is left. Why: the key is lit from it, and `close` closes the same.
pub(crate) fn to_close(state: &Rack, marks: &Found) -> Closed {
    Closed {
        channels: state.strips.iter().enumerate().filter(|(strip_index, strip)| strip.on && !strip.source().is_empty() && !marks.strip(*strip_index).is_empty()).map(|(strip_index, _)| strip_index + 1).collect(),
        groups: (0..state.groups.len()).filter(|group_index| !marks.group(*group_index).is_empty()).map(|group_index| group_index + 1).collect(),
        left: marks.talk.iter().enumerate().filter(|(_, generator)| !generator.is_empty()).map(|(master_index, _)| format!("AUX {}: INTERCOM", master_index + 1)).collect(),
    }
}

/// Closes in rack `state` what `marks` marks (see the module document). Gives what it closed, and the sub-groups (from
/// 0) whose INSERT went out: the caller lets their wiring go after the lock.
///
/// Why: `tone_off` calls it under the lock; the tests call it on a rack of their own.
pub(crate) fn close(state: &mut Rack, marks: &Found) -> (Closed, Vec<usize>) {
    let closed = to_close(state, marks);
    for number in &closed.channels {
        state.strips[number - 1].on = false;
    }
    let mut unwired = Vec::new();
    for number in &closed.groups {
        let group_index = number - 1;
        let group = &mut state.groups[group_index];
        if marks.group_flows.get(group_index).is_some_and(|generator| !generator.is_empty()) {
            group.flow.clear();
            group.label.clear();
            group.channels = 0;
            group.peak.clear();
        }
        if group.point && marks.group_returns.get(group_index).is_some_and(|generator| !generator.is_empty()) {
            group.point = false;
            group.insert_label.clear();
            unwired.push(group_index);
        }
    }
    (closed, unwired)
}

/// Closes under the lock of the rack what `marks` marks, then lets the wiring of each INSERT that went out go, and
/// forgets the marks of the sub-groups that it changed. Why: `tone_off` does it two times.
fn close_now(marks: &Found) -> Closed {
    let (closed, unwired) = close(&mut lock(rack()), marks);
    if !closed.groups.is_empty() {
        REVISION.fetch_add(1, Ordering::AcqRel);
    }
    for group_index in unwired {
        crate::link(Slot::Group(group_index), GROUP_INSERT_SLOT, false);
    }
    closed
}

/// TONE OFF: closes what the last look marked, looks one time more and closes what is new, then looks again so that
/// the reply is true. `pressed` false does nothing. The caller must not hold the lock of the rack.
///
/// Why: POST /api/faders {"tone_off": true} calls it. One press, also on air: it only turns things off.
pub fn tone_off(pressed: bool) {
    if !pressed {
        return;
    }
    let first = close_now(&found());
    let second = close_now(&look());
    if !first.groups.is_empty() || !second.groups.is_empty() {
        look();
    }
    wbs_log::information("faders", &format!("TONE OFF: channels {:?} then {:?}, sub-groups {:?} then {:?}, left {:?}", first.channels, second.channels, first.groups, second.groups, second.left));
}

/// Gives the reply of GET /api/faders/tone, for the TONE OFF key: `on_console` (a press would change something, or
/// something is left), the channels and sub-groups that a press would close, what is left, and `looked`.
pub fn status() -> Value {
    let marks = found();
    let closed = to_close(&lock(rack()), &marks);
    json!({"on_console": on_console(&closed), "channels": closed.channels, "groups": closed.groups, "left": closed.left, "looked": marks.looked})
}

/// Tells if a press would change something, or something is left. Why: the key is lit from it.
pub fn on_console(closed: &Closed) -> bool {
    !(closed.channels.is_empty() && closed.groups.is_empty() && closed.left.is_empty())
}

/// Starts the thread `faders-tone`: a look once a second, and at once (within 0.1 s) after a change of a source or
/// an insert (`REVISION`). Why: `start` calls it one time; the marks are then true with no page open.
pub fn start() {
    wbs_plugin::spawn_named("faders-tone", || {
        let mut looked_at = Instant::now() - LOOK_EVERY;
        let mut revision = u64::MAX;
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let revision_now = REVISION.load(Ordering::Acquire);
            if revision_now != revision || looked_at.elapsed() >= LOOK_EVERY {
                revision = revision_now;
                looked_at = Instant::now();
                look();
            }
        }
    });
}

#[cfg(test)]
#[path = "tone_tests.rs"]
mod tests;
