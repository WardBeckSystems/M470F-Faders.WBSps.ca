// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The two listen buses of the console: PFL (pre-fader listen) and AFL (after-fader listen), and what each strip puts
//! on them.
//!
//! - PFL takes the strip before its fader and before CHANNEL ON, at unity gain (a mono strip on both sides), from one
//!   of four places of the strip (`ListenPoint`, one choice for the console; PRE FADER at the start):
//!   input + SENSITIVITY → [`PRE EQ INSERT`] → EQUALISER → [COMPRESSOR → INSERT] → fader → [POST FADER INSERT] → routing.
//!   INPUT is after the SENSITIVITY, PRE EQUALISER after the `PRE EQ INSERT`, POST EQUALISER before the blocks after the
//!   EQUALISER and PRE FADER after them. No PFL place is after the fader.
//! - AFL takes the strip after its fader, CHANNEL ON and GCA (Group Control Amplifier), with its PAN, and after its
//!   POST FADER INSERT when that is in.
//!
//! SOLO goes onto AFL too while the console is not in the solo in place mode (`solo_in_place` off).
//!
//! Neither changes MASTER, SUB or AUXILIARY. Each bus is its own flow, written all the time (silence while no key is in).
//! `active_buses` names each bus that has a key in now. The monitor controller is a process of its own when the Tap
//! runs split, so `publish` writes those names into `LISTEN_FILE`, in the folder of the MXL (Media eXchange Layer)
//! rings, which every process of the Tap has: one line for each active bus, PFL first (crate wbs-rackio, listen.rs).
//!
//! Each bus is also a trigger (XTM (Ward-Beck XTM console) issue 452): GET /api/faders gives `listen`: {`pfl`, `afl`,
//! `active`, `solo_in_place`}, and the read-only parameters `faders/listen/...` carry them to LOGIC, IS-07 and the
//! control protocols. A key changes by a POST, and the registry reads again at once after each POST, so a trigger
//! moves with its key.
//!
//! Why a separate file: the listen buses are one job, apart from the mix that goes to air.

use crate::{pan_law, Strip, BEFORE_FADER_ORDER};
use schemars::JsonSchema;
use serde::Serialize;
use std::sync::atomic::{AtomicU8, Ordering};
use wbs_rackio::listen::ActiveBuses;

/// The place of the strip that PFL takes, one choice for the console. In the order of the signal.
#[derive(Serialize, JsonSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ListenPoint {
    /// Directly after the input and its SENSITIVITY trim.
    #[serde(rename = "input")]
    Input,
    /// After the PRE EQUALISER insert and its dynamics, before the EQUALISER.
    #[serde(rename = "pre_eq")]
    BeforeEqualiser,
    /// After the EQUALISER and width, before the POST EQUALISER insert and its dynamics.
    #[serde(rename = "post_eq")]
    AfterEqualiser,
    /// After the POST EQUALISER insert and its dynamics, before the fader.
    #[serde(rename = "pre_fader")]
    #[default]
    BeforeFader,
}

impl ListenPoint {
    /// Every place, in the order of the signal.
    pub const ALL: [ListenPoint; 4] = [ListenPoint::Input, ListenPoint::BeforeEqualiser, ListenPoint::AfterEqualiser, ListenPoint::BeforeFader];

    /// Gives the name on the wire and in faders.json.
    pub fn name(self) -> &'static str {
        match self {
            ListenPoint::Input => "input",
            ListenPoint::BeforeEqualiser => "pre_eq",
            ListenPoint::AfterEqualiser => "post_eq",
            ListenPoint::BeforeFader => "pre_fader",
        }
    }

    /// Gives the place of a name, or None.
    pub fn from_name(name: &str) -> Option<ListenPoint> {
        ListenPoint::ALL.into_iter().find(|point| point.name() == name)
    }

    /// Gives how many slots before the fader (`BEFORE_FADER_ORDER`: `PRE EQ INSERT`, EQUALISER, COMPRESSOR, INSERT) are in the
    /// signal that PFL takes.
    pub(crate) fn slots_before(self) -> usize {
        match self {
            ListenPoint::Input => 0,
            ListenPoint::BeforeEqualiser => 1,
            ListenPoint::AfterEqualiser => 2,
            ListenPoint::BeforeFader => BEFORE_FADER_ORDER.len(),
        }
    }
}

/// The two listen transmitters: flow id, label, channels. Why: the worker writes them, and GET and the devices list them.
pub const LISTEN_OUTPUTS: [(&str, &str, usize); 2] = [("wbs-faders-pfl", "FADERS PFL", 2), ("wbs-faders-afl", "FADERS AFL", 2)];
/// The file that names each listen bus that has a key in (empty for none). The monitor modules read the same name.
pub(crate) const LISTEN_FILE: &str = wbs_rackio::listen::LISTEN_FILE;
/// The place of the PFL bus in `LISTEN_OUTPUTS`.
pub(crate) const BEFORE_FADER: usize = 0;
/// The place of the AFL bus in `LISTEN_OUTPUTS`.
pub(crate) const AFTER_FADER: usize = 1;

/// The gains of one strip onto the listen buses: PFL (both sides), AFL left, AFL right.
pub(crate) type ListenGains = [f64; 3];

/// The bit of PFL in `LISTENING`.
const BEFORE_FADER_BIT: u8 = 1;
/// The bit of AFL in `LISTENING`.
const AFTER_FADER_BIT: u8 = 2;

