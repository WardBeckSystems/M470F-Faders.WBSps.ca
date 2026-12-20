// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed POST /api/faders body and its parse (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the face (web/faders.ts `set`) sends these bodies. Their JSON Schema (`schema/faders-post.schema.json`, written
//! by the test `post_schema_is_current`) gives the face its TypeScript types (XTM tools/gen-types.mjs →
//! web/api-types.ts), so a key renamed here fails `npx tsc --noEmit` in the XTM.
//!
//! `parse` reads a body as loosely as `post` read it before: a switch takes any value (`wbs_pyshim::truthy`: the
//! parameters of IS-07, IS-12 and LOGIC send 1 / 0 and "on"), a number is clamped to its range, and `subs` is
//! `[bool ×8]` or `{"n": bool}`. The schema gives the strict form that the face sends. The test
//! `typed_bodies_parse_back` sends each typed body through `parse`, so a key of the schema that `parse` does not read
//! fails it.
//!
//! The names of the structs are the names of the TypeScript types.

use crate::{own_out, AUXILIARY_RANGE, FADER_RANGE, GROUP_CONTROL_AMPLIFIERS, GROUPS, INSERTS, SENSITIVITY_RANGE, STRIPS, SUBS};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The SUB assigns of a strip in a POST. Why: the face sends all eight; the parameter registry sets one at a time.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum SubsSet {
    /// SUB 1 … 8 (more are ignored).
    All(Vec<bool>),
    /// SUB n only: {"n": bool}, n 1 … 8.
    Some(BTreeMap<String, bool>),
}

/// A change to one M470F strip: `ch` and the keys that change. Why: the M470F keys, knobs and fader send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ChSet {
    /// The channel number, 1 … 128.
    pub ch: usize,
    /// The MXL flow of the channel ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// The fader, dB (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    /// PAN: −1 left … +1 right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pan: Option<f64>,
    /// PUSH, the depth: −1 closer … +1 away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push: Option<f64>,
    /// PICK, the height (the key is still `pull`): −1 down … +1 up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull: Option<f64>,
    /// The SENSITIVITY trim, dB (−20 … +20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sens_db: Option<f64>,
    /// The EQ insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filt: Option<bool>,
    /// The COMPRESSOR insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comp: Option<bool>,
    /// The INSERT point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ins: Option<bool>,
    /// CH ON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// SOLO in place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solo: Option<bool>,
    /// The assign to MASTER 1 (left).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m1: Option<bool>,
    /// The assign to MASTER 2 (right).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m2: Option<bool>,
    /// The SUB assigns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subs: Option<SubsSet>,
    /// The GCA of the strip: 1 … 8, 0 for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gca: Option<usize>,
}

/// A change to one AUX send of a strip: `ch`, `aux` and the keys that change. Why: the M470A of the strip sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ChAuxSet {
    /// The channel number, 1 … 128.
    pub ch: usize,
    /// AUX 1 … 8.
    pub aux: usize,
    /// The send level, dB (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    /// PRE: before the fader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre: Option<bool>,
    /// The ON key of the send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// A change to one M473 sub-group: `group` and the keys that change. Why: the SUMMING tab sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct GroupSet {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// The flow added beside the SUB bus ("" for none). It cannot be an output of the rack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// The LEVEL, dB (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m1: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m2: Option<bool>,
    /// The EQ insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filt: Option<bool>,
    /// The COMPRESSOR insert in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comp: Option<bool>,
    /// The INSERT point in or out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ins: Option<bool>,
}

