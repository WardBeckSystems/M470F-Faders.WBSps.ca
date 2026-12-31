//! The unit tests of listen.rs: the gains of a strip onto PFL (pre-fader listen) and AFL (after-fader listen).

use super::{add_listen, listen_gains};
use crate::{fader_gain, pan_law, Strip};

/// PFL is at unity, whatever the fader, CHANNEL ON and PAN say. AFL follows the fader, the GCA (Group Control
/// Amplifier), CHANNEL ON and PAN.
#[test]
fn before_is_at_unity_and_after_follows_the_fader() {
    let mut strip = Strip::new();
    assert_eq!(listen_gains(&strip, 1.0, false), [0.0; 3], "no key, nothing on either bus");
    (strip.before_fader_listen, strip.after_fader_listen) = (true, true);
    (strip.level_decibels, strip.pan) = (-6.0, -0.5);
    let (left, right) = pan_law(-0.5);
    let after = fader_gain(-6.0) * 0.5;
    assert_eq!(listen_gains(&strip, 0.5, false), [1.0, left * after, right * after]);
    strip.on = false;
    assert_eq!(listen_gains(&strip, 0.5, false), [1.0, 0.0, 0.0], "a muted strip is still heard before the fader");
}

/// A key ramps in and ramps out, and the bus settles to silence.
#[test]
fn a_key_ramps_and_settles() {
    let mut buses: [Vec<Vec<f64>>; 2] = std::array::from_fn(|_| vec![vec![0.0; 4]; 2]);
    let mut current = [0.0; 3];
    add_listen([&[1.0; 4], &[1.0; 4]], [&[1.0; 4], &[1.0; 4]], &mut current, &[1.0, 0.0, 0.0], 0.5, &mut buses);
    assert_eq!(buses[0][0], vec![0.5, 0.75, 0.875, 0.9375]);
    assert_eq!(buses[1][0], vec![0.0; 4]);
    for _block in 0..8 {
        add_listen([&[1.0; 4], &[1.0; 4]], [&[1.0; 4], &[1.0; 4]], &mut current, &[0.0; 3], 0.5, &mut buses);
    }
    assert_eq!(current, [0.0; 3]);
}

/// SOLO is on AFL while SOLO only feeds the monitor, and not in the solo in place mode.
#[test]
fn solo_feeds_the_after_fader_bus_only_out_of_solo_in_place() {
    let mut strip = Strip::new();
    strip.solo = true;
    let (left, right) = pan_law(0.0);
    assert_eq!(listen_gains(&strip, 1.0, false), [0.0, left, right]);
    assert_eq!(listen_gains(&strip, 1.0, true), [0.0; 3]);
}
