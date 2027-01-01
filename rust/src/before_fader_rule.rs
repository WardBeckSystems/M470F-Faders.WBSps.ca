// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The rule of an auxiliary master (M479) for the sends before the fader, printed PRE on the faces: when the
//! PRE-FADER sends into its bus are cut (XTM (Ward-Beck XTM console) #433).
//!
//! | Value             | On the M479     | A PRE-FADER send is heard when             |
//! |-------------------|-----------------|--------------------------------------------|
//! | `channel_on`      | CHANNEL ON only | CHANNEL ON is on (the rule at the start)   |
//! | `cut_when_closed` | CUT DOWN        | CHANNEL ON is on and the fader is open     |
//! | `cut_when_open`   | CUT UP          | CHANNEL ON is on and the fader is closed   |
//!
//! CHANNEL ON off cuts the send in all three: a mute stays a mute. "The fader" of a strip is its fader times the level
//! and ON of its GCA (Group Control Amplifier); of a sub-group (M473), its own level. Source, PAN, the assigns and SOLO
//! do not count. A send after the fader and the INTERCOM talk do not follow the rule. The levels are those of on_air.rs.
//! On the wire and in faders.json the key is `pre_rule`.
//!
//! Why a separate file: the rule is one small job, apart from the state of the rack (lib.rs) and the mix (worker.rs).

use crate::on_air::stays_open;
use crate::{Group, GroupControlAmplifier, Rack, Strip, AUXILIARIES, GROUP_CONTROL_AMPLIFIERS};
use schemars::JsonSchema;
use serde::Serialize;

/// When the PRE-FADER sends into one auxiliary bus are cut.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BeforeFaderRule {
    /// CHANNEL ON alone decides (as before the rule existed).
    #[default]
    ChannelOn,
    /// Also cut while the fader is closed: a foldback that stops with the fader.
    CutWhenClosed,
    /// Also cut while the fader is open: a cue feed that stops on air.
    CutWhenOpen,
}

/// The rule of each auxiliary bus at the start: CHANNEL ON alone.
pub const RULES_AT_THE_START: [BeforeFaderRule; AUXILIARIES] = [BeforeFaderRule::ChannelOn; AUXILIARIES];

/// The three rules with their words on the wire, `channel_on` first. Why: the API (Application Programming Interface), the save and the parameter list them.
pub const RULE_WORDS: [(BeforeFaderRule, &str); 3] = [(BeforeFaderRule::ChannelOn, "channel_on"), (BeforeFaderRule::CutWhenClosed, "cut_when_closed"), (BeforeFaderRule::CutWhenOpen, "cut_when_open")];

impl BeforeFaderRule {
    /// Gives the word of the rule on the wire and in faders.json.
    pub fn word(self) -> &'static str {
        RULE_WORDS.iter().find(|(rule, _)| *rule == self).map_or("channel_on", |(_, word)| word)
    }
    /// Reads a rule from its word. None: the word is not a rule.
    pub fn from_word(word: &str) -> Option<BeforeFaderRule> {
        RULE_WORDS.iter().find(|(_, rule_word)| *rule_word == word).map(|(rule, _)| *rule)
    }
}

/// Gives the gain of a PRE-FADER send before its level: 1 when it is heard, 0 when it is cut.
///
/// Why: `Strip::coefficients_with_rules` and `Group::coefficients_with_rules` multiply a PRE-FADER send by it, and the
/// signal path leaves out a send that it cuts.
pub fn before_fader_gain(rule: BeforeFaderRule, on: bool, fader_is_open: bool) -> f64 {
    let heard = on
        && match rule {
            BeforeFaderRule::ChannelOn => true,
            BeforeFaderRule::CutWhenClosed => fader_is_open,
            BeforeFaderRule::CutWhenOpen => !fader_is_open,
        };
    if heard { 1.0 } else { 0.0 }
}

/// Gives the level of the fader of `strip` with its GCA, decibels: no gain at all (a GCA that is off, or a fader at its
/// bottom) is minus infinity.
fn strip_fader_decibels(strip: &Strip, amplifiers: &[GroupControlAmplifier; GROUP_CONTROL_AMPLIFIERS]) -> f64 {
    20.0 * (crate::fader_gain(strip.level_decibels) * crate::group_control_amplifier_gain(amplifiers, strip)).log10()
}

/// Gives the level of sub-group `group`, decibels (its bottom is minus infinity).
fn group_fader_decibels(group: &Group) -> f64 {
    20.0 * crate::fader_gain(group.level_decibels).log10()
}

