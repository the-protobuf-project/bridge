// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Lays the Rust pieces out in files: one root module, the shared helpers,
//! and the pieces of each proto file by job, split so that none is long.

use crate::model::Model;
use crate::render::Piece;
use crate::rsmethod::method;
use crate::rsrender::Target;
use crate::rsserve::func;
use askama::Template;
use kiln_abi::naming::snake;
use std::collections::BTreeMap;

type Res<T> = Result<T, String>;

/// How many lines of pieces go in one file. rustfmt, which the build runs
/// over the files, breaks long lines, so this leaves it room under the limit.
const BUDGET: usize = 60;

/// How many files one list of files names.
const INDEX: usize = 55;

#[derive(Template)]
#[template(path = "rust/file.tpl", escape = "none")]
struct FileT<'a> {
    header: &'a str,
    bodies: Vec<String>,
}

#[derive(Template)]
#[template(path = "rust/root.tpl", escape = "none")]
struct RootT<'a> {
    header: &'a str,
    /// bridge.rs itself, and not a part of its list.
    top: bool,
    modules: Vec<(String, String)>,
}

#[derive(Template)]
#[template(path = "rust/helpers.tpl", escape = "none")]
struct HelpersT<'a> {
    header: &'a str,
    sdk: &'a str,
}

/// Every file of a Rust run, as (name, content). head gives the header of a
/// file generated from one proto file.
pub fn files(
    m: &Model,
    target: &Target,
    head: &dyn Fn(&str) -> String,
) -> Res<Vec<(String, String)>> {
    let mut jobs: BTreeMap<(&str, &str), Vec<Piece>> = BTreeMap::new();
    for s in &m.services {
        let (service, parts, handlers) = target.service(s)?;
        jobs.entry((&s.file, "service")).or_default().push(service);
        if !parts.is_empty() {
            jobs.entry((&s.file, "parts")).or_default().extend(parts);
        }
        if !handlers.is_empty() {
            jobs.entry((&s.file, "handlers"))
                .or_default()
                .extend(handlers);
        }
        for op in &s.ops {
            let name = func(crate::pair::short(&s.name), op);
            if let Some(piece) = method(target, name, op)? {
                jobs.entry((&s.file, "methods")).or_default().push(piece);
            }
        }
    }
    for (file, pieces) in crate::register::rust(m, target)? {
        jobs.entry((file, "register")).or_default().extend(pieces);
    }
    for c in m.converters.iter().filter(|c| c.from || c.to) {
        jobs.entry((&c.file, "convert"))
            .or_default()
            .push(target.converter(c)?);
    }
    for e in &m.enums {
        jobs.entry((&e.file, "enums"))
            .or_default()
            .push(target.enumeration(e)?);
    }
    let Some(first) = jobs.keys().next().map(|k| k.0) else {
        return Ok(Vec::new());
    };
    let root = head(first);
    let (mut out, mut modules) = (Vec::new(), Vec::new());
    for ((file, job), pieces) in &jobs {
        let base = file.trim_end_matches(".proto");
        let groups = split(pieces);
        for (i, group) in groups.iter().enumerate() {
            let n = if groups.len() > 1 {
                (i + 1).to_string()
            } else {
                String::new()
            };
            // The register job is of the whole package, and named for no file.
            let dir = base.rsplit_once('/').map_or("", |(d, _)| d);
            let (path, name) = match *job {
                "register" => (
                    format!("{dir}/bridge.register{n}.rs"),
                    format!("{dir}_register{n}"),
                ),
                _ => (
                    format!("{base}.bridge.{job}{n}.rs"),
                    format!("{base}_{job}{n}"),
                ),
            };
            let path = path.trim_start_matches('/').to_owned();
            let t = FileT {
                header: &head(file),
                bodies: group.clone(),
            };
            out.push((path.clone(), render(t)?));
            modules.push((path, snake(&name.replace(['/', '.', '-'], "_"))));
        }
    }
    modules.sort_by(|a, b| a.1.cmp(&b.1));
    // A long list of files is split over index files, which bridge.rs lists.
    if modules.len() > INDEX {
        let mut indexes = Vec::new();
        for (i, chunk) in modules.chunks(INDEX).enumerate() {
            let path = format!("bridge.index{}.rs", i + 1);
            let t = RootT {
                header: &root,
                top: false,
                modules: chunk.to_vec(),
            };
            out.push((path.clone(), render(t)?));
            indexes.push((path, format!("index{}", i + 1)));
        }
        modules = indexes;
    }
    out.push((
        "bridgex.rs".to_owned(),
        render(HelpersT {
            header: &root,
            sdk: target.sdk,
        })?,
    ));
    out.push((
        "bridge.rs".to_owned(),
        render(RootT {
            header: &root,
            top: true,
            modules,
        })?,
    ));
    for (name, content) in &out {
        let n = content.lines().count();
        if n > crate::pack::MAX_LINES {
            return Err(format!(
                "{name} would have {n} lines; one piece of it is too long to split"
            ));
        }
    }
    Ok(out)
}

fn render<T: Template>(t: T) -> Res<String> {
    Ok(t.render().map_err(|e| e.to_string())?.trim_end().to_owned() + "\n")
}

/// Groups the pieces so that each group fits the budget.
fn split(pieces: &[Piece]) -> Vec<Vec<String>> {
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut lines = BUDGET;
    for (text, _) in pieces {
        let n = text.lines().count();
        if lines + n > BUDGET {
            groups.push(Vec::new());
            lines = 0;
        }
        lines += n;
        if let Some(group) = groups.last_mut() {
            group.push(format!("\n{}\n", text.trim_matches('\n')));
        }
    }
    groups
}
