// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! "On air", worked out from the whole path (XTM (Ward-Beck XTM console) issue 401): a strip is on air when it has a
//! source and its gain reaches MASTER, straight or through a sub-group.
//!
//! Why a separate file: this is one rule, from the gains that the mix uses (`Strip::coefficients_with_amplifier`,
//! `Group::coefficients`), with no audio. Lamps, loudspeaker mutes and camera tallies all read its answer, so that
//! they agree. It is not the ON AIR light of a venue: that one follows the show.
//!
//! The rule:
//! - A strip with no source is not on air. A source that is selected but gone still counts: it can come back.
//! - Else its gain is the largest of: its share on MASTER 1, on MASTER 2, and its share on each SUB times the gain of
//!   that sub-group onto MASTER. CHANNEL ON, the fader, the GCA (group control amplifier), PAN, the assigns and solo
//!   in place are all in these gains. An AUXILIARY send alone is not on air.
//! - A sub-group is on air when its gain onto MASTER, times what feeds it, is open: 1 for a flow of its own, else the
//!   largest share that a strip with a source puts on its SUB.
//! - Open at `OPEN_DECIBELS` or more; closed under `CLOSE_DECIBELS`; between them the state stays. So a fader that
//!   rests at the edge does not make the tally chatter. The fader ends at -80 decibels, where it is off.
//! - The target gains count, not the ramped ones: the answer does not wait for the ramp.
//!
//! The console has no master fader: MASTER is the plain sum. A later master fader must be added here.
//!
//! `follow` runs under the lock of the rack after each change (`post`): it works the state out (`update`) and gives
//! each change to the thread `faders-on-air`, which sets the tally at once (`wbs_tally::set`). The parameter registry
//! reads the same value up to about 0.4 seconds later, and the parameters are marked `own_tally`. The changes are
//! given under the lock, so that the thread gets them in the order of the changes. After the saved rack is read,
//! `start` gives every tally (`tell_all`): a change that came before the thread was there is then not lost.

use crate::{group_control_amplifier_gain, Group, Rack, Strip, GROUPS};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

/// A path with this gain or more is open, decibels.
pub const OPEN_DECIBELS: f64 = -75.0;
/// A path under this gain is closed, decibels. Between the two the state stays as it was.
pub const CLOSE_DECIBELS: f64 = -78.0;
/// The same two levels under the names of the PRE rule of the auxiliary masters (before_fader_rule.rs, XTM issue 433).
pub const OPEN_FROM_DECIBELS: f64 = OPEN_DECIBELS;
pub const CLOSED_BELOW_DECIBELS: f64 = CLOSE_DECIBELS;

/// Tells if a fader at `level_decibels` is open: open from −75 decibels, closed below −78 decibels, and between the two
/// it stays as it was (`was_open`).
///
/// Why: a fader that rests near one level must not open and close with each small move.
pub fn stays_open(was_open: bool, level_decibels: f64) -> bool {
    if level_decibels >= OPEN_DECIBELS {
        true
    } else if level_decibels < CLOSE_DECIBELS {
        false
    } else {
        was_open
    }
}

/// Tells if a strip is on air in the simple form, from the strip alone (the whole rule is `update`): it has a source that is heard, CHANNEL
/// ON is in, its fader with its GCA (Group Control Amplifier) is open, and it is assigned to a master or a SUB.
///
/// Why: the tally of each of the two inputs of a strip follows it (second_input.rs, XTM #429).
pub fn strip_is_on_air(strip: &crate::Strip) -> bool {
    !strip.source().is_empty() && strip.on && strip.fader_is_open && (strip.master_1 || strip.master_2 || strip.subs.contains(&true))
}

/// What is on air now: each strip, each sub-group, and any of them.
#[derive(Clone, Debug, PartialEq)]
pub struct OnAir {
    pub strips: Vec<bool>,
    pub groups: [bool; GROUPS],
    pub any: bool,
}

