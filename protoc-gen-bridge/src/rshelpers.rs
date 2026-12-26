// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders bridgex, the Rust module that every bridge of a run shares: one
//! file that mounts one for each job, and the dates only when the protos
//! have a date.

use crate::rsfiles::render;
use crate::rsnames::pb_path;
use crate::rsrender::Target;
use askama::Template;

type Res<T> = Result<T, String>;

#[derive(Template)]
#[template(path = "rust/helpers.tpl", escape = "none")]
struct HelpersT<'a> {
    header: &'a str,
    sdk: &'a str,
    /// The other files of the module: the path and the name of each.
    parts: Vec<(&'static str, &'static str)>,
}

#[derive(Template)]
#[template(path = "rust/values.tpl", escape = "none")]
struct ValuesT<'a> {
    header: &'a str,
}

#[derive(Template)]
#[template(path = "rust/dates.tpl", escape = "none")]
struct DatesT<'a> {
    header: &'a str,
    date: String,
}

/// The files of bridgex, as (name, content).
pub fn files(target: &Target, header: &str) -> Res<Vec<(String, String)>> {
    let mut parts = vec![("bridgex.values.rs", "values")];
    let mut out = vec![(parts[0].0.to_owned(), render(ValuesT { header })?)];
    if let Ok(date) = pb_path(target.types, target.proto, "google.type.Date") {
        parts.insert(0, ("bridgex.dates.rs", "dates"));
        out.push((parts[0].0.to_owned(), render(DatesT { header, date })?));
    }
    let helpers = HelpersT {
        header,
        sdk: target.sdk,
        parts,
    };
    out.push(("bridgex.rs".to_owned(), render(helpers)?));
    Ok(out)
}
