// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders bridgex, the Go package that every bridge of a run shares: one
//! file for each job, and the dates only when the protos have a date.

use crate::gotype::GoTypes;
use crate::render::Piece;
use askama::Template;

type Res<T> = Result<T, String>;

#[derive(Template)]
#[template(path = "go/helpers.tpl", escape = "none")]
struct HelpersT {}

#[derive(Template)]
#[template(path = "go/values.tpl", escape = "none")]
struct ValuesT {}

#[derive(Template)]
#[template(path = "go/dates.tpl", escape = "none")]
struct DatesT {
    date: String,
}

const STATUS: [&str; 2] = [
    "google.golang.org/grpc/codes",
    "google.golang.org/grpc/status",
];

fn piece<T: Template>(t: T, std: &[&str], other: &[&str]) -> Res<Piece> {
    let imports = std.iter().chain(other).chain(&STATUS);
    Ok((
        t.render().map_err(|e| e.to_string())?,
        imports.map(|p| ((*p).to_owned(), String::new())).collect(),
    ))
}

/// The files of bridgex, as (job, piece): what a call needs, what a value
/// needs, and what a date needs.
pub fn all(types: &GoTypes) -> Res<Vec<(&'static str, Piece)>> {
    let calls = [
        "context", "errors", "net/http", "net/url", "slices", "sort", "strings", "time",
    ];
    let values = ["encoding", "strconv", "strings", "time", "unicode/utf8"];
    let mut out = vec![
        ("helpers", piece(HelpersT {}, &calls, &[])?),
        ("values", piece(ValuesT {}, &values, &[])?),
    ];
    if let Ok((file, name)) = types.ident("google.type.Date") {
        let pkg = types.package(file)?;
        let t = DatesT {
            date: format!("{}.{name}", pkg.name),
        };
        let mut dates = piece(t, &["time"], &[&pkg.path])?;
        dates.1.retain(|(path, _)| !STATUS.contains(&path.as_str()));
        out.push(("dates", dates));
    }
    Ok(out)
}
