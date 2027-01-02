// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The work around the inputs of the rack that is not for the audio thread: the names of the sources, the error text,
//! the save, and the summing outputs that come and go. It runs on the opener thread (wbs_rackio opener.rs).
//!
//! Why a separate file: worker.rs is the audio loop, which opens no file and allocates nothing
//! (WardBeckSystems/WBSps.ca-Site-building-tools#64).

use crate::auxiliary::WIDEST;
use crate::inserts::{set_insert_label, Slot};
use crate::{auxiliary_widths, FIRST_ROUTER_POINT, rack, summing_output, summing_outputs_wanted, Rack, GROUPS, INSERT_NAME, INSERT_SLOTS, RATE, STRIPS, SUBS, SUMMING_OUTPUTS};
use std::sync::Arc;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::opener::{Clerk, Tried};
use wbs_rackio::{lock, MAXIMUM_CHANNELS, RING_SECONDS};

/// The places of the opener: the inputs of the strips and of the sub-groups, then the returns of the inserts, then the
/// talk flows of the INTERCOM.
pub(crate) const INPUTS: usize = STRIPS + GROUPS;
pub(crate) const RETURNS: usize = INPUTS * INSERT_SLOTS;
pub(crate) const TALKS: usize = 4;
pub(crate) const FIRST_RETURN: usize = INPUTS;
pub(crate) const FIRST_TALK: usize = FIRST_RETURN + RETURNS;
pub(crate) const FIRST_FEED: usize = FIRST_TALK + TALKS;
/// The second inputs of the strips come after every older place.
pub(crate) const FIRST_SECOND: usize = FIRST_FEED + crate::tracks::FEEDS;
pub(crate) const PLACES: usize = FIRST_SECOND + STRIPS;

/// Puts the name `now` of the flow `source_flow` in `label`, when the strip or sub-group still has that flow. A flow with no name
/// of its own gives its id, and that is no name. Gives true when the name changed.
///
/// Why: the last known name is saved, and the face shows it when the source is gone (XTM (Ward-Beck XTM console)#161).
pub(crate) fn keep_name(flow: &str, label: &mut String, source_flow: &str, now: String) -> bool {
    if flow != source_flow || now.is_empty() || now == source_flow || now == *label {
        return false;
    }
    *label = now;
    true
}

/// The clerk of the rack.
pub(crate) struct FadersClerk;

impl Clerk for FadersClerk {
    /// Notes the names and what is wrong with the inputs that were not open, and makes the summing outputs that are due.
    fn settle(&mut self, tried: &mut [Tried]) {
        // A flow that was not looked for now keeps what was wrong with it.
        let mut named = false;
        for entry in tried.iter_mut().filter(|entry| entry.is_new) {
            match entry.place {
                FIRST_SECOND.. => {
                    let (problem, new_name) = crate::second_input::settle(entry);
                    entry.problem = problem.unwrap_or_default();
                    named |= new_name;
                }
                FIRST_TALK.. => {} // the talk and the direct track feeds
                FIRST_RETURN.. => entry.problem = settle_return(entry).unwrap_or_default(),
                _ => {
                    let (problem, new_name) = settle_input(entry);
                    entry.problem = problem.unwrap_or_default();
                    named |= new_name;
                }
            }
        }
        // The talk and the direct track feeds have no error text; the second inputs of the strips do.
        let has_text = |entry: &&Tried| entry.place < FIRST_TALK || entry.place >= FIRST_SECOND;
        let (returns, inputs): (Vec<&Tried>, Vec<&Tried>) = tried.iter().filter(has_text).partition(|entry| (FIRST_RETURN..FIRST_TALK).contains(&entry.place));
        let problems: Vec<&str> = returns.iter().chain(&inputs).map(|entry| entry.problem.as_str()).filter(|problem| !problem.is_empty()).collect();
        let any_missing = tried.iter().any(|entry| has_text(&entry));
        {
            let mut state = lock(rack());
            let state = &mut *state;
            make_room_for_meters(state);
            let any_flow = state.strips.iter().flat_map(|strip| [&strip.flow, &strip.inputs.second.flow]).chain(state.groups.iter().map(|group| &group.flow)).any(|flow| !flow.is_empty());
            if any_missing {
                state.error = problems.join("; ");
            } else if !any_flow || !state.error.contains("Hz") {
                state.error.clear();
            }
        }
        if named {
            crate::store::save(); // the name stays beside its flow for the day that the source is gone
        }
        sync_summing_outputs();
        crate::listen::publish();
        crate::tracks::sync_outputs();
    }
}

/// Notes the label of the signal that comes back into an INSERT point. Gives what is wrong with a return that is not there.
fn settle_return(entry: &Tried) -> Option<String> {
    let return_index = entry.place - FIRST_RETURN;
    let (owner, slot) = (Slot::of(return_index / INSERT_SLOTS), return_index % INSERT_SLOTS);
    let is_router_point = slot >= FIRST_ROUTER_POINT;
    if is_router_point {
        set_insert_label(owner, slot, entry.reader.as_ref().map(|opened| opened.label()).unwrap_or_default());
    }
    match (&entry.reader, slot) {
        (Some(_), _) => None,
        (None, _) if is_router_point => Some(format!("{} {}: {} not found (dry)", owner.name(), INSERT_NAME[slot], entry.source)),
        (None, _) => Some(format!("{} {}: {} not running (dry)", owner.name(), INSERT_NAME[slot], owner.module(slot))),
    }
}

