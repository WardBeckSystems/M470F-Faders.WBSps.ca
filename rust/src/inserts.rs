// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The inserts of the strips and the sub-groups: the sends, and the wiring to the FILTERS and COMPRESSOR racks over
//! their own API (Application Programming Interface).
//!
//! Why a separate file: the wiring of the inserts is one job. A plugin talks to another plugin only through the host
//! (POST /api/racks), never through its crate. lib.rs calls `link` from POST and `start`; worker.rs reads the returns.

use crate::{after_fader_return_flow, after_fader_send_flow, before_equaliser_return_flow, before_equaliser_send_flow, group_insert_return_flow, group_insert_send_flow, group_insert_module, group_send_flow, insert_return_flow, insert_send_flow, insert_module, rack, rack_out, send_flow, Rack, AFTER_FADER_SLOT, BEFORE_FADER_SLOT, FIRST_ROUTER_POINT, INSERT_NAME, BEFORE_EQUALISER_SLOT, RATE, STRIPS};
use serde_json::{json, Value};
use std::sync::Arc;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, RING_SECONDS};

/// Sends a POST to /api/racks through the host, and logs an error.
///
/// Why: the inserts point the rack modules at their sends. A plugin talks to another plugin only through the host.
fn rack_post(body: Value) {
    match wbs_plugin::route_post("/api/racks", &body.to_string()) {
        Some(Ok(_)) => {}
        Some(Err(error)) => wbs_log::warn("faders", &format!("racks: {error}")),
        None => wbs_log::warn("faders", "racks: no /api/racks in this TAP"),
    }
}

/// Gives the source of a rack module now (None: the module does not run).
///
/// Why: when an insert goes out, the rack clears the source of the module only if it is still the send of the rack.
fn rack_source(id: &str) -> Option<String> {
    let Some(Ok(wbs_plugin::reply::Reply::Json(_, body))) = wbs_plugin::route_get("/api/racks", "") else { return None };
    let reply: Value = serde_json::from_slice(&body).ok()?;
    reply.pointer(&format!("/racks/{}/source", id.replace('~', "~0").replace('/', "~1"))).and_then(Value::as_str).map(str::to_string)
}

/// The owner of an insert: strip k or sub-group g (both 0-based).
///
/// Why: the strips and the sub-groups have the same three inserts, with different names and modules. A strip also has the
/// `PRE EQ` and POST FADER points; a sub-group has none, and its names for them are empty.
#[derive(Clone, Copy)]
pub(crate) enum Slot {
    Strip(usize),
    Group(usize),
}

impl Slot {
    /// Gives the rack module of insert `w` (0 equaliser, 1 COMPRESSOR).
    pub(crate) fn module(self, slot: usize) -> String {
        match self {
            Slot::Strip(k) => insert_module(k, slot),
            Slot::Group(g) => group_insert_module(g, slot),
        }
    }
    /// Gives the send flow of insert `slot` ("" for a point that a sub-group does not have).
    pub(crate) fn send(self, slot: usize) -> String {
        match (self, slot) {
            (Slot::Strip(strip_index), BEFORE_FADER_SLOT) => insert_send_flow(strip_index),
            (Slot::Strip(strip_index), BEFORE_EQUALISER_SLOT) => before_equaliser_send_flow(strip_index),
            (Slot::Strip(strip_index), AFTER_FADER_SLOT) => after_fader_send_flow(strip_index),
            (Slot::Group(group_index), BEFORE_FADER_SLOT) => group_insert_send_flow(group_index),
            (Slot::Group(_), BEFORE_EQUALISER_SLOT | AFTER_FADER_SLOT) => String::new(),
            (Slot::Strip(strip_index), _) => send_flow(strip_index, slot),
            (Slot::Group(group_index), _) => group_send_flow(group_index, slot),
        }
    }
    /// Gives the return flow of insert `slot`: the output of the rack module, or the ROUTER return of an INSERT point
    /// ("" for a point that a sub-group does not have).
    pub(crate) fn return_flow(self, slot: usize) -> String {
        match (self, slot) {
            (Slot::Strip(strip_index), BEFORE_FADER_SLOT) => insert_return_flow(strip_index),
            (Slot::Strip(strip_index), BEFORE_EQUALISER_SLOT) => before_equaliser_return_flow(strip_index),
            (Slot::Strip(strip_index), AFTER_FADER_SLOT) => after_fader_return_flow(strip_index),
            (Slot::Group(group_index), BEFORE_FADER_SLOT) => group_insert_return_flow(group_index),
            (Slot::Group(_), BEFORE_EQUALISER_SLOT | AFTER_FADER_SLOT) => String::new(),
            _ => rack_out(&self.module(slot)),
        }
    }
    /// Tells if insert `slot` is switched in now.
    fn on(self, state: &Rack, slot: usize) -> bool {
        match self {
            Slot::Strip(strip_index) => state.strips[strip_index].switches()[slot],
            Slot::Group(group_index) => match slot {
                BEFORE_FADER_SLOT => state.groups[group_index].point,
                BEFORE_EQUALISER_SLOT | AFTER_FADER_SLOT => false,
                _ => state.groups[group_index].inserts[slot],
            },
        }
    }
    /// Tells if insert `w` is wired now: switched in, and (for a channel) a flow is assigned. A channel without a flow
    /// keeps its switches, but has no send, no module and no return (user, 2026-12-12: "it should grow ONLY if there
    /// is something assigned").
    pub(crate) fn wired(self, state: &Rack, slot: usize) -> bool {
        self.on(state, slot) && match self {
            Slot::Strip(k) => !state.strips[k].flow.is_empty(),
            Slot::Group(_) => true,
        }
    }
    /// Gives the index in Rack::sends (and in the returns of the worker, / W).
    fn index(self) -> usize {
        match self {
            Slot::Strip(k) => k,
            Slot::Group(g) => STRIPS + g,
        }
    }
    /// Gives the owner of index `i` (the reverse of `index`).
    pub(crate) fn of(index: usize) -> Slot {
        if index < STRIPS { Slot::Strip(index) } else { Slot::Group(index - STRIPS) }
    }
    /// Gives the name for the logs and errors: "CH n" or "SUB-GROUP n".
    pub(crate) fn name(self) -> String {
        match self {
            Slot::Strip(k) => format!("CH {}", k + 1),
            Slot::Group(g) => format!("SUB-GROUP {}", g + 1),
        }
    }
    /// Gives the width of the send: the width of the strip, or 2 for the folded stereo of a sub-group.
    pub(crate) fn channels(self, state: &Rack) -> usize {
        match self {
            Slot::Strip(k) => if state.strips[k].stereo { 2 } else { 1 },
            Slot::Group(_) => 2,
        }
    }
    /// Gives the label of the send of insert `w`, for example "M470F CH 3 EQ SEND".
    pub(crate) fn label(self, state: &Rack, slot: usize) -> String {
        match self {
            Slot::Strip(k) => format!("M470F {} {} {} SEND", if state.strips[k].stereo { "ST" } else { "CH" }, k + 1, INSERT_NAME[slot]),
            Slot::Group(g) => format!("M473 SUB-GROUP {} {} SEND", g + 1, INSERT_NAME[slot]),
        }
    }
}

