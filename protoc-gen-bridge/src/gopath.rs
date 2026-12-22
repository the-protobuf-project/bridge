// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Where the generated Go files go.

use crate::gotype::{GoPackage, GoTypes};

/// The directory of a package of bridge code: as protoc-gen-go chooses the
/// directory of the protos' package, and one below it.
pub fn dir(
    proto: &str,
    pkg: &GoPackage,
    source_relative: bool,
    module: &str,
) -> Result<String, String> {
    if source_relative {
        let beside = proto.rsplit_once('/').map(|(d, _)| d).unwrap_or_default();
        return Ok(format!("{beside}/{}", pkg.name));
    }
    if module.is_empty() {
        return Ok(pkg.path.clone());
    }
    match pkg.path.strip_prefix(module) {
        Some(rest) => Ok(rest.trim_start_matches('/').to_owned()),
        None => Err(format!(
            "{proto}: the Go package {} is not in the module {module}",
            pkg.path
        )),
    }
}

/// What the paths have in common, whole parts only, and a file name after
/// it: "a/b/x" of "a/b/c/d.proto" and "a/b/e.proto".
pub fn common(paths: &[&str]) -> String {
    let mut parts: Vec<&str> = paths
        .first()
        .map(|p| p.split('/').collect())
        .unwrap_or_default();
    parts.pop();
    for p in paths {
        let other: Vec<&str> = p.split('/').collect();
        let same = parts.iter().zip(&other).take_while(|(a, b)| a == b).count();
        parts.truncate(same.min(other.len().saturating_sub(1)));
    }
    parts.push("x");
    parts.join("/")
}

/// The package of the helpers that every bridge of a run shares: bridgex,
/// under what the Go packages of the files have in common.
pub fn shared(types: &GoTypes, files: &[&str]) -> Result<GoPackage, String> {
    let mut paths = Vec::new();
    for f in files {
        paths.push(format!("{}/x", types.package(f)?.path));
    }
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let root = common(&refs);
    Ok(GoPackage {
        path: format!(
            "{}/bridgex",
            root.trim_end_matches("/x").trim_end_matches('x')
        )
        .replace("//", "/"),
        name: "bridgex".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_directory() {
        let p = GoPackage {
            path: "example.com/gen/pet/v1/petpbbridge".into(),
            name: "petpbbridge".into(),
        };
        assert_eq!(dir("a/b/c.proto", &p, true, "").unwrap(), "a/b/petpbbridge");
        assert_eq!(
            dir("a/b/c.proto", &p, false, "").unwrap(),
            "example.com/gen/pet/v1/petpbbridge"
        );
        assert_eq!(
            dir("a/b/c.proto", &p, false, "example.com/gen").unwrap(),
            "pet/v1/petpbbridge"
        );
        assert!(dir("a/b/c.proto", &p, false, "other.com").is_err());
        assert_eq!(common(&["a/b/c/d.proto", "a/b/e.proto"]), "a/b/x");
        assert_eq!(common(&["a/b.proto"]), "a/x");
    }
}
