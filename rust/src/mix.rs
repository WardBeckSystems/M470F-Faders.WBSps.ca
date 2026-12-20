// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The gain laws and the sums of the mix: SENSITIVITY, the fader, the AUX sends, the pan law, the fold to stereo and
//! the sum of a block onto the buses.
//!
//! Why a separate file: these are pure functions, without the state, the threads or the API. The strips and groups
//! (lib.rs) use the gain laws for their coefficients, and the worker (worker.rs) uses `fold` and `apply`.

use crate::{FIRST_AUXILIARY_COEFFICIENT, AUXILIARY_RANGE, FADER_RANGE, COEFFICIENT_COUNT, SENSITIVITY_RANGE, SUBS};

/// Gives the gain of SENSITIVITY (the input trim), clamped to `SENSITIVITY_RANGE`. Why: the worker trims each input with it.
pub fn sens_gain(db: f64) -> f64 {
    10f64.powf(db.clamp(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1]) / 20.0)
}
/// Gives the gain of the fader. The bottom of `FADER_RANGE` (−80 dB) is off (0).
///
/// Why: the coefficients of the strips and the sub-groups use it.
pub fn fader_gain(db: f64) -> f64 {
    if db <= FADER_RANGE[0] { 0.0 } else { 10f64.powf(db.min(FADER_RANGE[1]) / 20.0) }
}
/// Gives the gain of an AUX send or AUX master. The bottom of `AUXILIARY_RANGE` (−60 dB) is off (0). Why: the coefficients.
pub fn aux_gain(db: f64) -> f64 {
    if db <= AUXILIARY_RANGE[0] { 0.0 } else { 10f64.powf(db.min(AUXILIARY_RANGE[1]) / 20.0) }
}
/// Tells if an AUX send is live: its ON key is on and its level is above the bottom of `AUXILIARY_RANGE` (off).
///
/// Why: the mix (`Strip::coefficients_with`, `Group::coefficients`), the summing outputs (`summing_outputs_wanted`) and the signal path
/// (plugin.rs) use this one rule, so the path never names a send that the mix does not hear (Faders.WBSps.ca#1).
pub fn send_live(on: bool, level_db: f64) -> bool {
    on && level_db > AUXILIARY_RANGE[0]
}
/// Gives the constant-power pan law: (left, right), −3 dB each at the centre. Why: PAN of each strip.
pub fn pan_law(pan: f64) -> (f64, f64) {
    let t = (pan.clamp(-1.0, 1.0) + 1.0) * std::f64::consts::FRAC_PI_4;
    (t.cos(), t.sin())
}

/// Folds a bus of any width to stereo (left, right) for `n` samples.
///
/// - Mono goes to both sides. Stereo stays as it is.
/// - 4.0 (L R Ls Rs) and 5.1 (L R C LFE Ls Rs) use the ITU fold: the centre and the surrounds at −3 dB, no LFE.
/// - Other widths: odd channels to the left, even channels to the right, at 1/√(n/2).
///
/// Why: a sub-group takes a flow of any width (user, 2026-12-09: "busses can be however big into a sub group").
pub fn fold(b: &[Vec<f64>], n: usize) -> (Vec<f64>, Vec<f64>) {
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let at = |k: usize, i: usize| b.get(k).and_then(|x| x.get(i)).copied().unwrap_or(0.0);
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let (x, y) = match b.len() {
            0 => (0.0, 0.0),
            1 => (at(0, i), at(0, i)),
            2 | 3 => (at(0, i), at(1, i)),
            4 | 5 => (at(0, i) + c * at(2, i), at(1, i) + c * at(3, i)),
            6 => (at(0, i) + c * at(2, i) + c * at(4, i), at(1, i) + c * at(2, i) + c * at(5, i)),
            w => {
                let g = 1.0 / ((w as f64) / 2.0).sqrt();
                let (mut x, mut y) = (0.0, 0.0);
                for k in 0..w {
                    if k % 2 == 0 { x += at(k, i) } else { y += at(k, i) }
                }
                (x * g, y * g)
            }
        };
        l[i] = x;
        r[i] = y;
    }
    (l, r)
}

/// Adds one block of a strip (left, right; the same for mono) into the buses (master 2, sub 8, aux 4), with the
/// coefficients `c[i][k]` of each sample (sample i, coefficient k).
///
/// Why: the strips and the sub-groups sum onto the buses with this one function.
pub fn apply(l: &[f64], r: &[f64], c: &[[f64; COEFFICIENT_COUNT]], buses: &mut [Vec<Vec<f64>>; 3]) {
    for (i, (x, y)) in l.iter().zip(r).enumerate() {
        let k = &c[i];
        buses[0][0][i] += x * k[0];
        buses[0][1][i] += y * k[1];
        for s in 0..SUBS {
            buses[1][s][i] += (if s % 2 == 0 { x } else { y }) * k[2 + s];
        }
        let m = (x + y) * 0.5;
        for a in 0..4 {
            buses[2][a][i] += m * k[FIRST_AUXILIARY_COEFFICIENT + a];
        }
    }
}
