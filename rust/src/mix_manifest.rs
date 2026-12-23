// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! What the console masters M1 and M2 are made of: the channels that are on and assigned to them.
//!
//! Why: the user, 2026-12-22: "I want to be able to see in the audio flux capacitor all the channels that make up the master M1 M2 ... so a user can pick a
//! track and jump back to the source". Registered with `wbs_rackio::manifest` once, by `lib.rs` `start`. A channel gives its pan (-1 ... +1) from its PAN knob.

use crate::status;
use wbs_rackio::manifest::{MixManifest, MixSource};

/// Gives the manifests of M1 and M2 from the channels of the console.
pub(crate) fn manifests() -> Vec<MixManifest> {
    let console = status();
    let master_flow = console["buses"]["master"]["flow"].as_str().unwrap_or("wbs-faders-master").to_string();
    let mut first = MixManifest { master: "M1".into(), flow: master_flow.clone(), label: "FADERS MASTER".into(), sources: Vec::new() };
    let mut second = MixManifest { master: "M2".into(), flow: master_flow, label: "FADERS MASTER".into(), sources: Vec::new() };
    for channel in console["channels"].as_array().into_iter().flatten() {
        let flow = channel["flow"].as_str().unwrap_or_default();
        if flow.is_empty() || !channel["on"].as_bool().unwrap_or(false) {
            continue;
        }
        let number = channel["ch"].as_u64().unwrap_or(0);
        let label = match channel["label"].as_str().unwrap_or_default() {
            "" => format!("CH {number}"),
            named => format!("CH {number} {named}"),
        };
        let source = MixSource {
            flow: flow.to_string(), label, owner: "FADERS".into(), view: "faders".into(), level_decibels: channel["level_db"].as_f64().unwrap_or(0.0),
            channels: channel["dbfs"].as_array().map_or(1, Vec::len).max(1), rate_hertz: 48_000, pan: channel["pan"].as_f64(), delay_samples: None,
        };
        if channel["m1"].as_bool().unwrap_or(false) {
            first.sources.push(source.clone());
        }
        if channel["m2"].as_bool().unwrap_or(false) {
            second.sources.push(source);
        }
    }
    vec![first, second]
}
