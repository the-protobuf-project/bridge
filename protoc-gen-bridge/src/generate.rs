// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The generator: reads the graph, the facts, the config and the source
//! document, builds the model, and writes it in the language asked for.

use crate::build::Builder;
use crate::goscope::Target;
use crate::lossy::Lossy;
use crate::model::Model;
use crate::pair::Pairer;
use crate::{config, convert, enums, gopath, gotype, names, pack, params, render, spec};
use crate::{goformat, gohelpers, rsfield, rsfiles, rsrender};
use askama::Template;
use kiln_abi::header::{self, Info};
use kiln_abi::plugin::{Gen, GenResult};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Template)]
#[template(path = "report.md.tpl", escape = "none")]
struct Report<'a> {
    model: &'a Model,
}

/// Writes the bridge of each proto to generate, and one report.
pub fn generate(g: &Gen) -> GenResult {
    let p = params::parse(&g.params())?;
    let cfg = config::load(&p.config)?;
    let spec = spec::load(&p.spec)?;
    let types = gotype::GoTypes::new(g.files());
    let mut files = Vec::new();
    for fd in g.files_to_generate() {
        files.push(
            g.ir_file(fd.name())?
                .ok_or_else(|| format!("kiln sent no graph of {}", fd.name()))?,
        );
    }
    let (mut resources, mut messages) = (names::Resources::new(), convert::Messages::new());
    for f in &files {
        names::index(f, &mut resources);
        convert::index(f, &f.node.name, &mut messages);
    }
    check_config(&cfg, &files, &messages)?;
    let mut model = Model::default();
    let mut pairer = Pairer {
        spec: &spec,
        resources: &resources,
        found: Vec::new(),
    };
    let mut b = Builder {
        cfg: &cfg,
        messages: &messages,
        pairer: &mut pairer,
        from: BTreeSet::new(),
        to: BTreeSet::new(),
    };
    for f in &files {
        let facts = g.facts_file(&f.node.name)?.index();
        for s in &f.services {
            model.services.push(b.service(f, s, &facts));
        }
        enums::collect(f, &mut model.enums);
    }
    let (from, to) = (b.from, b.to);
    model.converters = convert::all(&mut pairer, &cfg, &messages, &from, &to);
    match p.lang.as_str() {
        "rust" => write_rust(g, &model, &types, &p)?,
        _ => write_go(g, &model, &types, &p)?,
    }
    g.write("bridge.report.md", Report { model: &model }.render()?);
    Ok(())
}

fn write_rust(g: &Gen, model: &Model, types: &gotype::GoTypes, p: &params::Params) -> GenResult {
    let head = |source: &str| {
        let info = Info {
            plugin_version: crate::VERSION.into(),
            compiler: g.compiler(),
            source: source.to_owned(),
            ..Info::default()
        };
        header::render("//", &info)
    };
    let target = rsrender::Target {
        types,
        sdk: &p.sdk,
        proto: &p.rust_proto,
        service: &p.rust_service,
        lossy: &Lossy::new(model, rsfield::lossy),
    };
    for (name, content) in rsfiles::files(model, &target, &head)? {
        g.write(name, content);
    }
    Ok(())
}

fn write_go(g: &Gen, model: &Model, types: &gotype::GoTypes, p: &params::Params) -> GenResult {
    let files: Vec<&str> = g.files_to_generate().iter().map(|f| f.name()).collect();
    let shared = gopath::shared(types, &files)?;
    let target = Target {
        types,
        sdk: &p.sdk,
        helpers: &shared.path,
        service: &p.service,
        lossy: &Lossy::new(model, goformat::lossy),
    };
    let pieces = render::pieces(model, &target)?;
    let mut jobs: BTreeMap<(&str, &str), Vec<&render::Piece>> = BTreeMap::new();
    for (file, job, piece) in &pieces {
        jobs.entry((file.as_str(), job)).or_default().push(piece);
    }
    let head = |source: &str| {
        let info = Info {
            plugin_version: crate::VERSION.into(),
            compiler: g.compiler(),
            source: source.to_owned(),
            ..Info::default()
        };
        header::render("//", &info)
    };
    let mut out = Vec::new();
    for ((file, job), list) in jobs {
        let pkg = types.bridge(file)?;
        let dir = gopath::dir(file, &pkg, p.source_relative, &p.module)?;
        let base = file
            .rsplit('/')
            .next()
            .unwrap_or(file)
            .trim_end_matches(".proto");
        for (name, content) in pack::files(base, job, &head(file), &pkg.name, &list)? {
            out.push((format!("{dir}/{name}"), content));
        }
    }
    if let Some(first) = files.first().filter(|_| !out.is_empty()) {
        let dir = gopath::dir(
            &gopath::common(&files),
            &shared,
            p.source_relative,
            &p.module,
        )?;
        for (job, piece) in gohelpers::all(types)? {
            for (name, content) in pack::files("", job, &head(first), &shared.name, &[&piece])? {
                out.push((format!("{dir}/{name}"), content));
            }
        }
    }
    for (name, content) in out {
        g.write(name.trim_start_matches('/').to_owned(), content);
    }
    Ok(())
}

/// Fails when the config names a method, a field or a message that no file
/// to generate has, so that a misspelt name is not ignored.
fn check_config(
    cfg: &config::Config,
    files: &[&kiln_abi::irv1::File],
    messages: &convert::Messages,
) -> GenResult {
    let (mut methods, mut fields) = (BTreeSet::new(), BTreeSet::new());
    for f in files {
        for s in &f.services {
            methods.extend(s.methods.iter().map(|m| m.node.name.clone()));
        }
    }
    for (_, m) in messages.values() {
        fields.extend(m.fields.iter().map(|x| x.node.name.clone()));
    }
    let unused = cfg.unused(&methods, &fields, &messages.keys().cloned().collect());
    if unused.is_empty() {
        Ok(())
    } else {
        Err(format!("bridge.yaml: {}", unused.join("; ")).into())
    }
}