impl OnAir {
    /// Makes the state of a rack where nothing is on air yet. Why: `Rack::new`; `update` then works it out.
    pub fn new(strip_count: usize) -> OnAir {
        OnAir { strips: vec![false; strip_count], groups: [false; GROUPS], any: false }
    }
}

/// One tally that changed: its parameter path, its label and its new value.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub label: String,
    pub on_air: bool,
}

/// Gives the path and the label of the tally of strip `number` (1 …). Why: the parameters and the fast tally use the same.
pub fn strip_tally(number: usize) -> (String, String) {
    (format!("faders/{number}/on_air"), format!("FADERS {number} · ON AIR"))
}
/// Gives the path and the label of the tally of sub-group `number` (1 …).
pub fn group_tally(number: usize) -> (String, String) {
    (format!("faders/group/{number}/on_air"), format!("M473 SUB {number} · ON AIR"))
}
/// The path and the label of the tally of the whole console.
pub const ANY_TALLY: (&str, &str) = ("faders/on_air", "FADERS · ANY ON AIR");

/// Gives the gain of a sub-group onto MASTER: the larger of its two master coefficients.
fn group_to_master(group: &Group) -> f64 {
    let coefficients = group.coefficients();
    coefficients[0].max(coefficients[1])
}

/// Gives the gain of a strip onto MASTER, straight or through a sub-group; 0 with no source.
pub(crate) fn strip_gain(strip: &Strip, any_solo: bool, amplifier_gain: f64, groups: &[Group]) -> f64 {
    if strip.source().is_empty() {
        return 0.0;
    }
    let coefficients = strip.coefficients_with_amplifier(any_solo, amplifier_gain);
    let straight = coefficients[0].max(coefficients[1]);
    let through_groups = groups.iter().enumerate().map(|(group_index, group)| coefficients[2 + group_index] * group_to_master(group));
    through_groups.fold(straight, f64::max)
}

/// Gives the gain of a sub-group's signal onto MASTER: its gain onto MASTER times `feed`.
pub(crate) fn group_gain(group: &Group, feed: f64) -> f64 {
    group_to_master(group) * feed
}

/// Tells if a path with `gain` is open, from what it was: open at `OPEN_DECIBELS`, closed under `CLOSE_DECIBELS`.
pub(crate) fn gain_stays_open(was_open: bool, gain: f64) -> bool {
    if gain <= 0.0 {
        return false;
    }
    let decibels = 20.0 * gain.log10();
    if was_open { decibels >= CLOSE_DECIBELS } else { decibels >= OPEN_DECIBELS }
}

/// Works out what is on air in rack `state`, keeps it there, and gives each tally that changed.
///
/// Why: `post` and `start` call it under the lock, so the reply of GET /api/faders and the tallies hold the state of
/// the settings at once.
pub(crate) fn update(state: &mut Rack) -> Vec<Change> {
    let any_solo = state.solo_in_place && state.strips.iter().any(|strip| strip.solo);
    let mut changes = Vec::new();
    let mut note = |was: &mut bool, now: bool, tally: (String, String)| {
        if *was != now {
            *was = now;
            changes.push(Change { path: tally.0, label: tally.1, on_air: now });
        }
    };
    let Rack { strips, groups, group_control_amplifiers, on_air, .. } = state;
    on_air.strips.resize(strips.len(), false);
    // What each SUB gets from the strips with a source: the largest share.
    let mut feeds = [0.0_f64; GROUPS];
    for (strip_index, strip) in strips.iter().enumerate() {
        let amplifier_gain = group_control_amplifier_gain(group_control_amplifiers, strip);
        let gain = strip_gain(strip, any_solo, amplifier_gain, groups);
        let open = gain_stays_open(on_air.strips[strip_index], gain);
        note(&mut on_air.strips[strip_index], open, strip_tally(strip_index + 1));
        if !strip.source().is_empty() {
            let coefficients = strip.coefficients_with_amplifier(any_solo, amplifier_gain);
            for (feed, share) in feeds.iter_mut().zip(&coefficients[2..2 + GROUPS]) {
                *feed = feed.max(*share);
            }
        }
    }
    for (group_index, group) in groups.iter().enumerate().take(GROUPS) {
        let feed = if group.flow.is_empty() { feeds[group_index] } else { 1.0 };
        let open = gain_stays_open(on_air.groups[group_index], group_gain(group, feed));
        note(&mut on_air.groups[group_index], open, group_tally(group_index + 1));
    }
    let any = on_air.strips.iter().any(|open| *open) || on_air.groups.iter().any(|open| *open);
    note(&mut on_air.any, any, (ANY_TALLY.0.to_string(), ANY_TALLY.1.to_string()));
    changes
}

