// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The AUXILIARY buses in stereo and 5.1: the width of each bus, and where each send sits in it.
//!
//! Why: the user asked for it (user, 2026-12-29: "the auxes should leave as stereo auxiliaries", "and even 5.1",
//! "biggest channel count contributing sizes it", "it should follow the channel pan and then be an override").
//!
//! The channel order of 5.1 is left, right, centre, LFE (Low-Frequency Effects), left surround, right surround.

use crate::mix::{fold_frame, pan_law};

/// The channels of the widest AUXILIARY bus (5.1).
pub const WIDEST: usize = 6;

/// Gives the width of an AUXILIARY bus from the widest source that sends to it: 5.1 above stereo, else stereo.
pub fn bus_width(widest_source: usize) -> usize {
    if widest_source > 2 { WIDEST } else { 2 }
}

/// The gain from each source channel into each bus channel: `[bus channel][source channel]`.
pub type SendMatrix = [[f64; WIDEST]; WIDEST];

/// Gives the matrix of one send. `source_width` is 1, 2 or 6. `pan` is −1 left … +1 right: a pan law for a mono source,
/// a balance for a wider one. `rear` is 0 front … 1 surrounds; a 5.1 source keeps its own front and back.
pub fn send_matrix(source_width: usize, bus_width: usize, pan: f64, rear: f64) -> SendMatrix {
    let mut matrix = [[0.0; WIDEST]; WIDEST];
    let pan = pan.clamp(-1.0, 1.0);
    let (balance_left, balance_right) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
    let angle = rear.clamp(0.0, 1.0) * std::f64::consts::FRAC_PI_2;
    let (front, back) = if bus_width == WIDEST { (angle.cos(), angle.sin()) } else { (1.0, 0.0) };
    match source_width {
        0 => {}
        1 => {
            let (left, right) = pan_law(pan);
            if bus_width == WIDEST {
                // Left, centre, right: the pan goes from one to the next.
                if pan <= 0.0 {
                    let part = (pan + 1.0) * std::f64::consts::FRAC_PI_2;
                    (matrix[0][0], matrix[2][0]) = (part.cos() * front, part.sin() * front);
                } else {
                    let part = pan * std::f64::consts::FRAC_PI_2;
                    (matrix[2][0], matrix[1][0]) = (part.cos() * front, part.sin() * front);
                }
                (matrix[4][0], matrix[5][0]) = (left * back, right * back);
            } else {
                (matrix[0][0], matrix[1][0]) = (left, right);
            }
        }
        2 => {
            (matrix[0][0], matrix[1][1]) = (balance_left * front, balance_right * front);
            if bus_width == WIDEST {
                (matrix[4][0], matrix[5][1]) = (balance_left * back, balance_right * back);
            }
        }
        _ => {
            for (channel, gain) in [balance_left, balance_right, 1.0, 1.0, balance_left, balance_right].into_iter().enumerate() {
                matrix[channel][channel] = gain;
            }
        }
    }
    matrix
}

/// Writes a source wider than stereo as 5.1 into the six silent channels of `surround`: 4.0 keeps its surrounds as
/// surrounds, and a wider one gives its first six.
pub fn as_surround<Sample: Copy + Into<f64>>(source: &[Vec<Sample>], surround: &mut [Vec<f64>]) {
    let from: [Option<usize>; WIDEST] = if source.len() < WIDEST { [Some(0), Some(1), None, None, Some(2), Some(3)] } else { std::array::from_fn(Some) };
    for (surround_samples, source_channel) in surround.iter_mut().zip(from) {
        let Some(source_samples) = source_channel.and_then(|channel| source.get(channel)) else { continue };
        for (surround_sample, source_sample) in surround_samples.iter_mut().zip(source_samples) {
            *surround_sample = (*source_sample).into();
        }
    }
}

/// Adds one send into one bus. The matrix moves from `from` to `to` across the block, so that a pan move does not click.
/// `levels` is the send gain of each frame.
pub fn add_send(source: &[Vec<f64>], bus: &mut [Vec<f64>], from: &SendMatrix, to: &SendMatrix, levels: &[f64]) {
    let frame_count = levels.len();
    for (bus_channel, bus_samples) in bus.iter_mut().enumerate() {
        for (source_channel, source_samples) in source.iter().enumerate() {
            let (before, after) = (from[bus_channel][source_channel], to[bus_channel][source_channel]);
            if before == 0.0 && after == 0.0 {
                continue;
            }
            for (frame, ((bus_sample, source_sample), level)) in bus_samples.iter_mut().zip(source_samples).zip(levels).enumerate() {
                *bus_sample += source_sample * level * (before + (after - before) * (frame + 1) as f64 / frame_count as f64);
            }
        }
    }
}

/// Writes the mono fold of a bus into `mono`, for its channel of wbs-faders-aux. A centre source keeps its level.
pub fn mono_fold(bus: &[Vec<f64>], mono: &mut [f64]) {
    for (frame_index, sample) in mono.iter_mut().enumerate() {
        let (left, right) = fold_frame(bus, frame_index);
        *sample = (left + right) * std::f64::consts::FRAC_1_SQRT_2;
    }
}

/// The widths, the matrices and the widened buses.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bus_is_stereo_until_a_wider_source_sends_to_it() {
        assert_eq!((bus_width(0), bus_width(1), bus_width(2), bus_width(4), bus_width(6)), (2, 2, 2, 6, 6));
    }

    #[test]
    fn a_mono_send_sits_at_its_pan_and_keeps_its_level_in_the_mono_fold() {
        for (bus_width, pan, rear) in [(2, 0.0, 0.0), (6, 0.0, 0.0)] {
            let matrix = send_matrix(1, bus_width, pan, rear);
            let mut bus = vec![vec![0.0]; bus_width];
            add_send(&[vec![1.0]], &mut bus, &matrix, &matrix, &[1.0]);
            let mut mono = [0.0];
            mono_fold(&bus, &mut mono);
            assert!((mono[0] - 1.0).abs() < 1e-12, "{bus_width}: {bus:?}");
        }
        let hard_left = send_matrix(1, 2, -1.0, 0.0);
        assert!((hard_left[0][0] - 1.0).abs() < 1e-12 && hard_left[1][0].abs() < 1e-12);
        assert!((send_matrix(1, 6, 0.0, 0.0)[2][0] - 1.0).abs() < 1e-12, "centre of 5.1");
        assert!((send_matrix(1, 6, -1.0, 1.0)[4][0] - 1.0).abs() < 1e-12, "left surround");
    }

    #[test]
    fn stereo_and_surround_sources_stay_discrete() {
        let stereo = send_matrix(2, 2, 0.0, 0.0);
        assert_eq!((stereo[0][0], stereo[1][1], stereo[0][1]), (1.0, 1.0, 0.0));
        let surround = send_matrix(6, 6, 0.0, 0.0);
        assert!((0..WIDEST).all(|channel| surround[channel][channel] == 1.0));
        let mut quad = vec![vec![0.0]; WIDEST];
        as_surround(&[vec![1.0f32], vec![2.0], vec![3.0], vec![4.0]], &mut quad);
        assert_eq!((quad.len(), quad[2][0], quad[4][0], quad[5][0]), (6, 0.0, 3.0, 4.0));
    }
}