/// Sets `fader_is_open` of each strip and each sub-group from its fader now (`stays_open`).
///
/// Why: the rule needs one answer for a fader that rests between the two levels. It runs under the lock after each
/// POST and after the restore.
pub(crate) fn update_open_faders(state: &mut Rack) {
    let Rack { strips, groups, group_control_amplifiers, .. } = state;
    for strip in strips.iter_mut() {
        strip.fader_is_open = stays_open(strip.fader_is_open, strip_fader_decibels(strip, group_control_amplifiers));
    }
    for group in groups.iter_mut() {
        group.fader_is_open = stays_open(group.fader_is_open, group_fader_decibels(group));
    }
}

/// Gives the rule of each auxiliary bus of rack `state`. Why: the worker and the tests give them to the coefficients.
pub(crate) fn rules_of(state: &Rack) -> [BeforeFaderRule; AUXILIARIES] {
    std::array::from_fn(|auxiliary_index| state.auxiliary_masters[auxiliary_index].before_fader_rule)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AuxiliarySend, FADER_RANGE, FIRST_AUXILIARY_COEFFICIENT};

    /// Checks the rule table: three rules × CHANNEL ON × the fader open or closed.
    #[test]
    fn the_rule_table() {
        use BeforeFaderRule::{ChannelOn, CutWhenClosed, CutWhenOpen};
        for (rule, on, fader_is_open, heard) in [
            (ChannelOn, true, true, true), (ChannelOn, true, false, true), (ChannelOn, false, true, false), (ChannelOn, false, false, false),
            (CutWhenClosed, true, true, true), (CutWhenClosed, true, false, false), (CutWhenClosed, false, true, false), (CutWhenClosed, false, false, false),
            (CutWhenOpen, true, true, false), (CutWhenOpen, true, false, true), (CutWhenOpen, false, true, false), (CutWhenOpen, false, false, false),
        ] {
            assert_eq!(before_fader_gain(rule, on, fader_is_open), if heard { 1.0 } else { 0.0 }, "{rule:?}, on {on}, open {fader_is_open}");
        }
    }

    /// Checks the words of the rules, and that an unknown word is no rule.
    #[test]
    fn the_words_of_the_rules() {
        for (rule, word) in RULE_WORDS {
            assert_eq!((rule.word(), BeforeFaderRule::from_word(word)), (word, Some(rule)));
        }
        assert_eq!(BeforeFaderRule::from_word("sometimes"), None);
        assert_eq!(BeforeFaderRule::default(), BeforeFaderRule::ChannelOn);
    }

    /// A rack with a PRE-FADER send to AUXILIARY 1 … 3 and a send after the fader to AUXILIARY 4 on strip 1 and on
    /// sub-group 1; AUXILIARY 1 has the rule at the start, 2 cuts when closed, 3 cuts when open.
    fn rack_with_rules() -> Rack {
        let mut state = Rack::new();
        let send = |before_fader: bool| AuxiliarySend { level_decibels: 0.0, before_fader, on: true, pan: None, rear: 0.0 };
        for auxiliary_index in 0..4 {
            state.strips[0].auxiliary_sends[auxiliary_index] = send(auxiliary_index < 3);
            state.groups[0].auxiliary_sends[auxiliary_index] = send(auxiliary_index < 3);
        }
        state.auxiliary_masters[1].before_fader_rule = BeforeFaderRule::CutWhenClosed;
        state.auxiliary_masters[2].before_fader_rule = BeforeFaderRule::CutWhenOpen;
        state
    }

    /// Gives the gains of the sends to AUXILIARY 1 … 4 of strip 1 and of sub-group 1, after `update_open_faders`.
    fn send_gains(state: &mut Rack) -> ([f64; 4], [f64; 4]) {
        update_open_faders(state);
        let rules = rules_of(state);
        let any_solo = state.strips.iter().any(|strip| strip.solo);
        let amplifier_gain = crate::group_control_amplifier_gain(&state.group_control_amplifiers, &state.strips[0]);
        let strip = state.strips[0].coefficients_with_rules(any_solo, amplifier_gain, &rules);
        let group = state.groups[0].coefficients_with_rules(&rules);
        (std::array::from_fn(|auxiliary_index| strip[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index]), std::array::from_fn(|auxiliary_index| group[FIRST_AUXILIARY_COEFFICIENT + auxiliary_index]))
    }

    /// Checks each rule on a strip: the fader open and closed, CHANNEL ON, and that a send after the fader follows no rule.
    #[test]
    fn each_rule_on_a_strip() {
        let mut state = rack_with_rules();
        assert_eq!(send_gains(&mut state).0, [1.0, 1.0, 0.0, 1.0], "the fader open");
        state.strips[0].level_decibels = FADER_RANGE[0];
        assert_eq!(send_gains(&mut state).0, [1.0, 0.0, 1.0, 0.0], "the fader closed: the cue feed comes back");
        state.strips[0].on = false;
        assert_eq!(send_gains(&mut state).0, [0.0; 4], "CHANNEL ON off cuts each send, under each rule");
        state.strips[0].on = true;
        state.strips[0].level_decibels = -6.0;
        let fader = crate::fader_gain(-6.0);
        assert_eq!(send_gains(&mut state).0, [1.0, 1.0, 0.0, fader], "a send after the fader has the fader alone");
    }

    /// Checks each rule on a sub-group (M473): its own level is its fader, and its ON cuts each send.
    #[test]
    fn each_rule_on_a_sub_group() {
        let mut state = rack_with_rules();
        assert_eq!(send_gains(&mut state).1, [1.0, 1.0, 0.0, 1.0], "the level open");
        state.groups[0].level_decibels = FADER_RANGE[0];
        assert_eq!(send_gains(&mut state).1, [1.0, 0.0, 1.0, 0.0], "the level closed");
        state.groups[0].on = false;
        assert_eq!(send_gains(&mut state).1, [0.0; 4], "ON off cuts each send");
    }

    /// Checks that the level and the ON key of the GCA of a strip count as its fader.
    #[test]
    fn a_closed_amplifier_is_a_closed_fader() {
        let mut state = rack_with_rules();
        state.strips[0].group_control_amplifier = 3;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 1.0, 0.0], "a GCA at unity changes nothing");
        state.group_control_amplifiers[2].on = false;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 0.0, 1.0], "GCA OFF: closed");
        state.group_control_amplifiers[2] = GroupControlAmplifier { level_decibels: FADER_RANGE[0], on: true };
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 0.0, 1.0], "the GCA at its bottom: closed");
        // The strip at −40 and its GCA at −40 are −80 together: closed, though neither is closed alone.
        state.strips[0].level_decibels = -40.0;
        state.group_control_amplifiers[2].level_decibels = -40.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 0.0, 1.0], "the two levels together");
        state.group_control_amplifiers[2].level_decibels = 0.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 1.0, 0.0], "open again");
    }

    /// Checks that a fader between the two levels stays as it was, in both directions.
    #[test]
    fn a_move_between_the_two_levels_changes_nothing() {
        let mut state = rack_with_rules();
        state.strips[0].level_decibels = -77.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 1.0, 0.0], "from open down to −77: still open");
        state.strips[0].level_decibels = -79.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 0.0, 1.0], "below −78: closed");
        state.strips[0].level_decibels = -76.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 0.0, 1.0], "from closed up to −76: still closed");
        state.strips[0].level_decibels = -75.0;
        assert_eq!(send_gains(&mut state).0[..3], [1.0, 1.0, 0.0], "at −75: open");
    }

    /// Checks that SOLO, PAN and the assigns change no PRE-FADER send under any rule.
    #[test]
    fn solo_pan_and_the_assigns_do_not_count() {
        let mut state = rack_with_rules();
        let before = send_gains(&mut state).0;
        state.strips[5].solo = true;
        state.strips[0].pan = -1.0;
        state.strips[0].master_1 = false;
        state.strips[0].master_2 = false;
        state.strips[0].subs[2] = true;
        assert_eq!(send_gains(&mut state).0[..3], before[..3]);
    }

    /// Checks that with the rule at the start the coefficients are those of before the rule existed (an old set-up
    /// sounds the same), for the fader open and closed.
    #[test]
    fn the_rule_at_the_start_sounds_as_before() {
        let mut state = rack_with_rules();
        for level_decibels in [0.0, -30.0, FADER_RANGE[0]] {
            state.strips[0].level_decibels = level_decibels;
            state.groups[0].level_decibels = level_decibels;
            update_open_faders(&mut state);
            assert_eq!(state.strips[0].coefficients_with_rules(false, 1.0, &RULES_AT_THE_START), state.strips[0].coefficients_with_amplifier(false, 1.0));
            let send_point_gain = if state.strips[0].on { 1.0 } else { 0.0 };
            assert_eq!(state.strips[0].coefficients()[FIRST_AUXILIARY_COEFFICIENT], send_point_gain, "PRE-FADER: CHANNEL ON alone");
            assert_eq!(state.groups[0].coefficients_with_rules(&RULES_AT_THE_START), state.groups[0].coefficients());
        }
    }
}
