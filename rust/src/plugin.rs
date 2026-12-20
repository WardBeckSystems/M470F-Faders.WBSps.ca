// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the FADERS rack for the Tap host: the route /api/faders, the devices, the signal path of the flows
//! of the rack and the parameters.
//!
//! Why a separate file: the connection to the host is one job, apart from the rack (lib.rs). lib.rs re-exports `plug`.

use serde_json::Value;
use wbs_plugin::reply::loads_obj;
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
            _ => None,
        }
    }

    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/faders" => Some(loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v))),
            _ => None,
        }
    }
}

/// The application, as it declares itself (wbs_plugin::shape). Why: the strips, the master and the insert sends are its flows.
static APP: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "FADERS", model: "M470F", domain: wbs_plugin::shape::Domain::Console, flows: &["wbs-faders-"] };
/// The application, as it declares itself (wbs_plugin::shape). Why: the sub-group buses are the M473's (the longer prefix wins).
static SUBS: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "SUB", model: "M473", domain: wbs_plugin::shape::Domain::Summing, flows: &["wbs-faders-sub", "wbs-faders-s"] };
/// The application, as it declares itself (wbs_plugin::shape). Why: the aux buses are the M479's (the longer prefix wins).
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
    // The rack receives and transmits when the MXL engine is up (3 s after the start).
    wbs_plugin::spawn_named("faders-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the signal path of a flow of the rack (wbs_plugin::path) from the state of the rack now.
///
/// Why: the signal path view shows where the audio of a flow comes from. `hop_in` does the work on a status value.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    // Why the test first: the signal map (XTM #25) asks each lookup for every flow of the Tap, and the status of the
    // rack is large. Every flow of the rack starts with wbs-faders-.
    if !flow.starts_with("wbs-faders-") {
        return None;
    }
    hop_in(&crate::status(), flow)
}