/// Notes the name and the width of the source of a strip or a sub-group, and refuses one that is too wide. Gives what is
/// wrong with it, and true when its name changed.
fn settle_input(entry: &mut Tried) -> (Option<String>, bool) {
    let input_index = entry.place;
    let owner_name = if input_index < STRIPS { format!("CH {}", input_index + 1) } else { format!("SUB-GROUP {}", input_index - STRIPS + 1) };
    let Some(opened) = &entry.reader else {
        return (Some(format!("{owner_name}: {} not found", entry.source)), false);
    };
    let (channels, rate, name) = (opened.channels(), opened.rate(), opened.label());
    if !(1..=MAXIMUM_CHANNELS).contains(&channels) {
        entry.reader = None;
        return (Some(format!("{owner_name}: {channels} channels (1 … {MAXIMUM_CHANNELS})")), false);
    }
    let mut guard = lock(rack());
    let state = &mut *guard;
    let (flow, label) = if input_index < STRIPS {
        let strip = &mut state.strips[input_index];
        (&strip.flow, &mut strip.label)
    } else {
        let group = &mut state.groups[input_index - STRIPS];
        if group.flow == entry.source {
            group.channels = channels;
        }
        (&group.flow, &mut group.label)
    };
    let named = keep_name(flow, label, &entry.source, name);
    ((rate != RATE).then(|| format!("{owner_name}: {rate} Hz (the bucket runs at 48 kHz)")), named)
}

/// Gives each meter room for the channels of its source. Why: the audio thread then holds the peaks with no allocation.
fn make_room_for_meters(state: &mut Rack) {
    let make_room = |peak: &mut Vec<f32>, width: usize| peak.reserve(width.saturating_sub(peak.len()));
    state.strips.iter_mut().for_each(|strip| make_room(&mut strip.peak, 2));
    state.strips.iter_mut().flat_map(|strip| strip.inputs.peaks.iter_mut()).for_each(|peak| make_room(peak, 2));
    state.groups.iter_mut().for_each(|group| make_room(&mut group.peak, group.channels.max(1)));
    state.auxiliary_peak.iter_mut().for_each(|peak| make_room(peak, WIDEST));
}

/// Tells if each summing output that has a signal routed to it is there at its width, and no other. It allocates nothing.
pub(crate) fn summing_outputs_are_right(state: &Rack) -> bool {
    let want = summing_outputs_wanted(&state.strips, &state.groups);
    let widths = summing_widths(state);
    (0..SUMMING_OUTPUTS).all(|output_index| state.summing_outputs[output_index].as_ref().map(|flow| flow.channel_count) == want[output_index].then_some(widths[output_index]))
}

/// Gives the width of each summing output: a SUB is mono, an AUXILIARY as wide as its bus.
fn summing_widths(state: &Rack) -> [usize; SUMMING_OUTPUTS] {
    let widths = auxiliary_widths(&state.groups);
    std::array::from_fn(|output_index| if output_index < SUBS { 1 } else { widths[output_index - SUBS] })
}

/// Makes each summing output that has a signal routed to it now, and closes each one that has none.
///
/// Why: the summing outputs exist only while a signal is routed to them (user, 2026-12-06: "all the S1- and Auxes
/// should be created dynamically"). No flow is made or closed under the lock of the rack: the audio thread takes it too.
/// The audio thread writes them under that lock, so it never writes one that was taken out here.
pub(crate) fn sync_summing_outputs() {
    for output_index in 0..SUMMING_OUTPUTS {
        let (wanted, width, before) = {
            let mut state = lock(rack());
            let wanted = summing_outputs_wanted(&state.strips, &state.groups)[output_index];
            let width = summing_widths(&state)[output_index];
            let present = &mut state.summing_outputs[output_index];
            // Not wanted, or a new width: the old flow goes.
            let before = present.take_if(|flow| !wanted || flow.channel_count != width);
            (wanted && present.is_none(), width, before)
        };
        if let Some(flow) = before {
            wbs_mxl::unregister_flow(&flow.flow_id);
            flow.close();
            if !wanted {
                wbs_log::information("faders", &format!("summing output {} closed (nothing routed to it)", flow.flow_id));
            }
        }
        if wanted {
            let (id, output_label) = summing_output(output_index);
            let media_engine = engine();
            let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), &id, &output_label, RATE, width, RATE as usize * RING_SECONDS, 256, "rack"));
            wbs_mxl::register_flow(flow.clone());
            wbs_log::information("faders", &format!("summing output {id} ({output_label}) made"));
            lock(rack()).summing_outputs[output_index] = Some(flow);
        }
    }
}