/// The buses that have a key in now, as the worker last mixed them: `BEFORE_FADER_BIT` and `AFTER_FADER_BIT`.
static LISTENING: AtomicU8 = AtomicU8::new(0);

/// Gives the buses that have a key in, as the worker last mixed them.
///
/// Why: a monitor module plays a bus only while the console writes it.
pub fn active_buses() -> ActiveBuses {
    let bits = LISTENING.load(Ordering::Relaxed);
    ActiveBuses { before_fader: bits & BEFORE_FADER_BIT != 0, after_fader: bits & AFTER_FADER_BIT != 0 }
}

/// Gives the flow that a monitor controller plays when it follows by itself, or None. PFL wins over AFL, as on most
/// consoles.
///
/// Why: the hops of the signal path name the bus that the M475A hears.
pub fn listening_flow() -> Option<&'static str> {
    active_buses().first().map(|bus| bus.flow())
}

/// Gives the buses that have a key in on `strips`.
///
/// Why: the worker, the triggers of GET /api/faders and the tests use the same rule.
pub(crate) fn buses_of(strips: &[Strip], solo_in_place: bool) -> ActiveBuses {
    ActiveBuses {
        before_fader: strips.iter().any(|strip| strip.before_fader_listen),
        after_fader: strips.iter().any(|strip| on_after_fader_bus(strip, solo_in_place)),
    }
}

/// Gives the triggers of the listen buses for GET /api/faders.
///
/// Why: LOGIC, IS-07 and the control protocols see that a bus is active, with no page open.
pub(crate) fn triggers(strips: &[Strip], solo_in_place: bool) -> crate::types::ListenTriggers {
    let active = buses_of(strips, solo_in_place);
    crate::types::ListenTriggers {
        before_fader: active.before_fader,
        after_fader: active.after_fader,
        active: active.any(),
        solo_in_place: solo_in_place && strips.iter().any(|strip| strip.solo),
    }
}

/// Notes which buses have a key in. Gives true at a change. Why: the worker calls it for each block, so `active_buses`
/// names only a bus that is written now.
pub(crate) fn note_listening(strips: &[Strip], solo_in_place: bool) -> bool {
    let active = buses_of(strips, solo_in_place);
    let bits = u8::from(active.before_fader) * BEFORE_FADER_BIT + u8::from(active.after_fader) * AFTER_FADER_BIT;
    LISTENING.swap(bits, Ordering::Relaxed) != bits
}

/// Writes the name of each active listen bus into `LISTEN_FILE`, when it is not what the file says. Why: the opener
/// thread calls it (it opens a file, which the worker must not).
pub(crate) fn publish() {
    let folder = wbs_mxl::engine().shared_memory_base_folder();
    if let Err(error) = wbs_rackio::listen::write_control(std::path::Path::new(&folder), LISTEN_FILE, &active_buses().text()) {
        wbs_log::warn("faders", &format!("could not write {LISTEN_FILE} in {folder}: {error}"));
    }
}

/// Tells if `strip` is on the AFL bus: its AFL key is in, or its SOLO while SOLO only feeds the monitor.
fn on_after_fader_bus(strip: &Strip, solo_in_place: bool) -> bool {
    strip.after_fader_listen || (strip.solo && !solo_in_place)
}

/// Gives the gains that `strip` goes to on the listen buses. `amplifier_gain` is the gain of its GCA master.
///
/// Why: SOLO in place does not change them: a listen key hears its own strip.
pub(crate) fn listen_gains(strip: &Strip, amplifier_gain: f64, solo_in_place: bool) -> ListenGains {
    // With the POST FADER INSERT in, the fader is already on the signal that comes back.
    let fader = if strip.after_fader_gain.is_some() { 1.0 } else { strip.post() * amplifier_gain };
    let after = if on_after_fader_bus(strip, solo_in_place) { fader } else { 0.0 };
    let (gain_left, gain_right) = pan_law(strip.pan);
    [if strip.before_fader_listen { 1.0 } else { 0.0 }, gain_left * after, gain_right * after]
}

/// Adds one block of a strip onto the listen buses: `before` (the signal at the PFL place) onto PFL, `after` (the
/// signal at the fader) onto AFL, each as left and right (the same for mono), with the gains ramped from `current`
/// towards `targets` by `step` in each frame.
///
/// Why: a key must not click.
pub(crate) fn add_listen(before_signal: [&[f64]; 2], after_signal: [&[f64]; 2], current: &mut ListenGains, targets: &ListenGains, step: f64, buses: &mut [Vec<Vec<f64>>; 2]) {
    if current.iter().chain(targets).all(|gain| *gain == 0.0) {
        return;
    }
    let [before, after] = buses;
    for frame_index in 0..after_signal[0].len() {
        for (gain, target) in current.iter_mut().zip(targets) {
            *gain += (target - *gain) * step;
        }
        before[0][frame_index] += before_signal[0][frame_index] * current[0];
        before[1][frame_index] += before_signal[1][frame_index] * current[0];
        after[0][frame_index] += after_signal[0][frame_index] * current[1];
        after[1][frame_index] += after_signal[1][frame_index] * current[2];
    }
    // The ramp only nears its target: settle it, so that a key that is out costs nothing again.
    for (gain, target) in current.iter_mut().zip(targets) {
        if (*gain - target).abs() < 1e-6 {
            *gain = *target;
        }
    }
}

/// The unit tests of the listen buses.
#[cfg(test)]
#[path = "listen_tests.rs"]
mod tests;