/// Gives the signal path of a flow of the rack from the status `st` (GET /api/faders): an insert send, or one of the
/// three transmitters with each M470F and M473 that reaches the bus and its settings, and (AUX) the INTERCOM talk.
///
/// Why: `hop` gives it the status now. The tests give their own status.
fn hop_in(st: &Value, flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    // An insert send: the input of the strip (or the output of the EQ, into the COMPRESSOR), after SENSITIVITY.
    if let Some(rest) = flow.strip_prefix("wbs-faders-") {
        // An INSERT point send: the strip or group after its EQ and COMPRESSOR, out to the ROUTER.
        let (strip, group) = (rest.strip_prefix("ins-"), rest.strip_prefix("gins-"));
        if let Some((what, n, max)) = strip.map(|n| ("channels", n, crate::STRIPS)).or(group.map(|n| ("groups", n, crate::GROUPS))) {
            if let Some(n) = n.parse::<usize>().ok().filter(|n| (1..=max).contains(n)) {
                let c = &st[what][n - 1];
                let (name, back) = if what == "channels" { (format!("M470F CH {n}"), crate::ins_ret_flow(n - 1)) } else { (format!("M473 SUB-GROUP {n}"), crate::group_ins_ret_flow(n - 1)) };
                let mut h = Hop::new();
                if c["comp"].as_bool().unwrap_or(false) {
                    h = h.flow(c["comp_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else if c["filt"].as_bool().unwrap_or(false) {
                    h = h.flow(c["filt_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else if let Some(f) = c["flow"].as_str().filter(|f| !f.is_empty()) {
                    h = h.flow(f);
                }
                return Some(h.step(format!("{name}: INSERT send (after EQ and COMPRESSOR, before the fader), back from the ROUTER's {back}")));
            }
        }
        for (w, kind) in crate::INSERTS.iter().enumerate() {
            // A sub-group send: its folded stereo (or the output of the EQ, into the COMPRESSOR), before its level.
            if let Some(n) = rest.strip_prefix(&format!("g{kind}-")).and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=crate::GROUPS).contains(n)) {
                let g = &st["groups"][n - 1];
                let mut h = Hop::new();
                if w == 1 && g["filt"].as_bool().unwrap_or(false) {
                    h = h.flow(crate::rack_out(&crate::group_insert_module(n - 1, 0)));
                } else if let Some(f) = g["flow"].as_str().filter(|f| !f.is_empty()) {
                    h = h.flow(f);
                }
                let unfed = h.inputs.is_empty();
                let h = h.step(format!("M473 SUB-GROUP {n}: SUB {n} (+ its input) folded to stereo, {} INSERT send to {}", crate::INSERT_NAME[w], crate::group_insert_module(n - 1, w)));
                // No input on the sub-group: the send waits for one by design (idle on the signal map, XTM #25).
                return Some(if unfed { h.idle() } else { h });
            }
            if let Some(n) = rest.strip_prefix(&format!("{kind}-")).and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=crate::STRIPS).contains(n)) {
                let c = &st["channels"][n - 1];
                let ins = [c["filt"].as_bool().unwrap_or(false), c["comp"].as_bool().unwrap_or(false)];
                let feed = crate::insert_feed(n - 1, c["flow"].as_str().unwrap_or(""), ins, w);
                let sens = c["sens_db"].as_f64().unwrap_or(0.0);
                let what = crate::INSERT_NAME[w];
                return Some(Hop::new().flow(feed).step(format!(
                    "M470F {} {n}: SENSITIVITY {sens:+.1} dB, {what} INSERT send to {}",
                    if c["stereo"].as_bool().unwrap_or(false) { "ST" } else { "CH" },
                    crate::insert_module(n - 1, w)
                )));
            }
        }
    }
    let bus = match flow {
        "wbs-faders-master" => "master",
        "wbs-faders-sub" => "sub",
        "wbs-faders-aux" => "aux",
        _ => return None,
    };
    let mut h = Hop::new();
    let mut parts = Vec::new();
    // SOLO in place: MASTER and SUB (and so the sub-groups) carry only the soloed strips. No change to AUX.
    let any_solo = st["channels"].as_array()?.iter().any(|c| on(&c["solo"]));
    let solo = bus != "aux" && any_solo;
    for c in st["channels"].as_array()? {
        let f = c["flow"].as_str().unwrap_or("");
        if f.is_empty() || !on(&c["on"]) || (solo && !on(&c["solo"])) {
            continue;
        }
        let n = c["ch"].as_u64().unwrap_or(0);
        let name = format!("M470F {} {n}", if on(&c["stereo"]) { "ST" } else { "CH" });
        let fader = level(c["level_db"].as_f64().unwrap_or(0.0));
        let pan = c["pan"].as_f64().unwrap_or(0.0);
        let pan = if pan.abs() < 0.01 { "pan centre".to_string() } else { format!("pan {}{:.0}%", if pan < 0.0 { "L" } else { "R" }, pan.abs() * 100.0) };
        let what = match bus {
            "master" => masters(c).map(|m| format!("{name}: {fader}, {pan}, CH ON, to {m}")),
            "sub" => {
                let s: Vec<String> = c["subs"].as_array()?.iter().enumerate().filter(|(_, v)| on(v)).map(|(k, _)| (k + 1).to_string()).collect();
                (!s.is_empty()).then(|| format!("{name}: {fader}, {pan}, CH ON, to SUB {}", s.join(", ")))
            }
            _ => sends(c).map(|a| format!("{name}: {fader}, CH ON, {a}")),
        };
        if let Some(w) = what {
            h = h.flow(strip_out(c));
            parts.push(w);
        }
    }
    // The sub-groups (M473) onto MASTER and AUX (a group never goes onto the subs).
    if bus != "sub" {
        for (gi, g) in st["groups"].as_array()?.iter().enumerate() {
            if !on(&g["on"]) {
                continue;
            }
            let n = gi + 1;
            let fader = level(g["level_db"].as_f64().unwrap_or(0.0));
            let what = if bus == "master" { masters(g).map(|m| format!("M473 SUB-GROUP {n}: {fader}, ON, to {m}")) } else { sends(g).map(|a| format!("M473 SUB-GROUP {n}: {fader}, ON, {a}")) };
            let Some(w) = what else { continue };
            let ins = group_in(st, gi, any_solo);
            if ins.is_empty() {
                continue;
            }
            for f in ins {
                h = h.flow(f);
            }
            parts.push(w);
        }
    }
    // The INTERCOM talks into AUX n (COMS wbs-coms-aux<n>), before its M479.
    let mut talk = Vec::new();
    if bus == "aux" {
        for (k, m) in st["aux_masters"].as_array()?.iter().enumerate() {
            if on(&m["talk"]) {
                h = h.flow(format!("wbs-coms-aux{}", k + 1));
                talk.push(format!("INTERCOM talk into AUX {}", k + 1));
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
        return Some(h.step(format!("{out}: nothing assigned")).idle());
    }
    if !parts.is_empty() {
        h = h.step(parts.join("; "));
    }
    if !talk.is_empty() {
        h = h.step(talk.join("; "));
    }
    // An AUX master (M479) that is OFF: its AUX is silent on the transmitter, as the face shows.
    let off: Vec<String> = if bus == "aux" {
        st["aux_masters"].as_array()?.iter().enumerate().filter(|(_, m)| !on(&m["on"]) || m["level_db"].as_f64().unwrap_or(0.0) <= crate::AUXILIARY_RANGE[0]).map(|(k, _)| (k + 1).to_string()).collect()
    } else {
        Vec::new()
    };
    let off = if off.is_empty() { String::new() } else { format!(" (M479 AUX {} OFF)", off.join(", ")) };
    Some(h.step(format!("Summed onto {out}{}{off}", if solo { " (SOLO: the soloed strips only)" } else { "" })))
}

/// Tells if a JSON key is true. Why: the status keeps each switch as a JSON bool.
fn on(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

/// Gives the words of a fader or a group level: "fader OFF" at the bottom, else "fader −6.0 dB".
/// Why: each step of the path tells the level.
fn level(db: f64) -> String {
    if db <= crate::FADER_RANGE[0] { "fader OFF".to_string() } else { format!("fader {db:+.1} dB") }
}

/// Gives the masters that a strip or a group goes to ("MASTER 1 (L) and MASTER 2 (R)"), or None.
/// Why: the path of wbs-faders-master.
fn masters(c: &Value) -> Option<String> {
    let m: Vec<&str> = [("m1", "MASTER 1 (L)"), ("m2", "MASTER 2 (R)")].iter().filter(|(k, _)| on(&c[*k])).map(|(_, t)| *t).collect();
    (!m.is_empty()).then(|| m.join(" and "))
}

/// Gives the live AUX sends of a strip or a group ("AUX 2 −6.0 dB post fader"), or None. A send is live by the same
/// rule as the mix (`crate::send_live`): its ON key on and its level above off.
///
/// Why: the path of wbs-faders-aux names only the sends that the AUX bus hears (Faders.WBSps.ca#1).
fn sends(c: &Value) -> Option<String> {
    let a: Vec<String> = c["aux"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, a)| crate::send_live(on(&a["on"]), a["level_db"].as_f64().unwrap_or(crate::AUXILIARY_RANGE[0])))
        .map(|(k, a)| format!("AUX {} {:+.1} dB {}", k + 1, a["level_db"].as_f64().unwrap_or(0.0), if on(&a["pre"]) { "pre fader" } else { "post fader" }))
        .collect();
    (!a.is_empty()).then(|| a.join(", "))
}

/// Gives the flow that carries a strip after its inserts: the INSERT point return while a signal comes back through
/// the ROUTER, else the COMPRESSOR or EQ module, else its input.
///
/// Why: the path walks on from there (the hops of the modules give the rest).
fn strip_out(c: &Value) -> String {
    let k = (c["ch"].as_u64().unwrap_or(1) as usize).saturating_sub(1);
    let ins = [on(&c["filt"]), on(&c["comp"])];
    let back = on(&c["ins"]) && !c["ins_label"].as_str().unwrap_or("").is_empty();
    if back { crate::ins_ret_flow(k) } else { crate::after_inserts(k, c["flow"].as_str().unwrap_or(""), ins) }
}

/// Gives the flows that feed sub-group `gi` (0-based) after its inserts. Empty: nothing feeds it (no flow patched,
/// no strip with CH ON on its SUB).
///
/// - Its INSERT point return, or its COMPRESSOR or EQ module, while they are in (their hops give the rest).
/// - Else its own flow and each strip on its SUB (after their inserts).
///
/// `any_solo`: a strip is soloed. Then only the soloed strips reach the subs.
///
/// Why: the sub-groups are on the path of MASTER and AUX.
fn group_in(st: &Value, gi: usize, any_solo: bool) -> Vec<String> {
    let g = &st["groups"][gi];
    let own = g["flow"].as_str().filter(|f| !f.is_empty());
    let strips: Vec<&Value> = st["channels"]
        .as_array()
        .map(|v| v.iter().filter(|c| on(&c["on"]) && on(&c["subs"][gi]) && !c["flow"].as_str().unwrap_or("").is_empty() && (!any_solo || on(&c["solo"]))).collect())
        .unwrap_or_default();
    if own.is_none() && strips.is_empty() {
        return Vec::new();
    }
    if on(&g["ins"]) && !g["ins_label"].as_str().unwrap_or("").is_empty() {
        return vec![crate::group_ins_ret_flow(gi)];
    }
    if on(&g["comp"]) {
        return vec![crate::rack_out(&crate::group_insert_module(gi, 1))];
    }
    if on(&g["filt"]) {
        return vec![crate::rack_out(&crate::group_insert_module(gi, 0))];
    }
    own.map(str::to_string).into_iter().chain(strips.into_iter().map(strip_out)).collect()
}

/// Gives each parameter of the rack for the registry (wbs_plugin::params): each strip (faders/<n>/…), its AUX sends
/// (faders/<n>/aux/<k>/…), its SUB keys (faders/<n>/sub/<k>), the sub-groups (faders/group/<n>/…) and the AUX
/// masters (faders/aux/<k>/…).
///
/// Why: IS-07, IS-12, the API card and LOGIC read and set the rack through these parameters.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "faders";
    const A: &str = "/api/faders";
    let (f, x, s) = (crate::FADER_RANGE, crate::AUXILIARY_RANGE, crate::SENSITIVITY_RANGE);
    let mut v = Vec::new();
    for n in 1..=crate::STRIPS {
        let (i, p, l) = (n - 1, format!("faders/{n}"), format!("FADERS {n}"));
        let ch = |key: &str| format!(r#"{{"ch": {n}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), f[0], f[1], "dB", 0.1).read(A, format!("/channels/{i}/level_db")).write(A, ch("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · CH ON")).read(A, format!("/channels/{i}/on")).write(A, ch("on")).on_air());
        v.push(Param::boolean(M, format!("{p}/solo"), format!("{l} · SOLO")).read(A, format!("/channels/{i}/solo")).write(A, ch("solo")).on_air());
        v.push(Param::number(M, format!("{p}/pan"), format!("{l} · PAN"), -1.0, 1.0, "", 0.01).read(A, format!("/channels/{i}/pan")).write(A, ch("pan")));
        // (PICK is the height of the sound: its key is still "pull", its name from before the user changed it)
        v.push(Param::number(M, format!("{p}/push"), format!("{l} · PUSH"), -1.0, 1.0, "", 0.01).read(A, format!("/channels/{i}/push")).write(A, ch("push")));
        v.push(Param::number(M, format!("{p}/pick"), format!("{l} · PICK"), -1.0, 1.0, "", 0.01).read(A, format!("/channels/{i}/pull")).write(A, ch("pull")));
        v.push(Param::number(M, format!("{p}/sens"), format!("{l} · SENSITIVITY"), s[0], s[1], "dB", 0.1).read(A, format!("/channels/{i}/sens_db")).write(A, ch("sens_db")));
        v.push(Param::boolean(M, format!("{p}/filt"), format!("{l} · EQ INSERT")).read(A, format!("/channels/{i}/filt")).write(A, ch("filt")));
        v.push(Param::boolean(M, format!("{p}/comp"), format!("{l} · COMPRESSOR INSERT")).read(A, format!("/channels/{i}/comp")).write(A, ch("comp")));
        v.push(Param::boolean(M, format!("{p}/ins"), format!("{l} · INSERT")).read(A, format!("/channels/{i}/ins")).write(A, ch("ins")));
        v.push(Param::boolean(M, format!("{p}/m1"), format!("{l} · MASTER 1")).read(A, format!("/channels/{i}/m1")).write(A, ch("m1")).on_air());
        v.push(Param::boolean(M, format!("{p}/m2"), format!("{l} · MASTER 2")).read(A, format!("/channels/{i}/m2")).write(A, ch("m2")).on_air());
        v.push(Param::text(M, format!("{p}/input"), format!("{l} · INPUT")).read(A, format!("/channels/{i}/flow")).write(A, ch("flow")).on_air());
        for k in 1..=crate::SUBS {
            v.push(Param::boolean(M, format!("{p}/sub/{k}"), format!("{l} · SUB {k}")).read(A, format!("/channels/{i}/subs/{}", k - 1)).write(A, format!(r#"{{"ch": {n}, "subs": {{"{k}": $v}}}}"#)));
        }
        for k in 1..=4 {
            let aux = |key: &str| format!(r#"{{"ch": {n}, "aux": {k}, "{key}": $v}}"#);
            let (ap, al, ar) = (format!("{p}/aux/{k}"), format!("{l} · AUX {k}"), format!("/channels/{i}/aux/{}", k - 1));
            v.push(Param::number(M, format!("{ap}/level"), format!("{al} · LEVEL"), x[0], x[1], "dB", 0.1).read(A, format!("{ar}/level_db")).write(A, aux("level_db")));
            v.push(Param::boolean(M, format!("{ap}/on"), format!("{al} · ON")).read(A, format!("{ar}/on")).write(A, aux("on")));
            v.push(Param::boolean(M, format!("{ap}/pre"), format!("{al} · PRE")).read(A, format!("{ar}/pre")).write(A, aux("pre")));
        }
    }
    for n in 1..=crate::SUBS {
        let (i, p, l) = (n - 1, format!("faders/group/{n}"), format!("M473 SUB {n}"));
        let g = |key: &str| format!(r#"{{"group": {n}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), f[0], f[1], "dB", 0.1).read(A, format!("/groups/{i}/level_db")).write(A, g("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · ON")).read(A, format!("/groups/{i}/on")).write(A, g("on")).on_air());
        v.push(Param::boolean(M, format!("{p}/m1"), format!("{l} · MASTER 1")).read(A, format!("/groups/{i}/m1")).write(A, g("m1")).on_air());
        v.push(Param::boolean(M, format!("{p}/m2"), format!("{l} · MASTER 2")).read(A, format!("/groups/{i}/m2")).write(A, g("m2")).on_air());
        v.push(Param::boolean(M, format!("{p}/filt"), format!("{l} · EQ INSERT")).read(A, format!("/groups/{i}/filt")).write(A, g("filt")));
        v.push(Param::boolean(M, format!("{p}/comp"), format!("{l} · COMPRESSOR INSERT")).read(A, format!("/groups/{i}/comp")).write(A, g("comp")));
        v.push(Param::boolean(M, format!("{p}/ins"), format!("{l} · INSERT")).read(A, format!("/groups/{i}/ins")).write(A, g("ins")));
    }
    for k in 1..=4 {
        let (i, p, l) = (k - 1, format!("faders/aux/{k}"), format!("M479 AUX {k}"));
        let a = |key: &str| format!(r#"{{"aux_master": {k}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), x[0], x[1], "dB", 0.1).read(A, format!("/aux_masters/{i}/level_db")).write(A, a("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · ON")).read(A, format!("/aux_masters/{i}/on")).write(A, a("on")).on_air());
    }
    v
}

#[cfg(test)]
mod tests {
    /// Each parameter reads a value from the status, and each write body is valid JSON.
    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        let ps = super::params();
        for k in ["level", "push", "pick"] {
            assert!(ps.iter().any(|p| p.path == format!("faders/3/{k}")), "no parameter {k}");
        }
        for p in &ps {
            let (_, ptr) = p.get.as_ref().unwrap();
            assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            let probe = match &p.kind {
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            p.body(&probe).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    /// A status with CH 1 (flow "in-1", CH ON, on MASTER 1 and 2, SUB 3) and the rest empty; eight sub-groups ON on
    /// both masters with no flow; four AUX masters ON. Why: the path tests change it from here.
    fn rack() -> serde_json::Value {
        let aux = serde_json::json!(vec![serde_json::json!({"level_db": -60.0, "pre": false, "on": true}); 8]);
        let mut ch: Vec<serde_json::Value> = (1..=crate::STRIPS)
            .map(|n| serde_json::json!({"ch": n, "stereo": false, "flow": "", "on": true, "solo": false, "level_db": 0.0, "pan": 0.0, "m1": false, "m2": false, "subs": [false, false, false, false, false, false, false, false], "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": aux}))
            .collect();
        ch[0]["flow"] = "in-1".into();
        ch[0]["m1"] = true.into();
        ch[0]["m2"] = true.into();
        ch[0]["subs"][2] = true.into();
        let groups: Vec<serde_json::Value> = (1..=crate::GROUPS)
            .map(|n| serde_json::json!({"group": n, "flow": "", "on": true, "level_db": 0.0, "m1": true, "m2": true, "filt": false, "comp": false, "ins": false, "ins_label": "", "aux": aux}))
            .collect();
        serde_json::json!({"channels": ch, "groups": groups, "aux_masters": vec![serde_json::json!({"level_db": 0.0, "on": true, "talk": false}); 8]})
    }

    /// Gives the words of all the steps of a hop. Why: the tests look for names in them.
    fn words(h: &wbs_plugin::path::Hop) -> String {
        h.steps.join(" | ")
    }

    /// An AUX send with its ON key off is not on the path of wbs-faders-aux; with ON it is (Faders.WBSps.ca#1).
    #[test]
    fn an_aux_send_that_is_off_is_not_on_the_path() {
        let mut st = rack();
        st["channels"][0]["aux"][1] = serde_json::json!({"level_db": -6.0, "pre": false, "on": false});
        let h = super::hop_in(&st, "wbs-faders-aux").unwrap();
        assert!(!words(&h).contains("CH 1"), "{}", words(&h));
        assert!(h.inputs.is_empty(), "{:?}", h.inputs);
        st["channels"][0]["aux"][1]["on"] = true.into();
        let h = super::hop_in(&st, "wbs-faders-aux").unwrap();
        assert!(words(&h).contains("M470F CH 1: fader +0.0 dB, CH ON, AUX 2 -6.0 dB post fader"), "{}", words(&h));
    }

    /// A sub-group fed by a strip on its SUB is on the path of wbs-faders-master, with the strip's flow as its input;
    /// a group with nothing feeding it is not.
    #[test]
    fn a_sub_group_is_on_the_master_path() {
        let st = rack();
        let h = super::hop_in(&st, "wbs-faders-master").unwrap();
        let w = words(&h);
        assert!(w.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, to MASTER 1 (L) and MASTER 2 (R)"), "{w}");
        assert!(!w.contains("SUB-GROUP 1:") && !w.contains("SUB-GROUP 4:"), "empty groups are not listed: {w}");
        assert_eq!(h.inputs.iter().filter(|i| **i == wbs_plugin::path::Input::Flow("in-1".into())).count(), 2, "CH 1 direct and through SUB 3");
        // With its EQ in, the group comes back from its M462B.
        let mut st = rack();
        st["groups"][2]["filt"] = true.into();
        let h = super::hop_in(&st, "wbs-faders-master").unwrap();
        assert!(h.inputs.contains(&wbs_plugin::path::Input::Flow(crate::rack_out(&crate::group_insert_module(2, 0)))));
    }

    /// A live group AUX send and the INTERCOM talk are on the path of wbs-faders-aux; an AUX master that is OFF shows.
    #[test]
    fn group_sends_and_talk_are_on_the_aux_path() {
        let mut st = rack();
        st["groups"][2]["aux"][0] = serde_json::json!({"level_db": -3.0, "pre": true, "on": true});
        st["aux_masters"][1]["talk"] = true.into();
        st["aux_masters"][3]["on"] = false.into();
        let h = super::hop_in(&st, "wbs-faders-aux").unwrap();
        let w = words(&h);
        assert!(w.contains("M473 SUB-GROUP 3: fader +0.0 dB, ON, AUX 1 -3.0 dB pre fader"), "{w}");
        assert!(w.contains("INTERCOM talk into AUX 2"), "{w}");
        assert!(w.contains("(M479 AUX 4 OFF)"), "{w}");
        assert!(h.inputs.contains(&wbs_plugin::path::Input::Flow("wbs-coms-aux2".into())));
        // The group send with its ON key off: gone.
        st["groups"][2]["aux"][0]["on"] = false.into();
        assert!(!words(&super::hop_in(&st, "wbs-faders-aux").unwrap()).contains("SUB-GROUP"));
    }

    /// The SDP follows the buses (user, 2026-12-19: "a mix and a sub and a sub group should update the sdp and the
    /// signalling as things are added and taken from the busses"): a strip put on the MIX, on a SUB, or through a
    /// SUB-GROUP is on that bus's path at once, and gone again when taken off. The AES67 transmitter of the bus reads
    /// this path each 3 s and announces a new SDP version when it changes (apps/aes67 info.rs), so the path is the
    /// signalling.
    #[test]
    fn the_buses_follow_what_is_added_and_taken() {
        use wbs_plugin::path::Input;
        let has = |st: &serde_json::Value, bus: &str| {
            let h = super::hop_in(st, bus).unwrap();
            (h.inputs.contains(&Input::Flow("in-2".into())), words(&h))
        };
        let mut st = rack();
        st["channels"][1]["flow"] = "in-2".into();
        for bus in ["wbs-faders-master", "wbs-faders-sub"] {
            assert!(!has(&st, bus).0, "CH 2 on no bus yet: not on {bus}");
        }
        // the MIX: CH 2 added to MASTER 1, then taken off
        st["channels"][1]["m1"] = true.into();
        let (on, w) = has(&st, "wbs-faders-master");
        assert!(on && w.contains("M470F CH 2"), "added to the mix: {w}");
        st["channels"][1]["m1"] = false.into();
        let (on, w) = has(&st, "wbs-faders-master");
        assert!(!on && !w.contains("M470F CH 2"), "taken from the mix: {w}");
        // a SUB: CH 2 added to SUB 5, then taken off
        st["channels"][1]["subs"][4] = true.into();
        let (on, w) = has(&st, "wbs-faders-sub");
        assert!(on && w.contains("CH 2"), "added to SUB 5: {w}");
        // … and so through SUB-GROUP 5 onto the mix
        let (on, w) = has(&st, "wbs-faders-master");
        assert!(on && w.contains("M473 SUB-GROUP 5"), "SUB-GROUP 5 carries CH 2 to the mix: {w}");
        st["channels"][1]["subs"][4] = false.into();
        let (on, w) = has(&st, "wbs-faders-sub");
        assert!(!on && !w.contains("CH 2"), "taken from SUB 5: {w}");
        let (on, w) = has(&st, "wbs-faders-master");
        assert!(!on && !w.contains("SUB-GROUP 5:"), "SUB-GROUP 5 empty again, off the mix path: {w}");
        // a strip switched off leaves every bus
        st["channels"][0]["on"] = false.into();
        let h = super::hop_in(&st, "wbs-faders-master").unwrap();
        assert!(!h.inputs.contains(&Input::Flow("in-1".into())), "CH 1 off: {}", words(&h));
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
        let a = wbs_plugin::shape::app_of("wbs-faders-master").unwrap();
        assert_eq!((a.name, a.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-master");
        let a = wbs_plugin::shape::app_of("wbs-faders-filt-3").unwrap();
        assert_eq!((a.name, a.domain.name()), ("FADERS", "CONSOLE"), "wbs-faders-filt-3");
        let a = wbs_plugin::shape::app_of("wbs-faders-s3").unwrap();
        assert_eq!((a.name, a.domain.name()), ("SUB", "SUMMING"), "wbs-faders-s3");
        let a = wbs_plugin::shape::app_of("wbs-faders-sub").unwrap();
        assert_eq!((a.name, a.domain.name()), ("SUB", "SUMMING"), "wbs-faders-sub");
        let a = wbs_plugin::shape::app_of("wbs-faders-a2").unwrap();
        assert_eq!((a.name, a.domain.name()), ("AUX", "SUMMING"), "wbs-faders-a2");
    }
}
