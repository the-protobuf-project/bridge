// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The Go file being written: what it generates against, the names it
//! qualifies, and the imports it needs.

use crate::gotype::GoTypes;
use crate::lossy::Lossy;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;

/// What a run generates against.
pub struct Target<'a> {
    pub types: &'a GoTypes,
    /// The import path of the SDK.
    pub sdk: &'a str,
    /// The import path of the shared helpers package, bridgex.
    pub helpers: &'a str,
    /// The Go module of protoc-gen-service's output, or "" for none.
    pub service: &'a str,
    /// The messages whose converter from the SDK can fail.
    pub lossy: &'a Lossy,
}

/// The Go file being written: its proto file, and what it imports so far.
pub struct Scope<'a> {
    pub types: &'a GoTypes,
    pub file: &'a str,
    pub lossy: &'a Lossy,
    sdk: &'a str,
    helpers: &'a str,
    /// Import path and alias ("" for none).
    pub imports: BTreeSet<(String, String)>,
}

impl<'a> Scope<'a> {
    pub fn new(t: &Target<'a>, file: &'a str) -> Self {
        Scope {
            types: t.types,
            file,
            lossy: t.lossy,
            sdk: t.sdk,
            helpers: t.helpers,
            imports: BTreeSet::new(),
        }
    }

    /// A function of the shared helpers package, qualified.
    pub fn helper(&mut self, name: &str) -> String {
        self.import(self.helpers, "");
        format!("bridgex.{name}")
    }

    /// The name that a message's or an enum's converters start with,
    /// qualified when they are in another bridge package than this file.
    pub fn conv(&mut self, full: &str) -> Res<String> {
        let (file, ident) = self.types.ident(full)?;
        let (here, there) = (self.types.bridge(self.file)?, self.types.bridge(file)?);
        if here.path == there.path {
            return Ok(ident.to_owned());
        }
        self.import(&there.path, "");
        Ok(format!("{}.{ident}", there.name))
    }

    pub fn import(&mut self, path: &str, alias: &str) {
        self.imports.insert((path.to_owned(), alias.to_owned()));
    }

    /// A type of the SDK, qualified by its package: the last part of its path.
    pub fn sdk_type(&mut self, name: &str) -> String {
        self.import(self.sdk, "");
        format!("{}.{name}", self.sdk.rsplit('/').next().unwrap_or_default())
    }

    /// The Go name of a message or an enum, qualified by its package.
    pub fn pb(&mut self, full: &str) -> Res<String> {
        let (file, ident) = self.types.ident(full)?;
        let there = self.types.package(file)?;
        let (path, name) = (there.path.clone(), there.name.clone());
        self.import(&path, "");
        Ok(format!("{name}.{ident}"))
    }
}
