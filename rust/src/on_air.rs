// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The two levels where a fader counts as open or as closed (XTM (Ward-Beck XTM console) #401).
//!
//! Why a separate file: the on-air tally of #401 and the PRE rule of the auxiliary masters (#433, before_fader_rule.rs)
//! must use the same two levels. This file holds only the levels and `stays_open`; the tally of #401 is added here.

/// A fader at this level or above is open, decibels.
pub const OPEN_FROM_DECIBELS: f64 = -75.0;
/// A fader below this level is closed, decibels. The bottom of a fader is −80 (off): a fader that rests a little above
/// its bottom still counts as closed.
pub const CLOSED_BELOW_DECIBELS: f64 = -78.0;

/// Tells if a fader at `level_decibels` is open: open from −75 decibels, closed below −78 decibels, and between the two
/// it stays as it was (`was_open`).
///
/// Why: a fader that rests near one level must not open and close with each small move.
pub fn stays_open(was_open: bool, level_decibels: f64) -> bool {
    if level_decibels >= OPEN_FROM_DECIBELS {
        true
    } else if level_decibels < CLOSED_BELOW_DECIBELS {
        false
    } else {
        was_open
    }
}

/// Tells if a strip is on air, in the simple form until the rule of #401 is here: it has a source that is heard, CHANNEL
/// ON is in, its fader with its GCA (Group Control Amplifier) is open, and it is assigned to a master or a SUB.
///
/// Why: the tally of each of the two inputs of a strip follows it (second_input.rs, XTM #429).
pub fn strip_is_on_air(strip: &crate::Strip) -> bool {
    !strip.source().is_empty() && strip.on && strip.fader_is_open && (strip.master_1 || strip.master_2 || strip.subs.contains(&true))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks the two levels, and that a fader between them stays as it was.
    #[test]
    fn a_fader_between_the_levels_stays_as_it_was() {
        assert!(stays_open(false, 0.0) && stays_open(false, OPEN_FROM_DECIBELS));
        assert!(!stays_open(true, -80.0) && !stays_open(true, -78.1));
        assert!(stays_open(true, -76.0) && !stays_open(false, -76.0));
        assert!(stays_open(true, CLOSED_BELOW_DECIBELS), "at the closing level it is not yet below it");
        assert!(!stays_open(true, f64::NEG_INFINITY), "no gain at all is closed");
    }
}