/// A change to one AUX send of a sub-group: `group`, `aux` and the keys that change. Why: the M473 AUX keys send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct GroupAuxSet {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// AUX 1 … 8.
    pub aux: usize,
    /// The send level, dB (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    /// PRE: before the fader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre: Option<bool>,
    /// The ON key of the send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// A change to one AUX master (M479): `aux_master` 1 … 8 and the keys that change. Why: the M479 face sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct AuxMasterSet {
    /// AUX 1 … 8.
    pub aux_master: usize,
    /// The level, dB (−60 = OFF … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// A change to one GCA master (M470G): `gca` 1 … 8 and the keys that change. Why: the GCA rack sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct GcaSet {
    /// GCA 1 … 8.
    pub gca: usize,
    /// The level, dB (−80 = OFF … +15; 0 = unity, the −15 mark).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
}

/// The POST /api/faders body: one strip, one send of a strip, one sub-group, one send of a sub-group or one AUX
/// master. Why: `post` applies exactly one of them; `group` wins over `aux_master`, and that over `ch`.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone)]
#[serde(untagged)]
pub enum FadersPost {
    Ch(ChSet),
    ChAux(ChAuxSet),
    Group(GroupSet),
    GroupAux(GroupAuxSet),
    AuxMaster(AuxMasterSet),
    Gca(GcaSet),
}

/// Reads the number `k` from a POST body and clamps it to `r`. Gives None when the key is not there.
///
/// Why: each number of a POST has a range, and a value that is not a number is an error.
fn num(d: &Map<String, Value>, k: &str, r: [f64; 2]) -> Result<Option<f64>, String> {
    match d.get(k) {
        None => Ok(None),
        Some(v) => v.as_f64().map(|x| Some(x.clamp(r[0], r[1]))).ok_or_else(|| format!("{k} must be a number ({} … {})", r[0], r[1])),
    }
}

/// Reads the switch `k` from a POST body. Why: a switch takes any value (truthy), as the parameters send it.
fn switch(d: &Map<String, Value>, k: &str) -> Option<bool> {
    d.get(k).map(wbs_pyshim::truthy)
}

/// Reads a number 1 … `max` at key `k`, as an error `msg` when it is not. Why: ch, group, aux and aux_master.
fn index(d: &Map<String, Value>, k: &str, max: usize, msg: &str) -> Result<usize, String> {
    d.get(k).and_then(Value::as_u64).filter(|n| (1..=max as u64).contains(n)).map(|n| n as usize).ok_or_else(|| msg.to_string())
}

/// Reads the flow of a strip or a sub-group (`what`: "channel n" / "sub-group n" in the error). Why: a strip or a
/// sub-group must not take an output of the rack (a loop).
fn flow(d: &Map<String, Value>, what: &str, own: &str) -> Result<Option<String>, String> {
    match d.get("flow") {
        None => Ok(None),
        Some(v) => {
            let v = v.as_str().ok_or("flow must be a flow id or \"\"")?.trim().to_string();
            if own_out(&v) {
                return Err(format!("{what} cannot take the bucket's {own} {v}"));
            }
            Ok(Some(v))
        }
    }
}

/// Reads the keys of an AUX send: level_db, pre, on. Why: a strip and a sub-group have the same sends.
fn aux_set(d: &Map<String, Value>) -> Result<(Option<f64>, Option<bool>, Option<bool>), String> {
    Ok((num(d, "level_db", AUXILIARY_RANGE)?, switch(d, "pre"), switch(d, "on")))
}