/// Makes the send flow of insert `w` of `at` once, and gives it.
///
/// Why: the module or the ROUTER needs the send before the worker writes it.
fn ensure_send(state: &mut Rack, owner: Slot, slot: usize) -> Arc<MxlFlow> {
    if let Some(flow) = &state.sends[owner.index()][slot] {
        return flow.clone();
    }
    let (id, channels, label) = (owner.send(slot), owner.channels(state), owner.label(state, slot));
    let media_engine = engine();
    let flow = Arc::new(MxlFlow::new(&media_engine.shared_memory_base_folder(), &media_engine.domain_id(), &id, &label, RATE, channels, RATE as usize * RING_SECONDS, 256, "rack"));
    wbs_mxl::register_flow(flow.clone());
    wbs_log::information("faders", &format!("writing {id} ({channels} ch) to {}", if slot >= FIRST_ROUTER_POINT { "the ROUTER".to_string() } else { owner.module(slot) }));
    state.sends[owner.index()][slot] = Some(flow.clone());
    flow
}

/// Wires insert `w` of a strip or a sub-group in or out.
///
/// - In: the rack makes the send and points the module at it.
/// - Out: the rack clears the source of the module (only if it is still the send of the rack) and closes the send.
/// - An INSERT point (slot 2 and up) has no module: the rack only makes or closes its send. The ROUTER does the rest.
///
/// Why: POST and `start` call it when an insert changes.
pub(crate) fn link(owner: Slot, slot: usize, on: bool) {
    let is_router_point = slot >= FIRST_ROUTER_POINT;
    let id = if is_router_point { String::new() } else { owner.module(slot) };
    let send = owner.send(slot);
    if is_router_point && on {
        ensure_send(&mut lock(rack()), owner, slot);
        wbs_log::information("faders", &format!("{} {} in: {send} → the ROUTER, back from {}", owner.name(), INSERT_NAME[slot], owner.return_flow(slot)));
    } else if on {
        ensure_send(&mut lock(rack()), owner, slot);
        rack_post(json!({"id": id, "source": send}));
        wbs_log::information("faders", &format!("{} {} in: {id}", owner.name(), INSERT_NAME[slot]));
    } else {
        if !is_router_point && rack_source(&id).as_deref() == Some(send.as_str()) {
            rack_post(json!({"id": id, "source": ""}));
        }
        if let Some(flow) = lock(rack()).sends[owner.index()][slot].take() {
            wbs_mxl::unregister_flow(&flow.flow_id);
            flow.close();
        }
        wbs_log::information("faders", &format!("{} {} out", owner.name(), INSERT_NAME[slot]));
    }
}

/// Sets the label of the signal that comes back into an INSERT point ("" while none comes).
///
/// Why: GET shows it, and the signal path uses the return only while a signal comes back.
pub(crate) fn set_insert_label(owner: Slot, slot: usize, label: String) {
    let mut state = lock(rack());
    match owner {
        Slot::Strip(strip_index) => match slot {
            BEFORE_EQUALISER_SLOT => state.strips[strip_index].before_equaliser_label = label,
            AFTER_FADER_SLOT => state.strips[strip_index].after_fader_label = label,
            _ => state.strips[strip_index].insert_label = label,
        },
        Slot::Group(group_index) => state.groups[group_index].insert_label = label,
    }
}
