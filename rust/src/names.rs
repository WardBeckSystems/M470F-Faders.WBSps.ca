// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The names of the wiring of the rack: the insert module of each strip and group, and the send and return flows.
//!
//! Why a separate file: the names are pure functions. The API (Application Programming Interface), the inserts, the signal path (plugin.rs) and the tests
//! use them, and other modules depend on the same names (the FILTERS and COMPRESSOR racks, the ROUTER).

use crate::{INSERTS, PLACED, WIDE};

/// Gives the rack module of insert `which` (0 equaliser, 1 COMPRESSOR) of strip `k` (0-based).
///
/// - The equaliser, by bank of eight (user, 2026-12-10): channel 1-8 the M462Bs, 9-16 the M462As, 17-24 the M462s, copies .11 … .18.
///   Channel 25-48 use the same three models at copies .51 … .58.
/// - COMPRESSOR: channel n → M466.n. Channel 25-48 → M466.51 … M466.74.
/// - channel 49-128 (user, 2026-12-13: "Make the console 128 channels wide"): copy 100 + n of both, the equaliser model going on
///   round by bank (channel 49-56 M462B.149 … .156, 57-64 M462A.157 …, 65-72 M462.165 …), the COMPRESSOR M466.149 … .228.
///   Copies 1-99 were full (the sub-groups' .31-.38, the INTERCOM's .41-.48), so the racks take copies up to 999.
///
/// Why: each strip has its own modules in the FILTERS and COMPRESSOR racks. No two strips share a module.
pub fn insert_module(strip_index: usize, which: usize) -> String {
    if strip_index >= WIDE {
        let model = if which == 0 { ["M462B", "M462A", "M462"][(strip_index / 8) % 3] } else { "M466" };
        return format!("{model}.{}", 101 + strip_index);
    }
    let (placed_index, second_bank) = (strip_index % PLACED, strip_index >= PLACED);
    if which == 0 {
        let model = ["M462B", "M462A", "M462"][(placed_index / 8).min(2)];
        format!("{model}.{}", if second_bank { 51 } else { 11 } + placed_index % 8)
    } else if second_bank {
        format!("M466.{}", 51 + placed_index)
    } else if placed_index == 0 {
        "M466".to_string()
    } else {
        format!("M466.{}", placed_index + 1)
    }
}
/// Gives the rack module of insert `which` of sub-group `g` (0-based): M462B.31 … .38, M466.31 … .38.
///
/// Why: the sub-groups have their own modules, apart from the strips.
pub fn group_insert_module(group_index: usize, which: usize) -> String {
    format!("{}.{}", if which == 0 { "M462B" } else { "M466" }, 31 + group_index)
}
/// Gives the flow of the INSERT point send of strip `k`. Why: the ROUTER patches it.
pub fn insert_send_flow(strip_index: usize) -> String {
    format!("wbs-faders-ins-{}", strip_index + 1)
}
/// Gives the flow of the `PRE EQ INSERT` send of strip `strip_index`. Why: the ROUTER patches it.
pub fn before_equaliser_send_flow(strip_index: usize) -> String {
    format!("wbs-faders-preeqins-{}", strip_index + 1)
}
/// Gives the `PRE EQ INSERT` return of strip `strip_index` in the ROUTER. Why: the worker reads it.
pub fn before_equaliser_return_flow(strip_index: usize) -> String {
    format!("wbs-router-ins-preeq-ch-{}", strip_index + 1)
}
/// Gives the flow of the POST FADER INSERT send of strip `strip_index`. Why: the ROUTER patches it.
pub fn after_fader_send_flow(strip_index: usize) -> String {
    format!("wbs-faders-postins-{}", strip_index + 1)
}
/// Gives the POST FADER INSERT return of strip `strip_index` in the ROUTER. Why: the worker reads it.
pub fn after_fader_return_flow(strip_index: usize) -> String {
    format!("wbs-router-ins-post-ch-{}", strip_index + 1)
}
/// Gives the flow of the INSERT point send of sub-group `g`. Why: the ROUTER patches it.
pub fn group_insert_send_flow(group_index: usize) -> String {
    format!("wbs-faders-gins-{}", group_index + 1)
}
/// Gives the INSERT point return of strip `k`: the insert return destination of the ROUTER. Why: the worker reads it.
pub fn insert_return_flow(strip_index: usize) -> String {
    format!("wbs-router-ins-ch-{}", strip_index + 1)
}
/// Gives the INSERT point return of sub-group `g` in the ROUTER. Why: the worker reads it.
pub fn group_insert_return_flow(group_index: usize) -> String {
    format!("wbs-router-ins-sg-{}", group_index + 1)
}
/// Gives the flow that sub-group `g` sends to its insert `which` (2 channels). Why: the insert module takes it as its source.
pub fn group_send_flow(group_index: usize, which: usize) -> String {
    format!("wbs-faders-g{}-{}", INSERTS[which], group_index + 1)
}
/// Gives the output flow of a rack module, with the same name as apps/racks gives it. Why: the return of an insert.
pub fn rack_out(id: &str) -> String {
    format!("wbs-rack-{}", id.to_ascii_lowercase().replace('.', "-"))
}
/// Gives the flow that strip `k` sends to its insert `which`. Why: the insert module takes it as its source.
pub fn send_flow(strip_index: usize, which: usize) -> String {
    format!("wbs-faders-{}-{}", INSERTS[which], strip_index + 1)
}
/// Gives the flow that carries the signal of strip `k` after its inserts (`flow`: its input).
///
/// Why: the signal path shows where the signal of a strip comes from.
pub fn after_inserts(strip_index: usize, flow: &str, inserts: [bool; 2]) -> String {
    match (inserts[0], inserts[1]) {
        (_, true) => rack_out(&insert_module(strip_index, 1)),
        (true, false) => rack_out(&insert_module(strip_index, 0)),
        _ => flow.to_string(),
    }
}
/// Gives the flow that feeds insert `which` of strip `k`: the input, or the output of the equaliser when both inserts are in.
///
/// Why: the signal path of an insert send.
pub fn insert_feed(strip_index: usize, flow: &str, inserts: [bool; 2], which: usize) -> String {
    if which == 1 && inserts[0] { rack_out(&insert_module(strip_index, 0)) } else { flow.to_string() }
}