/// Works out what is on air and gives each change to the thread of the tallies. Why: `post` calls it under the lock
/// of the rack, after each change. Giving is only a message to the thread: nothing waits under the lock.
pub(crate) fn follow(state: &mut Rack) {
    let changes = update(state);
    tell(changes);
}

/// Gives every tally of the rack as it is now: each strip, each sub-group and the console.
fn all(on_air: &OnAir) -> Vec<Change> {
    let of = |tally: (String, String), value: bool| Change { path: tally.0, label: tally.1, on_air: value };
    let strips = on_air.strips.iter().enumerate().map(|(strip_index, open)| of(strip_tally(strip_index + 1), *open));
    let groups = on_air.groups.iter().enumerate().map(|(group_index, open)| of(group_tally(group_index + 1), *open));
    strips.chain(groups).chain([of((ANY_TALLY.0.to_string(), ANY_TALLY.1.to_string()), on_air.any)]).collect()
}

/// Works out what is on air and gives every tally to the thread, changed or not. Why: `start` calls it under the lock
/// of the rack when the thread is there. A POST that came before it found no thread, and a tally store that outlived
/// a restart of this rack can hold an older value: both are put right here.
pub(crate) fn tell_all(state: &mut Rack) {
    update(state);
    tell(all(&state.on_air));
}

/// The way to the thread `faders-on-air`. None before `start_tallies` (the tests, and a rack that did not start).
fn sender() -> &'static Mutex<Option<Sender<Vec<Change>>>> {
    static SENDER: OnceLock<Mutex<Option<Sender<Vec<Change>>>>> = OnceLock::new();
    SENDER.get_or_init(|| Mutex::new(None))
}

/// Gives the changes to the thread that sets the tallies. Why: `wbs_tally::set` can be a call to another process of
/// the Tap, so it must not run under the lock of the rack, which the audio thread waits for.
pub(crate) fn tell(changes: Vec<Change>) {
    if changes.is_empty() {
        return;
    }
    if let Some(way) = sender().lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref() {
        let _ = way.send(changes);
    }
}

/// Starts the thread `faders-on-air`: it sets the tally of each change, in the order of the changes.
///
/// Why: `start` calls it one time. `set` is the store of the Tap's tallies (`wbs_tally::set`); a test gives its own.
pub(crate) fn start_tallies(set: fn(path: &str, label: &str, on_air: bool)) {
    let (way, changes) = channel::<Vec<Change>>();
    *sender().lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(way);
    wbs_plugin::spawn_named("faders-on-air", move || {
        for list in changes {
            for change in list {
                set(&change.path, &change.label, change.on_air);
            }
        }
    });
}

/// Sets one tally in the store of the Tap, in the group of the module. Why: `start` gives it to `start_tallies`.
pub(crate) fn set_tally(path: &str, label: &str, on_air: bool) {
    wbs_tally::set(path, label, "FADERS", serde_json::json!(on_air), "tap");
}

#[cfg(test)]
#[path = "on_air_tests.rs"]
mod tests;
