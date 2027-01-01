// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the FADERS rack for the Tap host: the route /api/faders, the devices, the signal path of the flows
//! of the rack and the parameters.
//!
//! Why a separate file: the connection to the host is one job, apart from the rack (lib.rs). lib.rs re-exports `plug`.

use crate::second_input::source_of;
use serde_json::Value;
use wbs_plugin::reply::loads_object;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The FADERS plugin. Why: the host calls a `Plugin` for its routes and its devices.
struct FadersPlugin;

impl Plugin for FadersPlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "faders"
    }

    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }

    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/faders" => Some(Ok(json_reply(&crate::status()))),
            // The small reply for the TONE OFF key (tone.rs): the key asks it once a second.
            "/api/faders/tone" => Some(Ok(json_reply(&crate::tone::status()))),
            _ => None,
        }
    }

    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/faders" => Some(loads_object(body).and_then(|parsed| crate::post(&parsed)).map(|reply| json_reply(&reply))),
            _ => None,
        }
    }
}

/// The application, as it declares itself (wbs_plugin::shape). Why: the strips, the master and the insert sends are its flows.
static APP: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "FADERS", model: "M470F", domain: wbs_plugin::shape::Domain::Console, flows: &["wbs-faders-"] };
/// The application, as it declares itself (wbs_plugin::shape). Why: the sub-group buses are the M473's (the longer prefix wins).
static SUBS: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "SUB", model: "M473", domain: wbs_plugin::shape::Domain::Summing, flows: &["wbs-faders-sub", "wbs-faders-s"] };
/// The application, as it declares itself (wbs_plugin::shape). Why: the auxiliary buses are the M479's (the longer prefix wins).
static AUXES: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "AUX", model: "M479", domain: wbs_plugin::shape::Domain::Summing, flows: &["wbs-faders-aux", "wbs-faders-a"] };

