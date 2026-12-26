// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Packs rendered pieces into files, so that no file passes the line limit.

use crate::render::{FileT, Piece};
use askama::Template;
use std::collections::BTreeSet;

/// No file the plugin writes may be longer.
pub const MAX_LINES: usize = 200;

/// The files of one job of one proto file: "pet.bridge.convert.go", or
/// with a number from 1 when the pieces need more than one file.
pub fn files(
    base: &str,
    job: &str,
    header: &str,
    package: &str,
    pieces: &[&Piece],
) -> Result<Vec<(String, String)>, String> {
    let mut groups: Vec<Vec<&Piece>> = Vec::new();
    let mut lines = MAX_LINES;
    for piece in pieces {
        let n = piece.0.lines().count();
        // The header, the package and the imports take up to 24 lines.
        if lines + n > MAX_LINES - 24 {
            groups.push(Vec::new());
            lines = 0;
        }
        lines += n;
        if let Some(group) = groups.last_mut() {
            group.push(piece);
        }
    }
    let many = groups.len() > 1;
    let mut out = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        let name = match (job, many) {
            ("service", _) => format!("{base}.bridge.go"),
            ("helpers" | "values" | "dates", _) => format!("bridge.{job}.go"),
            ("register", _) => "bridge.register.go".to_owned(),
            (_, false) => format!("{base}.bridge.{job}.go"),
            (_, true) => format!("{base}.bridge.{job}{}.go", i + 1),
        };
        let imports: BTreeSet<&(String, String)> = group.iter().flat_map(|p| p.1.iter()).collect();
        // The standard library first, then a blank line, then the rest.
        let std = |path: &str| !path.split('/').next().unwrap_or_default().contains('.');
        let line = |(path, alias): &&(String, String)| {
            if alias.is_empty() {
                format!("{path:?}")
            } else {
                format!("{alias} {path:?}")
            }
        };
        let mut lines: Vec<String> = imports.iter().filter(|i| std(&i.0)).map(line).collect();
        let rest: Vec<String> = imports.iter().filter(|i| !std(&i.0)).map(line).collect();
        if !lines.is_empty() && !rest.is_empty() {
            lines.push(String::new());
        }
        lines.extend(rest);
        let imports = lines;
        let bodies = group
            .iter()
            .map(|p| format!("\n{}\n", p.0.trim_matches('\n')))
            .collect();
        let t = FileT {
            header,
            package,
            imports,
            bodies,
        };
        let content = t.render().map_err(|e| e.to_string())?.trim_end().to_owned() + "\n";
        let n = content.lines().count();
        if n > MAX_LINES {
            return Err(format!(
                "{name} would have {n} lines; the limit is {MAX_LINES}. One piece of it is too long to split"
            ));
        }
        out.push((name, content));
    }
    Ok(out)
}
