// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The gain laws and the sums of the mix: SENSITIVITY, the fader, the auxiliary sends, the pan law, the fold to stereo and
//! the sum of a block onto the buses.
//!
//! Why a separate file: these are pure functions, without the state, the threads or the API (Application Programming Interface). The strips and groups
//! (lib.rs) use the gain laws for their coefficients, and the worker (worker.rs) uses `fold` and `apply`.

use crate::{FIRST_AUXILIARY_COEFFICIENT, AUXILIARY_RANGE, FADER_RANGE, COEFFICIENT_COUNT, SENSITIVITY_RANGE, SUBS};

/// Gives the gain of SENSITIVITY (the input trim), clamped to `SENSITIVITY_RANGE`. Why: the worker trims each input with it.
pub fn sensitivity_to_gain(decibels: f64) -> f64 {
    10f64.powf(decibels.clamp(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1]) / 20.0)
}
/// Gives the gain of the fader. The bottom of `FADER_RANGE` (−80 decibels) is off (0).
///
/// Why: the coefficients of the strips and the sub-groups use it.
pub fn fader_gain(decibels: f64) -> f64 {
    if decibels <= FADER_RANGE[0] { 0.0 } else { 10f64.powf(decibels.min(FADER_RANGE[1]) / 20.0) }
}
/// Gives the gain of an auxiliary send or auxiliary master. The bottom of `AUXILIARY_RANGE` (−60 decibels) is off (0). Why: the coefficients.
pub fn auxiliary_gain(decibels: f64) -> f64 {
    if decibels <= AUXILIARY_RANGE[0] { 0.0 } else { 10f64.powf(decibels.min(AUXILIARY_RANGE[1]) / 20.0) }
}
/// Tells if an auxiliary send is live: its ON key is on and its level is above the bottom of `AUXILIARY_RANGE` (off).
///
/// Why: the mix (`Strip::coefficients_with`, `Group::coefficients`), the summing outputs (`summing_outputs_wanted`) and the signal path
/// (plugin.rs) use this one rule, so the path never names a send that the mix does not hear (Faders.WBSps.ca#1).
pub fn send_live(on: bool, level_decibels: f64) -> bool {
    on && level_decibels > AUXILIARY_RANGE[0]
}
/// Gives the constant-power pan law: (left, right), −3 decibels each at the centre. Why: PAN of each strip.
pub fn pan_law(pan: f64) -> (f64, f64) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f64::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

/// Folds a bus of any width to stereo (left, right) for `n` samples.
///
/// - Mono goes to both sides. Stereo stays as it is.
/// - 4.0 (L R Ls Rs) and 5.1 (L R C LFE (Low-Frequency Effects) Ls Rs) use the ITU (International Telecommunication Union) fold: the centre and the surrounds at −3 decibels, no LFE.
/// - Other widths: odd channels to the left, even channels to the right, at 1/√(n/2).
///
/// Why: a sub-group takes a flow of any width (user, 2026-12-09: "busses can be however big into a sub group").
pub fn fold(bus: &[Vec<f64>], frame_count: usize) -> (Vec<f64>, Vec<f64>) {
    let minus_three_decibels = std::f64::consts::FRAC_1_SQRT_2;
    let at = |channel: usize, frame: usize| bus.get(channel).and_then(|samples| samples.get(frame)).copied().unwrap_or(0.0);
    let (mut left, mut right) = (vec![0.0; frame_count], vec![0.0; frame_count]);
    for frame_index in 0..frame_count {
        let (left_sample, right_sample) = match bus.len() {
            0 => (0.0, 0.0),
            1 => (at(0, frame_index), at(0, frame_index)),
            2 | 3 => (at(0, frame_index), at(1, frame_index)),
            4 | 5 => (at(0, frame_index) + minus_three_decibels * at(2, frame_index), at(1, frame_index) + minus_three_decibels * at(3, frame_index)),
            6 => (at(0, frame_index) + minus_three_decibels * at(2, frame_index) + minus_three_decibels * at(4, frame_index), at(1, frame_index) + minus_three_decibels * at(2, frame_index) + minus_three_decibels * at(5, frame_index)),
            width => {
                let gain = 1.0 / ((width as f64) / 2.0).sqrt();
                let (mut left_sum, mut right_sum) = (0.0, 0.0);
                for channel in 0..width {
                    if channel % 2 == 0 { left_sum += at(channel, frame_index) } else { right_sum += at(channel, frame_index) }
                }
                (left_sum * gain, right_sum * gain)
            }
        };
        left[frame_index] = left_sample;
        right[frame_index] = right_sample;
    }
    (left, right)
}

/// Adds one block of a strip (left, right; the same for mono) into the buses (master 2, sub 8, auxiliary 4), with the
/// coefficients `c[i][k]` of each sample (sample i, coefficient k).
///
/// Why: the strips and the sub-groups sum onto the buses with this one function.
pub fn apply(left: &[f64], right: &[f64], coefficients: &[[f64; COEFFICIENT_COUNT]], buses: &mut [Vec<Vec<f64>>; 3]) {
    for (frame_index, (left_sample, right_sample)) in left.iter().zip(right).enumerate() {
        let frame_coefficients = &coefficients[frame_index];
        buses[0][0][frame_index] += left_sample * frame_coefficients[0];
        buses[0][1][frame_index] += right_sample * frame_coefficients[1];
        for sub in 0..SUBS {
            buses[1][sub][frame_index] += (if sub % 2 == 0 { left_sample } else { right_sample }) * frame_coefficients[2 + sub];
        }
        let mono = (left_sample + right_sample) * 0.5;
        for auxiliary in 0..4 {
            buses[2][auxiliary][frame_index] += mono * frame_coefficients[FIRST_AUXILIARY_COEFFICIENT + auxiliary];
        }
    }
}