/// Plugs the faders into the host: the route, the signal path, the parameters and the start.
///
/// Why: the host calls it once when the Tap starts.
pub fn plug() {
    wbs_plugin::register(&FadersPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::shape::declare(&APP);
    wbs_plugin::shape::declare(&SUBS);
    wbs_plugin::shape::declare(&AUXES);
    wbs_plugin::params::declare(params());
    // The rack receives and transmits when the MXL (Media eXchange Layer) engine is up (3 s after the start).
    wbs_plugin::spawn_named("faders-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the signal path of a flow of the rack (wbs_plugin::path) from the state of the rack now.
///
/// Why: the signal path view shows where the audio of a flow comes from. `hop_in` does the work on a status value.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    // Why the test first: the signal map (XTM (Ward-Beck XTM console) #25) asks each lookup for every flow of the Tap, and the status of the
    // rack is large. Every flow of the rack starts with wbs-faders-.
    if !flow.starts_with("wbs-faders-") {
        return None;
    }
    hop_in(&crate::status(), flow)
}

/// Gives the signal path of a flow of the rack from the status `st` (GET /api/faders): an insert send, or one of the
/// three transmitters with each M470F and M473 that reaches the bus and its settings, and (auxiliary) the INTERCOM talk.
///
/// Why: `hop` gives it the status now. The tests give their own status.
fn hop_in(status: &Value, flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if let Some(hop) = crate::tracks::path(status, flow) {
        return Some(hop);
    }
    // An insert send: the input of the strip (or the output of the equaliser, into the COMPRESSOR), after SENSITIVITY.
    if let Some(rest) = flow.strip_prefix("wbs-faders-") {
        // An INSERT point send: the strip or group after its equaliser and COMPRESSOR, out to the ROUTER.
        let (strip, group) = (rest.strip_prefix("ins-"), rest.strip_prefix("gins-"));
        if let Some((what, number_text, maximum)) = strip.map(|number_text| ("channels", number_text, crate::STRIPS)).or(group.map(|number_text| ("groups", number_text, crate::GROUPS))) {
            if let Some(number) = number_text.parse::<usize>().ok().filter(|candidate| (1..=maximum).contains(candidate)) {
                let owner = &status[what][number - 1];
                let (name, back) = if what == "channels" { (format!("M470F CH {number}"), crate::insert_return_flow(number - 1)) } else { (format!("M473 SUB-GROUP {number}"), crate::group_insert_return_flow(number - 1)) };
                let mut hop = Hop::new();
                if owner["comp"].as_bool().unwrap_or(false) {
                    hop = hop.flow(owner["comp_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else if owner["filt"].as_bool().unwrap_or(false) {
                    hop = hop.flow(owner["filt_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else {
                    let own_flow = strip_input(owner);
                    if !own_flow.is_empty() {
                        hop = hop.flow(own_flow);
                    }
                }
                return Some(hop.step(format!("{name}: INSERT send (after EQ and COMPRESSOR, before the fader), back from the ROUTER's {back}")));
            }
        }
        if let Some(hop) = point_hop(status, rest) {
            return Some(hop);
        }
        for (slot, kind) in crate::INSERTS.iter().enumerate() {
            // A sub-group send: its folded stereo (or the output of the equaliser, into the COMPRESSOR), before its level.
            if let Some(number) = rest.strip_prefix(&format!("g{kind}-")).and_then(|number_text| number_text.parse::<usize>().ok()).filter(|candidate| (1..=crate::GROUPS).contains(candidate)) {
                let group = &status["groups"][number - 1];
                let mut hop = Hop::new();
                if slot == 1 && group["filt"].as_bool().unwrap_or(false) {
                    hop = hop.flow(crate::rack_out(&crate::group_insert_module(number - 1, 0)));
                } else if let Some(own_flow) = group["flow"].as_str().filter(|own_flow| !own_flow.is_empty()) {
                    hop = hop.flow(own_flow);
                }
                let unfed = hop.inputs.is_empty();
                let stepped = hop.step(format!("M473 SUB-GROUP {number}: SUB {number} (+ its input) folded to stereo, {} INSERT send to {}", crate::INSERT_NAME[slot], crate::group_insert_module(number - 1, slot)));
                // No input on the sub-group: the send waits for one by design (idle on the signal map, XTM #25).
                return Some(if unfed { stepped.idle() } else { stepped });
            }
            if let Some(number) = rest.strip_prefix(&format!("{kind}-")).and_then(|number_text| number_text.parse::<usize>().ok()).filter(|candidate| (1..=crate::STRIPS).contains(candidate)) {
                let channel = &status["channels"][number - 1];
                let inserts = [channel["filt"].as_bool().unwrap_or(false), channel["comp"].as_bool().unwrap_or(false)];
                let feed = crate::insert_feed(number - 1, &strip_input(channel), inserts, slot);
                let sensitivity = channel["sens_db"].as_f64().unwrap_or(0.0);
                let what = crate::INSERT_NAME[slot];
                return Some(Hop::new().flow(feed).step(format!(
                    "M470F {} {number}: SENSITIVITY {sensitivity:+.1} dB, {what} INSERT send to {}",
                    if channel["stereo"].as_bool().unwrap_or(false) { "ST" } else { "CH" },
                    crate::insert_module(number - 1, slot)
                )));
            }
        }
    }
    let bus = match flow {
        "wbs-faders-master" => "master",
        "wbs-faders-sub" => "sub",
        "wbs-faders-aux" => "aux",
        "wbs-faders-pfl" => return listen_hop(&status, "pfl", &format!("before the fader ({})", status["pfl_point"].as_str().unwrap_or("pre_fader"))),
        "wbs-faders-afl" => return listen_hop(&status, "afl", "after the fader and PAN"),
        _ => return None,
    };
    let mut hop = Hop::new();
    let mut parts = Vec::new();
    // Solo in place: MASTER and SUB (and so the sub-groups) carry only the soloed and the safe strips. No change to auxiliary.
    let any_solo = on(&status["solo_in_place"]) && status["channels"].as_array()?.iter().any(|channel| on(&channel["solo"]));
    let solo = bus != "aux" && any_solo;
    for channel in status["channels"].as_array()? {
        let flow = source_of(channel);
        if flow.is_empty() || !on(&channel["on"]) || (solo && !heard_in_solo(channel)) {
            continue;
        }
        let number = channel["ch"].as_u64().unwrap_or(0);
        let name = format!("M470F {} {number}", if on(&channel["stereo"]) { "ST" } else { "CH" });
        let fader = level(channel["level_db"].as_f64().unwrap_or(0.0));
        let pan = channel["pan"].as_f64().unwrap_or(0.0);
        let pan = if pan.abs() < 0.01 { "pan centre".to_string() } else { format!("pan {}{:.0}%", if pan < 0.0 { "L" } else { "R" }, pan.abs() * 100.0) };
        let what = match bus {
            "master" => masters(channel).map(|masters_text| format!("{name}: {fader}, {pan}, CH ON, to {masters_text}")),
            "sub" => {
                let subs: Vec<String> = channel["subs"].as_array()?.iter().enumerate().filter(|(_, assigned)| on(assigned)).map(|(sub_index, _)| (sub_index + 1).to_string()).collect();
                (!subs.is_empty()).then(|| format!("{name}: {fader}, {pan}, CH ON, to SUB {}", subs.join(", ")))
            }
            _ => sends(channel, &status["aux_masters"]).map(|sends_text| format!("{name}: {fader}, CH ON, {sends_text}")),
        };
        if let Some(words) = what {
            hop = hop.flow(strip_out(channel));
            parts.push(words);
        }
    }
    // The sub-groups (M473) onto MASTER and auxiliary (a group never goes onto the subs).
    if bus != "sub" {
        for (group_index, group) in status["groups"].as_array()?.iter().enumerate() {
            if !on(&group["on"]) {
                continue;
            }
            let number = group_index + 1;
            let fader = level(group["level_db"].as_f64().unwrap_or(0.0));
            let what = if bus == "master" { masters(group).map(|masters_text| format!("M473 SUB-GROUP {number}: {fader}, ON, to {masters_text}")) } else { sends(group, &status["aux_masters"]).map(|sends_text| format!("M473 SUB-GROUP {number}: {fader}, ON, {sends_text}")) };
            let Some(words) = what else { continue };
            let feeds = group_in(status, group_index, any_solo);
            if feeds.is_empty() {
                continue;
            }
            for feed in feeds {
                hop = hop.flow(feed);
            }
            parts.push(words);
        }
    }
    // The INTERCOM talks into auxiliary n (COMS wbs-coms-aux<n>), before its M479.
    let mut talk = Vec::new();
    if bus == "aux" {
        for (master_index, master) in status["aux_masters"].as_array()?.iter().enumerate() {
            if on(&master["talk"]) {
                hop = hop.flow(format!("wbs-coms-aux{}", master_index + 1));
                talk.push(format!("INTERCOM talk into AUX {}", master_index + 1));
            }
        }
    }
    let out = match bus {
        "master" => "FADERS MASTER (MASTER 1 L, MASTER 2 R)",
        "sub" => "FADERS SUB 1-8 (pairs 1/2, 3/4, 5/6, 7/8, the pan between them)",
        _ => "FADERS AUX 1-4",
    };
    if parts.is_empty() && talk.is_empty() {
        // Nothing assigned: the bus waits for a strip by design (idle on the signal map, XTM #25).
        return Some(hop.step(format!("{out}: nothing assigned")).idle());
    }
    if !parts.is_empty() {
        hop = hop.step(parts.join("; "));
    }
    if !talk.is_empty() {
        hop = hop.step(talk.join("; "));
    }
    // An auxiliary master (M479) that is OFF: its auxiliary is silent on the transmitter, as the face shows.
    let off: Vec<String> = if bus == "aux" {
        status["aux_masters"].as_array()?.iter().enumerate().filter(|(_, master)| !on(&master["on"]) || master["level_db"].as_f64().unwrap_or(0.0) <= crate::AUXILIARY_RANGE[0]).map(|(master_index, _)| (master_index + 1).to_string()).collect()
    } else {
        Vec::new()
    };
    let off = if off.is_empty() { String::new() } else { format!(" (M479 AUX {} OFF)", off.join(", ")) };
    Some(hop.step(format!("Summed onto {out}{}{off}", if solo { " (SOLO IN PLACE: the soloed and the solo safe strips only)" } else { "" })))
}

/// Tells if solo in place lets a channel through: it is soloed or solo safe.
fn heard_in_solo(channel: &Value) -> bool {
    on(&channel["solo"]) || on(&channel["solo_safe"])
}

/// Gives the signal path of the PFL (pre-fader listen) or AFL (after-fader listen) bus: the strips with its key in.
fn listen_hop(status: &Value, key: &str, where_taken: &str) -> Option<wbs_plugin::path::Hop> {
    let mut hop = wbs_plugin::path::Hop::new();
    let mut names = Vec::new();
    for channel in status["channels"].as_array()? {
        let by_solo = key == "afl" && on(&channel["solo"]) && !on(&status["solo_in_place"]);
        if !(on(&channel[key]) || by_solo) || source_of(channel).is_empty() {
            continue;
        }
        hop = hop.flow(if key == "pfl" { strip_listened(channel, status["pfl_point"].as_str().unwrap_or("pre_fader")) } else { strip_out(channel) });
        names.push(format!("CH {}", channel["ch"].as_u64().unwrap_or(0)));
    }
    let bus = key.to_uppercase();
    if names.is_empty() {
        return Some(hop.step(format!("{bus}: no key in")).idle());
    }
    Some(hop.step(format!("{} {where_taken} onto FADERS {bus}", names.join(", "))))
}

/// Gives the flow that PFL (pre-fader listen) hears of a strip, at the place `point`. Why: PFL takes nothing after that place.
fn strip_listened(channel: &Value, point: &str) -> String {
    let flow = source_of(channel).to_string();
    match point {
        "input" => flow,
        "pre_eq" => strip_input(channel),
        "post_eq" => crate::after_inserts(strip_index_of(channel), &strip_input(channel), [on(&channel["filt"]), false]),
        _ => strip_before_fader(channel),
    }
}

/// Tells if a JSON (JavaScript Object Notation) key is true. Why: the status keeps each switch as a JSON boolean.
fn on(value: &Value) -> bool {
    value.as_bool().unwrap_or(false)
}

/// Gives the words of a fader or a group level: "fader OFF" at the bottom, else "fader −6.0 dB".
/// Why: each step of the path tells the level.
fn level(decibels: f64) -> String {
    if decibels <= crate::FADER_RANGE[0] { "fader OFF".to_string() } else { format!("fader {decibels:+.1} dB") }
}

/// Gives the masters that a strip or a group goes to ("MASTER 1 (L) and MASTER 2 (R)"), or None.
/// Why: the path of wbs-faders-master.
fn masters(owner: &Value) -> Option<String> {
    let names: Vec<&str> = [("m1", "MASTER 1 (L)"), ("m2", "MASTER 2 (R)")].iter().filter(|(key, _)| on(&owner[*key])).map(|(_, text)| *text).collect();
    (!names.is_empty()).then(|| names.join(" and "))
}

/// Gives the live auxiliary sends of a strip or a group ("AUX 2 −6.0 dB post fader"), or None. A send is live by the same
/// rule as the mix (`crate::send_live`): its ON key on and its level above off. A PRE-FADER send that the PRE rule of its
/// auxiliary master cuts now (`masters`, the `aux_masters` of the status; before_fader_rule.rs) is left out.
///
/// Why: the path of wbs-faders-aux names only the sends that the auxiliary bus hears (Faders.WBSps.ca#1).
fn sends(owner: &Value, masters: &Value) -> Option<String> {
    // An older status has no `fader_open` and no `pre_rule`: the fader counts as open, the rule is that of the start.
    let fader_is_open = owner["fader_open"].as_bool().unwrap_or(true);
    let is_cut = |send_index: usize, send: &Value| {
        let rule = masters[send_index]["pre_rule"].as_str().and_then(crate::BeforeFaderRule::from_word).unwrap_or_default();
        on(&send["pre"]) && crate::before_fader_gain(rule, true, fader_is_open) == 0.0
    };
    let live: Vec<String> = owner["aux"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, send)| crate::send_live(on(&send["on"]), send["level_db"].as_f64().unwrap_or(crate::AUXILIARY_RANGE[0])))
        .filter(|(send_index, send)| !is_cut(*send_index, send))
        .map(|(send_index, send)| format!("AUX {} {:+.1} dB {}", send_index + 1, send["level_db"].as_f64().unwrap_or(0.0), if on(&send["pre"]) { "pre fader" } else { "post fader" }))
        .collect();
    (!live.is_empty()).then(|| live.join(", "))
}

/// Gives the signal path of a `PRE EQ INSERT` send or a POST FADER INSERT send (`rest`: the flow ID after wbs-faders-).
/// Why: these two points are only on a strip.
fn point_hop(status: &Value, rest: &str) -> Option<wbs_plugin::path::Hop> {
    let (before_equaliser, number_text) = rest.strip_prefix("preeqins-").map(|text| (true, text)).or_else(|| rest.strip_prefix("postins-").map(|text| (false, text)))?;
    let number = number_text.parse::<usize>().ok().filter(|candidate| (1..=crate::STRIPS).contains(candidate))?;
    let channel = &status["channels"][number - 1];
    let (feed, words) = if before_equaliser {
        (source_of(channel).to_string(), format!("PRE EQ INSERT send (after SENSITIVITY, before the EQ), back from the ROUTER's {}", crate::before_equaliser_return_flow(number - 1)))
    } else {
        (strip_before_fader(channel), format!("POST FADER INSERT send (after the fader, before the PAN and the assigns), back from the ROUTER's {}", crate::after_fader_return_flow(number - 1)))
    };
    let hop = wbs_plugin::path::Hop::new();
    let hop = if feed.is_empty() { hop } else { hop.flow(feed) };
    Some(hop.step(format!("M470F CH {number}: {words}")))
}

/// Tells if the INSERT point `key` of a strip is in and a signal comes back through the ROUTER.
fn comes_back(channel: &Value, key: &str) -> bool {
    on(&channel[key]) && !channel[format!("{key}_label").as_str()].as_str().unwrap_or("").is_empty()
}

/// Gives the number of a strip of the status, from 0.
fn strip_index_of(channel: &Value) -> usize {
    (channel["ch"].as_u64().unwrap_or(1) as usize).saturating_sub(1)
}

/// Gives the flow that feeds the equaliser of a strip: the `PRE EQ INSERT` return while a signal comes back, else its input.
fn strip_input(channel: &Value) -> String {
    if comes_back(channel, "ins_pre_eq") {
        crate::before_equaliser_return_flow(strip_index_of(channel))
    } else {
        source_of(channel).to_string()
    }
}

/// Gives the flow that reaches the fader of a strip: the INSERT point return while a signal comes back, else the
/// COMPRESSOR or equaliser module, else what feeds the equaliser.
fn strip_before_fader(channel: &Value) -> String {
    let strip_index = strip_index_of(channel);
    let inserts = [on(&channel["filt"]), on(&channel["comp"])];
    if comes_back(channel, "ins") { crate::insert_return_flow(strip_index) } else { crate::after_inserts(strip_index, &strip_input(channel), inserts) }
}

/// Gives the flow that carries a strip to the buses: the POST FADER INSERT return while a signal comes back, else what
/// reaches its fader.
///
/// Why: the path walks on from there (the hops of the modules give the rest).
pub(crate) fn strip_out(channel: &Value) -> String {
    if comes_back(channel, "ins_post") { crate::after_fader_return_flow(strip_index_of(channel)) } else { strip_before_fader(channel) }
}

/// Gives the flows that feed sub-group `gi` (0-based) after its inserts. Empty: nothing feeds it (no flow patched,
/// no strip with channel ON on its SUB).
///
/// - Its INSERT point return, or its COMPRESSOR or equaliser module, while they are in (their hops give the rest).
/// - Else its own flow and each strip on its SUB (after their inserts).
///
/// `any_solo`: a strip is soloed in place. Then only the soloed and the solo safe strips reach the subs.
///
/// Why: the sub-groups are on the path of MASTER and auxiliary.
fn group_in(status: &Value, group_index: usize, any_solo: bool) -> Vec<String> {
    let group = &status["groups"][group_index];
    let own = group["flow"].as_str().filter(|flow| !flow.is_empty());
    let strips: Vec<&Value> = status["channels"]
        .as_array()
        .map(|channels| channels.iter().filter(|channel| on(&channel["on"]) && on(&channel["subs"][group_index]) && (!any_solo || heard_in_solo(channel)) && !source_of(channel).is_empty()).collect())
        .unwrap_or_default();
    if own.is_none() && strips.is_empty() {
        return Vec::new();
    }
    if on(&group["ins"]) && !group["ins_label"].as_str().unwrap_or("").is_empty() {
        return vec![crate::group_insert_return_flow(group_index)];
    }
    if on(&group["comp"]) {
        return vec![crate::rack_out(&crate::group_insert_module(group_index, 1))];
    }
    if on(&group["filt"]) {
        return vec![crate::rack_out(&crate::group_insert_module(group_index, 0))];
    }
    own.map(str::to_string).into_iter().chain(strips.into_iter().map(strip_out)).collect()
}

/// Gives each parameter of the rack for the registry (`wbs_plugin::params`): each strip (faders/<n>/…), its auxiliary sends
/// (faders/<n>/aux/<k>/…), its SUB keys (faders/<n>/sub/<k>), the sub-groups (faders/group/<n>/…) and the auxiliary
/// masters (faders/aux/<k>/…).
///
/// Why: IS-07, IS-12, the API (Application Programming Interface) card and LOGIC read and set the rack through these parameters.
pub fn params() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    const MODULE: &str = "faders";
    const API_PATH: &str = "/api/faders";
    let (fader_range, auxiliary_range, sensitivity_range) = (crate::FADER_RANGE, crate::AUXILIARY_RANGE, crate::SENSITIVITY_RANGE);
    let mut parameters = Vec::new();
    for number in 1..=crate::STRIPS {
        let (index, path, name) = (number - 1, format!("faders/{number}"), format!("FADERS {number}"));
        let channel_body = |key: &str| format!(r#"{{"ch": {number}, "{key}": $v}}"#);
        parameters.push(Parameter::number(MODULE, format!("{path}/level"), format!("{name} · LEVEL"), fader_range[0], fader_range[1], "dB", 0.1).read(API_PATH, format!("/channels/{index}/level_db")).write(API_PATH, channel_body("level_db")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/on"), format!("{name} · CH ON")).read(API_PATH, format!("/channels/{index}/on")).write(API_PATH, channel_body("on")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/solo"), format!("{name} · SOLO")).read(API_PATH, format!("/channels/{index}/solo")).write(API_PATH, channel_body("solo")).on_air().without_undo());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/solo_safe"), format!("{name} · SOLO SAFE")).read(API_PATH, format!("/channels/{index}/solo_safe")).write(API_PATH, channel_body("solo_safe")));
        // PFL (pre-fader listen) and AFL (after-fader listen) change what the monitor hears, not the programme. The three
        // listen keys are of the moment: no undo presses one again (`without_undo`).
        parameters.push(Parameter::boolean(MODULE, format!("{path}/pfl"), format!("{name} · PFL")).read(API_PATH, format!("/channels/{index}/pfl")).write(API_PATH, channel_body("pfl")).without_undo());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/afl"), format!("{name} · AFL")).read(API_PATH, format!("/channels/{index}/afl")).write(API_PATH, channel_body("afl")).without_undo());
        parameters.push(Parameter::number(MODULE, format!("{path}/pan"), format!("{name} · PAN"), -1.0, 1.0, "", 0.01).read(API_PATH, format!("/channels/{index}/pan")).write(API_PATH, channel_body("pan")));
        // (PICK is the height of the sound: its key is still "pull", its name from before the user changed it)
        parameters.push(Parameter::number(MODULE, format!("{path}/push"), format!("{name} · PUSH"), -1.0, 1.0, "", 0.01).read(API_PATH, format!("/channels/{index}/push")).write(API_PATH, channel_body("push")));
        parameters.push(Parameter::number(MODULE, format!("{path}/pick"), format!("{name} · PICK"), -1.0, 1.0, "", 0.01).read(API_PATH, format!("/channels/{index}/pull")).write(API_PATH, channel_body("pull")));
        parameters.push(Parameter::number(MODULE, format!("{path}/sens"), format!("{name} · SENSITIVITY"), sensitivity_range[0], sensitivity_range[1], "dB", 0.1).read(API_PATH, format!("/channels/{index}/sens_db")).write(API_PATH, channel_body("sens_db")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/filt"), format!("{name} · EQ INSERT")).read(API_PATH, format!("/channels/{index}/filt")).write(API_PATH, channel_body("filt")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/comp"), format!("{name} · COMPRESSOR INSERT")).read(API_PATH, format!("/channels/{index}/comp")).write(API_PATH, channel_body("comp")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/ins"), format!("{name} · INSERT")).read(API_PATH, format!("/channels/{index}/ins")).write(API_PATH, channel_body("ins")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/ins_pre_eq"), format!("{name} · PRE EQ INSERT")).read(API_PATH, format!("/channels/{index}/ins_pre_eq")).write(API_PATH, channel_body("ins_pre_eq")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/ins_post"), format!("{name} · POST FADER INSERT")).read(API_PATH, format!("/channels/{index}/ins_post")).write(API_PATH, channel_body("ins_post")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/m1"), format!("{name} · MASTER 1")).read(API_PATH, format!("/channels/{index}/m1")).write(API_PATH, channel_body("m1")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/m2"), format!("{name} · MASTER 2")).read(API_PATH, format!("/channels/{index}/m2")).write(API_PATH, channel_body("m2")).on_air());
        parameters.push(Parameter::text(MODULE, format!("{path}/input"), format!("{name} · INPUT")).read(API_PATH, format!("/channels/{index}/flow")).write(API_PATH, channel_body("flow")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/stereo"), format!("{name} · STEREO")).read(API_PATH, format!("/channels/{index}/stereo")).write(API_PATH, channel_body("stereo")));
        for sub in 1..=crate::SUBS {
            parameters.push(Parameter::boolean(MODULE, format!("{path}/sub/{sub}"), format!("{name} · SUB {sub}")).read(API_PATH, format!("/channels/{index}/subs/{}", sub - 1)).write(API_PATH, format!(r#"{{"ch": {number}, "subs": {{"{sub}": $v}}}}"#)));
        }
        for auxiliary in 1..=crate::AUXILIARIES {
            let auxiliary_body = |key: &str| format!(r#"{{"ch": {number}, "aux": {auxiliary}, "{key}": $v}}"#);
            let (auxiliary_path, auxiliary_name, auxiliary_pointer) = (format!("{path}/aux/{auxiliary}"), format!("{name} · AUX {auxiliary}"), format!("/channels/{index}/aux/{}", auxiliary - 1));
            parameters.push(Parameter::number(MODULE, format!("{auxiliary_path}/level"), format!("{auxiliary_name} · LEVEL"), auxiliary_range[0], auxiliary_range[1], "dB", 0.1).read(API_PATH, format!("{auxiliary_pointer}/level_db")).write(API_PATH, auxiliary_body("level_db")));
            parameters.push(Parameter::boolean(MODULE, format!("{auxiliary_path}/on"), format!("{auxiliary_name} · ON")).read(API_PATH, format!("{auxiliary_pointer}/on")).write(API_PATH, auxiliary_body("on")));
            parameters.push(Parameter::boolean(MODULE, format!("{auxiliary_path}/pre"), format!("{auxiliary_name} · PRE")).read(API_PATH, format!("{auxiliary_pointer}/pre")).write(API_PATH, auxiliary_body("pre")));
            parameters.push(Parameter::number(MODULE, format!("{auxiliary_path}/pan"), format!("{auxiliary_name} · PAN"), -1.0, 1.0, "", 0.01).read(API_PATH, format!("{auxiliary_pointer}/pan")).write(API_PATH, auxiliary_body("pan")));
            parameters.push(Parameter::number(MODULE, format!("{auxiliary_path}/rear"), format!("{auxiliary_name} · REAR"), 0.0, 1.0, "", 0.01).read(API_PATH, format!("{auxiliary_pointer}/rear")).write(API_PATH, auxiliary_body("rear")));
        }
    }
    for number in 1..=crate::SUBS {
        let (index, path, name) = (number - 1, format!("faders/group/{number}"), format!("M473 SUB {number}"));
        let group_body = |key: &str| format!(r#"{{"group": {number}, "{key}": $v}}"#);
        parameters.push(Parameter::number(MODULE, format!("{path}/level"), format!("{name} · LEVEL"), fader_range[0], fader_range[1], "dB", 0.1).read(API_PATH, format!("/groups/{index}/level_db")).write(API_PATH, group_body("level_db")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/on"), format!("{name} · ON")).read(API_PATH, format!("/groups/{index}/on")).write(API_PATH, group_body("on")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/m1"), format!("{name} · MASTER 1")).read(API_PATH, format!("/groups/{index}/m1")).write(API_PATH, group_body("m1")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/m2"), format!("{name} · MASTER 2")).read(API_PATH, format!("/groups/{index}/m2")).write(API_PATH, group_body("m2")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/filt"), format!("{name} · EQ INSERT")).read(API_PATH, format!("/groups/{index}/filt")).write(API_PATH, group_body("filt")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/comp"), format!("{name} · COMPRESSOR INSERT")).read(API_PATH, format!("/groups/{index}/comp")).write(API_PATH, group_body("comp")));
        parameters.push(Parameter::boolean(MODULE, format!("{path}/ins"), format!("{name} · INSERT")).read(API_PATH, format!("/groups/{index}/ins")).write(API_PATH, group_body("ins")));
    }
    parameters.push(Parameter::boolean(MODULE, "faders/listen_clear", "FADERS · SOLO CLEAR").read(API_PATH, "/listen_clear").write(API_PATH, r#"{"listen_clear": $v}"#).without_undo());
    for auxiliary in 1..=crate::AUXILIARIES {
        let (index, path, name) = (auxiliary - 1, format!("faders/aux/{auxiliary}"), format!("M479 AUX {auxiliary}"));
        let master_body = |key: &str| format!(r#"{{"aux_master": {auxiliary}, "{key}": $v}}"#);
        parameters.push(Parameter::number(MODULE, format!("{path}/level"), format!("{name} · LEVEL"), auxiliary_range[0], auxiliary_range[1], "dB", 0.1).read(API_PATH, format!("/aux_masters/{index}/level_db")).write(API_PATH, master_body("level_db")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/on"), format!("{name} · ON")).read(API_PATH, format!("/aux_masters/{index}/on")).write(API_PATH, master_body("on")).on_air());
    }
    // New parameters go here, at the end: NMOS (Networked Media Open Specifications) IS-12 numbers them in this order.
    // The mode of SOLO can take signal off air (solo in place mutes the other strips), so it is marked `on_air`. A change
    // of the mode puts every SOLO key out, so an undo of it would not bring the console back: it is `without_undo`.
    parameters.push(Parameter::boolean(MODULE, "faders/solo_in_place", "FADERS · SOLO IN PLACE").read(API_PATH, "/solo_in_place").write(API_PATH, r#"{"solo_in_place": $v}"#).on_air().without_undo().two_presses("solo_mode"));
    let listen_points: Vec<&str> = crate::ListenPoint::ALL.iter().map(|point| point.name()).collect();
    parameters.push(Parameter::options(MODULE, "faders/pfl_point", "FADERS · PFL POINT", &listen_points).read(API_PATH, "/pfl_point").write(API_PATH, r#"{"pfl_point": $v}"#));
    parameters.extend(before_fader_rule_parameters());
    parameters.extend(crate::second_input::parameters());
    parameters.extend(crate::replay::parameters());
    // "On air", worked out from the whole path (on_air.rs): read only. They do not have the mark `on_air` ("can take
    // signal off air"): they say what is on air, they change nothing. The rack sets their tallies itself (`own_tally`).
    for number in 1..=crate::STRIPS {
        let (path, label) = crate::on_air::strip_tally(number);
        parameters.push(Parameter::boolean(MODULE, path, label).read(API_PATH, format!("/channels/{}/on_air", number - 1)).own_tally());
    }
    for number in 1..=crate::GROUPS {
        let (path, label) = crate::on_air::group_tally(number);
        parameters.push(Parameter::boolean(MODULE, path, label).read(API_PATH, format!("/groups/{}/on_air", number - 1)).own_tally());
    }
    parameters.push(Parameter::boolean(MODULE, crate::on_air::ANY_TALLY.0, crate::on_air::ANY_TALLY.1).read(API_PATH, "/on_air").own_tally());
    // Line-up tone (tone.rs, XTM issue 403): the marks are read only; TONE OFF is an action of one message. The input
    // of a sub-group is a parameter so that an undo can bring back the flow that TONE OFF took off.
    for number in 1..=crate::STRIPS {
        parameters.push(Parameter::boolean(MODULE, format!("faders/{number}/tone"), format!("FADERS {number} · TONE")).read(API_PATH, format!("/channels/{}/tone", number - 1)));
    }
    for number in 1..=crate::GROUPS {
        parameters.push(Parameter::boolean(MODULE, format!("faders/group/{number}/tone"), format!("M473 SUB {number} · TONE")).read(API_PATH, format!("/groups/{}/tone", number - 1)));
    }
    parameters.push(Parameter::boolean(MODULE, "faders/tone", "FADERS · TONE ON THE CONSOLE").read(API_PATH, "/tone"));
    parameters.push(Parameter::action(MODULE, "faders/tone_off", "FADERS · TONE OFF").write(API_PATH, r#"{"tone_off": true}"#));
    for number in 1..=crate::GROUPS {
        parameters.push(Parameter::text(MODULE, format!("faders/group/{number}/input"), format!("M473 SUB {number} · INPUT")).read(API_PATH, format!("/groups/{}/flow", number - 1)).write(API_PATH, format!(r#"{{"group": {number}, "flow": $v}}"#)).on_air());
    }
    // The triggers of the listen buses (XTM issue 452): read-only, so LOGIC, IS-07 and the control protocols see them.
    for (key, label) in [("pfl", "PFL ACTIVE"), ("afl", "AFL ACTIVE"), ("active", "SOLO INPUT ACTIVE"), ("solo_in_place", "SOLO IN PLACE ACTIVE")] {
        parameters.push(Parameter::boolean(MODULE, format!("faders/listen/{key}"), format!("FADERS · {label}")).read(API_PATH, format!("/listen/{key}")));
    }
    parameters
}

/// Gives the PRE rule of each auxiliary master (faders/aux/<k>/pre_rule; XTM #433). They come after every parameter
/// from before them.
///
/// Why there: IS-12 numbers its objects in the order of the list, so a new parameter must not move an older one.
fn before_fader_rule_parameters() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    let words: Vec<&str> = crate::before_fader_rule::RULE_WORDS.iter().map(|(_, word)| *word).collect();
    (1..=crate::AUXILIARIES)
        .map(|auxiliary| {
            Parameter::options("faders", format!("faders/aux/{auxiliary}/pre_rule"), format!("M479 AUX {auxiliary} · PRE RULE"), &words)
                .read("/api/faders", format!("/aux_masters/{}/pre_rule", auxiliary - 1))
                .write("/api/faders", format!(r#"{{"aux_master": {auxiliary}, "pre_rule": $v}}"#))
                .on_air()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// Each parameter reads a value from the status, and each write body is valid JSON.
    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let status = crate::status();
        let parameters = super::params();
        for leaf in ["level", "push", "pick"] {
            assert!(parameters.iter().any(|parameter| parameter.path == format!("faders/3/{leaf}")), "no parameter {leaf}");
        }
        for parameter in &parameters {
            // An action (TONE OFF) reads nothing: it has only its body.
            if parameter.kind == wbs_plugin::params::Kind::Action {
                assert!(parameter.get.is_none() && parameter.body(&serde_json::Value::Null).is_ok(), "{}", parameter.path);
                continue;
            }
            let (_, pointer) = parameter.get.as_ref().unwrap();
            assert!(status.pointer(pointer).is_some(), "{} reads nothing at {pointer}", parameter.path);
            let probe = match &parameter.kind {
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                wbs_plugin::params::Kind::Enum(options) => serde_json::json!(options[0]),
                _ => serde_json::json!(0),
            };
            // A parameter that is read only (a tally) has no body.
            if parameter.set.is_some() {
                parameter.body(&probe).unwrap_or_else(|error| panic!("{error}"));
            }
        }
    }

    /// One message turns solo in place on: the mark of two presses is for the pages, and the Tap asks nothing
    /// (XTM issue 400: LOGIC and the control protocols act at once).
    #[test]
    fn one_message_sets_the_parameter_that_is_marked_for_two_presses() {
        let parameters = super::params();
        let marked: Vec<&wbs_plugin::params::Parameter> = parameters.iter().filter(|parameter| parameter.two_presses.is_some()).collect();
        assert_eq!(marked.iter().map(|parameter| parameter.path.as_str()).collect::<Vec<_>>(), ["faders/solo_in_place"]);
        let (route, body) = marked[0].body(&serde_json::json!(true)).unwrap();
        assert_eq!(route, "/api/faders");
        let parsed = crate::body::parse(body.as_object().unwrap()).unwrap();
        assert!(matches!(parsed, crate::body::FadersPost::SoloMode(setting) if setting.solo_in_place), "the body of the one message is the whole change");
        let mut state = crate::Rack::new();
        crate::set_solo_mode(&mut state, true);
        assert!(state.solo_in_place);
    }

    /// The listen keys, SOLO CLEAR and the mode of SOLO are not in the change log; the mode is marked on air; the two
    /// console settings come after every parameter from before them (the PRE rules, the second inputs and REPLAY are
    /// newer, and come after them). The four triggers of the listen buses are the last of the list.
    #[test]
    fn the_listen_keys_and_the_solo_mode_are_without_undo_and_the_new_parameters_are_last() {
        let parameters = super::params();
        let of = |path: &str| parameters.iter().find(|parameter| parameter.path == path).unwrap_or_else(|| panic!("no parameter {path}"));
        for path in ["faders/3/solo", "faders/3/pfl", "faders/3/afl", "faders/listen_clear", "faders/solo_in_place"] {
            assert!(of(path).without_undo, "{path} must not be in the change log");
        }
        for path in ["faders/3/solo_safe", "faders/3/on", "faders/3/level", "faders/pfl_point"] {
            assert!(!of(path).without_undo, "{path} is a setting: an undo may set it back");
        }
        assert!(of("faders/solo_in_place").on_air && of("faders/3/solo").on_air && !of("faders/3/pfl").on_air && !of("faders/pfl_point").on_air);
        let older = parameters.iter().position(|parameter| parameter.path == "faders/aux/8/on").expect("the ON of the last auxiliary master") + 1;
        let next_two: Vec<&str> = parameters[older..older + 2].iter().map(|parameter| parameter.path.as_str()).collect();
        assert_eq!(next_two, ["faders/solo_in_place", "faders/pfl_point"]);
        // The on-air tallies came after them (XTM issue 401): 128 channels, eight sub-groups and the console, the last.
        // The tone parameters came after those (XTM issue 403): 128 marks, eight marks, the console, the action, and
        // the inputs of the eight sub-groups. The four triggers of the listen buses are the last (XTM issue 452).
        let tallies = crate::STRIPS + crate::GROUPS + 1;
        let tones = crate::STRIPS + crate::GROUPS + 2 + crate::GROUPS;
        let before_triggers = parameters.len() - 4;
        let tone_list: Vec<&str> = parameters[before_triggers - tones..before_triggers].iter().map(|parameter| parameter.path.as_str()).collect();
        assert_eq!((tone_list[0], tone_list[crate::STRIPS], tone_list[tallies - 1], tone_list[tallies], tone_list[tallies + 1], tone_list[tones - 1]), ("faders/1/tone", "faders/group/1/tone", "faders/tone", "faders/tone_off", "faders/group/1/input", "faders/group/8/input"));
        assert!(of("faders/3/tone").set.is_none() && of("faders/tone").set.is_none() && of("faders/tone_off").kind == wbs_plugin::params::Kind::Action);
        assert_eq!(of("faders/group/2/input").body(&serde_json::json!("wbs-test")).unwrap().1, serde_json::json!({"group": 2, "flow": "wbs-test"}));
        let on_air = &parameters[before_triggers - tones - tallies..before_triggers - tones];
        assert_eq!((on_air[0].path.as_str(), on_air[crate::STRIPS].path.as_str(), on_air[tallies - 1].path.as_str()), ("faders/1/on_air", "faders/group/1/on_air", "faders/on_air"));
        // They only read, they are no "can take signal off air" mark, and the rack sets their tallies itself.
        assert!(on_air.iter().all(|parameter| parameter.set.is_none() && !parameter.on_air && parameter.own_tally && parameter.kind == wbs_plugin::params::Kind::Bool));
        assert!(!of("faders/3/on").own_tally);
        // The second press for solo in place belongs to the page (XTM issue 400): the mark names the row of the table.
        assert_eq!(of("faders/solo_in_place").two_presses, Some("solo_mode"));
        let last_four: Vec<&str> = parameters[parameters.len() - 4..].iter().map(|parameter| parameter.path.as_str()).collect();
        assert_eq!(last_four, ["faders/listen/pfl", "faders/listen/afl", "faders/listen/active", "faders/listen/solo_in_place"]);
        for path in &last_four {
            assert!(of(path).set.is_none() && !of(path).on_air, "{path} is a trigger: read-only");
        }
        assert_eq!(of("faders/pfl_point").kind, wbs_plugin::params::Kind::Enum(vec!["input".into(), "pre_eq".into(), "post_eq".into(), "pre_fader".into()]));
        let (_, body) = of("faders/pfl_point").body(&serde_json::json!("post_eq")).unwrap();
        assert_eq!(body, serde_json::json!({"pfl_point": "post_eq"}));
    }

    /// A status with channel 1 (flow "in-1", channel ON, on MASTER 1 and 2, SUB 3) and the rest empty; eight sub-groups ON on
    /// both masters with no flow; four auxiliary masters ON. Why: the path tests change it from here.
    fn rack() -> serde_json::Value {
        let sends = serde_json::json!(vec![serde_json::json!({"level_db": -60.0, "pre": false, "on": true}); 8]);
        let mut channels: Vec<serde_json::Value> = (1..=crate::STRIPS)
            .map(|number| serde_json::json!({"ch": number, "stereo": false, "flow": "", "on": true, "solo": false, "level_db": 0.0, "pan": 0.0, "m1": false, "m2": false, "subs": [false, false, false, false, false, false, false, false], "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": sends}))
            .collect();
        channels[0]["flow"] = "in-1".into();
        channels[0]["m1"] = true.into();
        channels[0]["m2"] = true.into();
        channels[0]["subs"][2] = true.into();
        let groups: Vec<serde_json::Value> = (1..=crate::GROUPS)
            .map(|number| serde_json::json!({"group": number, "flow": "", "on": true, "level_db": 0.0, "m1": true, "m2": true, "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": sends}))
            .collect();
        serde_json::json!({"channels": channels, "groups": groups, "aux_masters": vec![serde_json::json!({"level_db": 0.0, "on": true, "talk": false}); 8]})
    }

    /// Checks the path through the three INSERT points of a strip: each send names what feeds it, and the bus takes the
    /// POST FADER INSERT return while a signal comes back.
    #[test]
    fn the_insert_points_are_on_the_path() {
        use wbs_plugin::path::Input;
        let mut status = rack();
        status["channels"][0]["flow"] = "in-1".into();
        status["channels"][0]["m1"] = true.into();
        for (key, label) in [("ins_pre_eq", "ins_pre_eq_label"), ("ins", "ins_label"), ("ins_post", "ins_post_label")] {
            status["channels"][0][key] = true.into();
            status["channels"][0][label] = "BACK".into();
        }
        let feeds = |flow: &str| super::hop_in(&status, flow).unwrap().inputs;
        assert_eq!(feeds("wbs-faders-preeqins-1"), [Input::Flow("in-1".into())]);
        assert_eq!(feeds("wbs-faders-ins-1"), [Input::Flow(crate::before_equaliser_return_flow(0))]);
        assert_eq!(feeds("wbs-faders-postins-1"), [Input::Flow(crate::insert_return_flow(0))]);
        // Channel 1 reaches MASTER directly and through its sub-group: both take the return.
        let master = feeds("wbs-faders-master");
        assert!(!master.is_empty() && master.iter().all(|input| *input == Input::Flow(crate::after_fader_return_flow(0))), "{master:?}");
    }

    /// Gives the words of all the steps of a hop. Why: the tests look for names in them.
    fn words(hop: &wbs_plugin::path::Hop) -> String {
        hop.steps.join(" | ")
    }

    /// An auxiliary send with its ON key off is not on the path of wbs-faders-aux; with ON it is (Faders.WBSps.ca#1).
    #[test]
    fn an_auxiliary_send_that_is_off_is_not_on_the_path() {
        let mut status = rack();
        status["channels"][0]["aux"][1] = serde_json::json!({"level_db": -6.0, "pre": false, "on": false});
        let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
        assert!(!words(&hop).contains("CH 1"), "{}", words(&hop));
        assert!(hop.inputs.is_empty(), "{:?}", hop.inputs);
        status["channels"][0]["aux"][1]["on"] = true.into();
        let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
        assert!(words(&hop).contains("M470F CH 1: fader +0.0 dB, CH ON, AUX 2 -6.0 dB post fader"), "{}", words(&hop));
    }

    /// A sub-group fed by a strip on its SUB is on the path of wbs-faders-master, with the strip's flow as its input;
    /// a group with nothing feeding it is not.
    #[test]
    fn a_sub_group_is_on_the_master_path() {
        let status = rack();
        let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
        let words_text = words(&hop);
        assert!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, to MASTER 1 (L) and MASTER 2 (R)"), "{words_text}");
        assert!(!words_text.contains("SUB-GROUP 1:") && !words_text.contains("SUB-GROUP 4:"), "empty groups are not listed: {words_text}");
        assert_eq!(hop.inputs.iter().filter(|input| **input == wbs_plugin::path::Input::Flow("in-1".into())).count(), 2, "CH 1 direct and through SUB 3");
        // With its equaliser in, the group comes back from its M462B.
        let mut status = rack();
        status["groups"][2]["filt"] = true.into();
        let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
        assert!(hop.inputs.contains(&wbs_plugin::path::Input::Flow(crate::rack_out(&crate::group_insert_module(2, 0)))));
    }

    /// The path of wbs-faders-master names the source that is heard: input 2 when it is in use (XTM #429), also with
    /// no source on input 1.
    #[test]
    fn the_master_path_names_the_input_in_use() {
        use wbs_plugin::path::Input;
        let mut status = rack();
        status["channels"][0]["second"] = serde_json::json!({"flow": "in-spare"});
        let inputs = |status: &serde_json::Value| super::hop_in(status, "wbs-faders-master").unwrap().inputs;
        assert!(inputs(&status).contains(&Input::Flow("in-1".into())) && !inputs(&status).contains(&Input::Flow("in-spare".into())));
        status["channels"][0]["input_in_use"] = 2.into();
        assert!(inputs(&status).contains(&Input::Flow("in-spare".into())) && !inputs(&status).contains(&Input::Flow("in-1".into())));
        status["channels"][0]["flow"] = "".into();
        assert!(inputs(&status).contains(&Input::Flow("in-spare".into())));
    }

    /// A live group auxiliary send and the INTERCOM talk are on the path of wbs-faders-aux; an auxiliary master that is OFF shows.
    #[test]
    fn group_sends_and_talk_are_on_the_auxiliary_path() {
        let mut status = rack();
        status["groups"][2]["aux"][0] = serde_json::json!({"level_db": -3.0, "pre": true, "on": true});
        status["aux_masters"][1]["talk"] = true.into();
        status["aux_masters"][3]["on"] = false.into();
        let hop = super::hop_in(&status, "wbs-faders-aux").unwrap();
        let words_text = words(&hop);
        assert!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, AUX 1 -3.0 dB pre fader"), "{words_text}");
        assert!(words_text.contains("INTERCOM talk into AUX 2"), "{words_text}");
        assert!(words_text.contains("(M479 AUX 4 OFF)"), "{words_text}");
        assert!(hop.inputs.contains(&wbs_plugin::path::Input::Flow("wbs-coms-aux2".into())));
        // The group send with its ON key off: gone.
        status["groups"][2]["aux"][0]["on"] = false.into();
        assert!(!words(&super::hop_in(&status, "wbs-faders-aux").unwrap()).contains("SUB-GROUP"));
    }

    /// The SDP (Session Description Protocol) follows the buses (user, 2026-12-19: "a mix and a sub and a sub group should update the sdp and the
    /// signalling as things are added and taken from the busses"): a strip put on the MIX, on a SUB, or through a
    /// SUB-GROUP is on that bus's path at once, and gone again when taken off. The AES67 transmitter of the bus reads
    /// this path each 3 s and announces a new SDP version when it changes (apps/aes67 info.rs), so the path is the
    /// signalling.
    #[test]
    fn the_buses_follow_what_is_added_and_taken() {
        use wbs_plugin::path::Input;
        let has = |status: &serde_json::Value, bus: &str| {
            let hop = super::hop_in(status, bus).unwrap();
            (hop.inputs.contains(&Input::Flow("in-2".into())), words(&hop))
        };
        let mut status = rack();
        status["channels"][1]["flow"] = "in-2".into();
        for bus in ["wbs-faders-master", "wbs-faders-sub"] {
            assert!(!has(&status, bus).0, "CH 2 on no bus yet: not on {bus}");
        }
        // the MIX: Channel 2 added to MASTER 1, then taken off
        status["channels"][1]["m1"] = true.into();
        let (on, words_text) = has(&status, "wbs-faders-master");
        assert!(on && words_text.contains("M470F CH 2"), "added to the mix: {words_text}");
        status["channels"][1]["m1"] = false.into();
        let (on, words_text) = has(&status, "wbs-faders-master");
        assert!(!on && !words_text.contains("M470F CH 2"), "taken from the mix: {words_text}");
        // a SUB: Channel 2 added to SUB 5, then taken off
        status["channels"][1]["subs"][4] = true.into();
        let (on, words_text) = has(&status, "wbs-faders-sub");
        assert!(on && words_text.contains("CH 2"), "added to SUB 5: {words_text}");
        // … and so through SUB-GROUP 5 onto the mix
        let (on, words_text) = has(&status, "wbs-faders-master");
        assert!(on && words_text.contains("M473 SUB-GROUP 5"), "SUB-GROUP 5 carries CH 2 to the mix: {words_text}");
        status["channels"][1]["subs"][4] = false.into();
        let (on, words_text) = has(&status, "wbs-faders-sub");
        assert!(!on && !words_text.contains("CH 2"), "taken from SUB 5: {words_text}");
        let (on, words_text) = has(&status, "wbs-faders-master");
        assert!(!on && !words_text.contains("SUB-GROUP 5:"), "SUB-GROUP 5 empty again, off the mix path: {words_text}");
        // a strip switched off leaves every bus
        status["channels"][0]["on"] = false.into();
        let hop = super::hop_in(&status, "wbs-faders-master").unwrap();
        assert!(!hop.inputs.contains(&Input::Flow("in-1".into())), "CH 1 off: {}", words(&hop));
    }

    /// The PRE rule of each auxiliary master comes after every parameter from before it (the last of them is the place
    /// of PFL; the parameters of the second inputs are newer, and come after the rules), an option list with
    /// `channel_on` first, and its body sets the rule.
    #[test]
    fn the_rules_of_the_sends_before_the_fader_come_after_the_older_parameters() {
        let parameters = super::params();
        let older = parameters.iter().position(|parameter| parameter.path == "faders/pfl_point").expect("the place of PFL") + 1;
        let last = &parameters[older..older + crate::AUXILIARIES];
        for (index, parameter) in last.iter().enumerate() {
            assert_eq!(parameter.path, format!("faders/aux/{}/pre_rule", index + 1));
            assert!(matches!(&parameter.kind, wbs_plugin::params::Kind::Enum(options) if options[0] == "channel_on" && options.len() == 3));
        }
        assert_eq!(last[2].label, "M479 AUX 3 · PRE RULE");
        assert_eq!(last[2].body(&serde_json::json!("cut_when_open")).unwrap().1, serde_json::json!({"aux_master": 3, "pre_rule": "cut_when_open"}));
        assert!(last[2].body(&serde_json::json!("sometimes")).is_err(), "an unknown word is an error");
        assert_eq!(parameters[older + crate::AUXILIARIES].path, "faders/1/second/input", "the parameters of the second inputs come next");
    }

    /// A PRE-FADER send that the PRE rule of its auxiliary master cuts is not on the path of wbs-faders-aux; a send after
    /// the fader follows no rule.
    #[test]
    fn a_send_that_its_rule_cuts_is_not_on_the_path() {
        let path_words = |status: &serde_json::Value| words(&super::hop_in(status, "wbs-faders-aux").unwrap());
        for (rule, fader_open, heard) in [("channel_on", true, true), ("channel_on", false, true), ("cut_when_closed", true, true), ("cut_when_closed", false, false), ("cut_when_open", true, false), ("cut_when_open", false, true)] {
            let mut status = rack();
            status["channels"][0]["aux"][1] = serde_json::json!({"level_db": -6.0, "pre": true, "on": true});
            status["channels"][0]["fader_open"] = fader_open.into();
            status["groups"][2]["aux"][1] = serde_json::json!({"level_db": -3.0, "pre": true, "on": true});
            status["groups"][2]["fader_open"] = fader_open.into();
            status["aux_masters"][1]["pre_rule"] = rule.into();
            let words_text = path_words(&status);
            assert_eq!(words_text.contains("M470F CH 1: fader +0.0 dB, CH ON, AUX 2 -6.0 dB pre fader"), heard, "{rule}, open {fader_open}: {words_text}");
            assert_eq!(words_text.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, AUX 2 -3.0 dB pre fader"), heard, "{rule}, open {fader_open}: {words_text}");
            status["channels"][0]["aux"][1]["pre"] = false.into();
            assert!(path_words(&status).contains("AUX 2 -6.0 dB post fader"), "a send after the fader stays, {rule}");
        }
    }

    /// The path and the mix share one rule for a live send.
    #[test]
    fn the_send_rule_is_the_mix_rule() {
        assert!(crate::send_live(true, -6.0));
        assert!(!crate::send_live(false, -6.0), "ON off");
        assert!(!crate::send_live(true, crate::AUXILIARY_RANGE[0]), "at the bottom");
    }

    #[test]
    fn the_app_declares_itself() {
        wbs_plugin::shape::declare(&super::APP);
        wbs_plugin::shape::declare(&super::SUBS);
        wbs_plugin::shape::declare(&super::AUXES);
        let app = wbs_plugin::shape::app_of("wbs-faders-master").unwrap();
        assert_eq!((app.name, app.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-master");
        let app = wbs_plugin::shape::app_of("wbs-faders-filt-3").unwrap();
        assert_eq!((app.name, app.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-filt-3");
        let app = wbs_plugin::shape::app_of("wbs-faders-s3").unwrap();
        assert_eq!((app.name, app.domain.name()), ("SUB", "SUMMING"), "wbs-faders-s3");
        let app = wbs_plugin::shape::app_of("wbs-faders-sub").unwrap();
        assert_eq!((app.name, app.domain.name()), ("SUB", "SUMMING"), "wbs-faders-sub");
        let app = wbs_plugin::shape::app_of("wbs-faders-a2").unwrap();
        assert_eq!((app.name, app.domain.name()), ("AUX", "SUMMING"), "wbs-faders-a2");
    }
}