/// Reads a POST /api/faders body into its typed form, with the errors that `post` gives.
///
/// Why: `post` applies the typed form only, so each key that it reads is a key of the schema (see the module doc).
pub fn parse(d: &Map<String, Value>) -> Result<FadersPost, String> {
    if d.contains_key("group") {
        let group = index(d, "group", GROUPS, "group must be 1 … 8")?;
        let flow = flow(d, &format!("sub-group {group}"), "own master or aux")?;
        if d.contains_key("aux") {
            let aux = index(d, "aux", crate::AUXILIARIES, "aux must be 1 … 8")?;
            let (level_db, pre, on) = aux_set(d)?;
            return Ok(FadersPost::GroupAux(GroupAuxSet { group, aux, level_db, pre, on }));
        }
        return Ok(FadersPost::Group(GroupSet {
            group,
            flow,
            level_db: num(d, "level_db", FADER_RANGE)?,
            on: switch(d, "on"),
            m1: switch(d, "m1"),
            m2: switch(d, "m2"),
            filt: switch(d, INSERTS[0]),
            comp: switch(d, INSERTS[1]),
            ins: switch(d, "ins"),
        }));
    }
    if d.contains_key("aux_master") {
        let aux_master = index(d, "aux_master", crate::AUXILIARIES, "aux_master must be 1 … 8")?;
        return Ok(FadersPost::AuxMaster(AuxMasterSet { aux_master, level_db: num(d, "level_db", AUXILIARY_RANGE)?, on: switch(d, "on") }));
    }
    // a GCA master: `gca` without `ch` (with `ch`, `gca` puts the strip on a GCA)
    if d.contains_key("gca") && !d.contains_key("ch") {
        let gca = index(d, "gca", GROUP_CONTROL_AMPLIFIERS, "gca must be 1 … 8")?;
        return Ok(FadersPost::Gca(GcaSet { gca, level_db: num(d, "level_db", FADER_RANGE)?, on: switch(d, "on") }));
    }
    let ch = index(d, "ch", STRIPS, &format!("ch must be 1 … {STRIPS}"))?;
    let flow = flow(d, &format!("channel {ch}"), "own output")?;
    if d.contains_key("aux") {
        let aux = index(d, "aux", crate::AUXILIARIES, "aux must be 1 … 8")?;
        let (level_db, pre, on) = aux_set(d)?;
        return Ok(FadersPost::ChAux(ChAuxSet { ch, aux, level_db, pre, on }));
    }
    let (level_db, pan, push, pull, sens_db) = (num(d, "level_db", FADER_RANGE)?, num(d, "pan", [-1.0, 1.0])?, num(d, "push", [-1.0, 1.0])?, num(d, "pull", [-1.0, 1.0])?, num(d, "sens_db", SENSITIVITY_RANGE)?);
    let subs = match d.get("subs") {
        None => None,
        Some(v) => Some(if let Some(o) = v.as_object() {
            let mut m = BTreeMap::new();
            for (n, b) in o {
                n.parse::<usize>().ok().filter(|n| (1..=SUBS).contains(n)).ok_or("subs {n: bool}: n is 1 … 8")?;
                m.insert(n.clone(), wbs_pyshim::truthy(b));
            }
            SubsSet::Some(m)
        } else {
            SubsSet::All(v.as_array().ok_or("subs must be [bool ×8] or {n: bool}")?.iter().map(wbs_pyshim::truthy).collect())
        }),
    };
    Ok(FadersPost::Ch(ChSet {
        ch,
        flow,
        level_db,
        pan,
        push,
        pull,
        sens_db,
        filt: switch(d, INSERTS[0]),
        comp: switch(d, INSERTS[1]),
        ins: switch(d, "ins"),
        on: switch(d, "on"),
        solo: switch(d, "solo"),
        m1: switch(d, "m1"),
        m2: switch(d, "m2"),
        subs,
        gca: match d.get("gca") {
            None => None,
            Some(v) => Some(v.as_u64().map(|x| x as usize).filter(|x| *x <= GROUP_CONTROL_AMPLIFIERS).ok_or("gca must be 0 … 8")?),
        },
    }))
}

impl SubsSet {
    /// Gives the SUB assigns `cur` with this change. Why: `{"n": bool}` changes one, the list changes the first eight.
    pub fn applied(&self, mut cur: [bool; SUBS]) -> [bool; SUBS] {
        match self {
            SubsSet::All(a) => a.iter().take(SUBS).enumerate().for_each(|(i, b)| cur[i] = *b),
            // `parse` checked each n.
            SubsSet::Some(m) => m.iter().filter_map(|(n, b)| n.parse::<usize>().ok().map(|n| (n, b))).for_each(|(n, b)| cur[n - 1] = *b),
        }
        cur
    }
}

