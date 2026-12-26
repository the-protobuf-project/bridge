// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders, for each proto package, the function that adds the bridge of
//! every service of the package to a server. An API with a service for each
//! resource has hundreds, and nobody should list them by hand.

use crate::goscope::{Scope, Target};
use crate::model::{Model, Service};
use crate::pair::short;
use crate::render::{Piece, done};
use crate::rsnames::module;
use crate::rsrender::piece;
use askama::Template;
use kiln_abi::naming::snake;
use std::collections::BTreeMap;

type Res<T> = Result<T, String>;

/// How many services one Rust function adds: rustfmt, which the build runs
/// over the files, may give each as many as five lines.
const PART: usize = 30;

#[derive(Template)]
#[template(path = "go/register.tpl", escape = "none")]
struct GoT<'a> {
    pb: &'a str,
    services: Vec<&'a str>,
}

#[derive(Template)]
#[template(path = "rust/register.tpl", escape = "none")]
struct RustT<'a> {
    package: &'a str,
    name: String,
    /// The function this is a part of, or nothing when this is the function.
    whole: &'a str,
    sdk: &'a str,
    /// tonic's server of each service, and the bridge that answers it.
    servers: Vec<(String, String)>,
    /// The parts this function calls after its own services.
    parts: Vec<String>,
}

/// The services of each package, by name, and the first of their files.
fn packages<'a>(
    m: &'a Model,
    key: impl Fn(&'a Service) -> Res<String>,
) -> Res<BTreeMap<String, (&'a str, Vec<&'a str>)>> {
    let mut out: BTreeMap<String, (&str, Vec<&str>)> = BTreeMap::new();
    for s in &m.services {
        let entry = out.entry(key(s)?).or_insert((&s.file, Vec::new()));
        entry.0 = entry.0.min(&s.file);
        entry.1.push(short(&s.name));
    }
    for entry in out.values_mut() {
        entry.1.sort_unstable();
    }
    Ok(out)
}

/// Go's Register of each bridge package, as (proto file, job, piece).
pub fn go(m: &Model, target: &Target) -> Res<Vec<(String, &'static str, Piece)>> {
    let mut out = Vec::new();
    let by = packages(m, |s| Ok(target.types.bridge(&s.file)?.path))?;
    for (file, services) in by.into_values() {
        let mut scope = Scope::new(target, file);
        scope.sdk_type("");
        scope.import("google.golang.org/grpc", "");
        let pb = target.types.package(file)?;
        scope.import(&pb.path, "");
        let t = GoT {
            pb: &pb.name,
            services,
        };
        out.push((file.to_owned(), "register", done(t, scope)?));
    }
    Ok(out)
}

/// Rust's register function of each proto package, in parts, with the first
/// file of the package.
pub fn rust<'a>(m: &'a Model, target: &crate::rsrender::Target) -> Res<Vec<(&'a str, Vec<Piece>)>> {
    let mut out = Vec::new();
    let by = packages(m, |s| Ok(target.types.proto_package(&s.file).to_owned()))?;
    for (package, (file, services)) in &by {
        let root = module(target.proto, package);
        let whole = format!("register_{}", snake(&package.replace('.', "_")));
        let chunks: Vec<&[&str]> = services.chunks(PART).collect();
        let mut pieces = Vec::new();
        for (i, chunk) in chunks.iter().enumerate() {
            let servers = chunk.iter().map(|name| {
                (
                    format!("{root}::{}_server::{name}Server", snake(name)),
                    format!("{name}Bridge"),
                )
            });
            pieces.push(piece(RustT {
                package,
                name: match i {
                    0 => whole.clone(),
                    _ => format!("{whole}_{}", i + 1),
                },
                whole: if i == 0 { "" } else { &whole },
                sdk: target.sdk,
                servers: servers.collect(),
                parts: match i {
                    0 => (2..=chunks.len()).map(|n| format!("{whole}_{n}")).collect(),
                    _ => Vec::new(),
                },
            })?);
        }
        out.push((*file, pieces));
    }
    Ok(out)
}
