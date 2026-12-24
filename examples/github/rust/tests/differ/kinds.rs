// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The differences found, by kind, and how they compare with the known
//! ones of ../differences.txt.

use crate::leaves::leaves;
use crate::support::case::Case;
use crate::support::run::Miss;
use std::collections::{BTreeMap, BTreeSet};

/// One difference between Go and Rust on a case.
pub struct Found {
    /// The method as Service/Method.
    pub method: String,
    pub case: String,
    /// What it is about: path, query, body, requests, code or reply.
    pub what: &'static str,
    /// Where: a place in the reply, a parameter or a part of the path.
    pub at: String,
    pub go: String,
    pub rust: String,
}

impl Found {
    /// The kind, as ../differences.txt names it: what it is about, and the
    /// field of the reply, the parameter or the two codes.
    pub fn kind(&self) -> String {
        match self.what {
            "reply" => {
                let field = self.at.rsplit('.').next().unwrap_or_default();
                format!("reply {}", field.split('[').next().unwrap_or_default())
            }
            "query" => format!("query {}", self.at),
            "code" => format!("code {} {}", self.go, self.rust),
            what => what.to_owned(),
        }
    }
}

/// The differences of one miss: one for each value of a reply, parameter
/// of a query or part of a path that is not the same.
pub fn of(c: &Case, m: &Miss) -> Vec<Found> {
    let method = c.method.rsplit('.').next().unwrap_or_default().to_owned();
    let pairs: Vec<(String, String, String)> = match m.what {
        "reply" => {
            let go = serde_json::from_str(&m.want).unwrap_or_default();
            let rust = serde_json::from_str(&m.got).unwrap_or_default();
            leaves(&go, &rust)
                .into_iter()
                .map(|l| (l.at, l.go, l.rust))
                .collect()
        }
        "query" => parts(&m.want, &m.got, '&'),
        "path" => parts(&m.want, &m.got, '/'),
        "code" => {
            let (rust, message) = m.got.split_once(' ').unwrap_or((&m.got, ""));
            vec![(message.to_owned(), m.want.clone(), rust.to_owned())]
        }
        _ => vec![(String::new(), m.want.clone(), m.got.clone())],
    };
    let found = |(at, go, rust)| Found {
        method: method.clone(),
        case: c.name.clone(),
        what: m.what,
        at,
        go,
        rust,
    };
    pairs.into_iter().map(found).collect()
}

/// The parts of a query or a path that differ: a parameter by its name, a
/// part of the path by its place.
fn parts(go: &str, rust: &str, by: char) -> Vec<(String, String, String)> {
    let split = |s: &str| -> BTreeMap<String, String> {
        let parts = s.split(by).enumerate();
        parts
            .map(|(i, p)| match p.split_once('=') {
                Some((name, _)) if by == '&' => (name.to_owned(), p.to_owned()),
                _ => (format!("part {i}"), p.to_owned()),
            })
            .collect()
    };
    let (g, r) = (split(go), split(rust));
    let names: BTreeSet<&String> = g.keys().chain(r.keys()).collect();
    let show = |v: Option<&String>| v.cloned().unwrap_or_else(|| "absent".into());
    names
        .into_iter()
        .filter(|n| g.get(*n) != r.get(*n))
        .map(|n| (n.clone(), show(g.get(n)), show(r.get(n))))
        .collect()
}

/// The differences by kind, each with its methods and one example.
pub fn summary(found: &[&Found]) -> String {
    let mut kinds: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    for f in found {
        kinds.entry(f.kind()).or_default().push(f);
    }
    let mut out = String::new();
    for (kind, all) in &kinds {
        let methods: BTreeSet<&str> = all.iter().map(|f| f.method.as_str()).collect();
        let e = all[0];
        out += &format!(
            "{kind}: {} methods, {} places\n  for example {} at {}\n    go   {}\n    rust {}\n  methods: {}\n",
            methods.len(),
            all.len(),
            e.case,
            e.at,
            e.go,
            e.rust,
            methods.into_iter().collect::<Vec<_>>().join(" ")
        );
    }
    out
}

/// Compares what was found with the known differences, a line for each
/// kind: the kind, why, and its methods, split by " | ". Empty when every
/// difference is known and every known one was found.
pub fn compare(found: &[Found], known: &str) -> String {
    let mut listed = BTreeSet::new();
    for line in known
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split(" | ").collect();
        let (kind, methods) = (cells[0], cells.last().copied().unwrap_or_default());
        listed.extend(methods.split(' ').map(|m| (kind.to_owned(), m.to_owned())));
    }
    let new: Vec<&Found> = found
        .iter()
        .filter(|f| !listed.contains(&(f.kind(), f.method.clone())))
        .collect();
    let seen: BTreeSet<(String, String)> =
        found.iter().map(|f| (f.kind(), f.method.clone())).collect();
    let gone: Vec<String> = listed
        .difference(&seen)
        .map(|(kind, method)| format!("  {kind}: {method}"))
        .collect();
    let mut out = String::new();
    if !new.is_empty() {
        out += "Go and Rust differ, and ../differences.txt does not list it:\n";
        out += &summary(&new);
    }
    if !gone.is_empty() {
        out += "../differences.txt lists these, and Go and Rust no longer differ:\n";
        out += &gone.join("\n");
    }
    out
}
