// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! protoc-gen-bridge is a kiln plugin. From protos that keep the routes of
//! another API (as adopt writes them with --http-routes source), it
//! generates a gRPC server that answers each method by calling that API.
//!
//! ```text
//! kiln --emit=bridge=gen -C bridge.lang=go
//! protoc --bridge_out=gen --bridge_opt=lang=go api.proto
//! ```
//!
//! Under kiln the API graph and the facts come with the request. Under protoc
//! and buf the plugin runs kiln to get them, so kiln must be installed.

mod body;
mod build;
mod config;
mod convert;
mod enums;
mod generate;
mod goexpr;
mod gofield;
mod goformat;
mod gohelpers;
mod goinline;
mod gomethod;
mod gonames;
mod gopath;
mod goscope;
mod gotype;
mod inline;
mod ints;
mod kind;
mod lossy;
mod model;
mod named;
mod names;
mod onelist;
mod ownname;
mod pack;
mod paging;
mod pair;
mod params;
mod register;
mod render;
mod rsexpr;
mod rsfield;
mod rsfiles;
mod rshandlers;
mod rshelpers;
mod rsinline;
mod rsmethod;
mod rsnames;
mod rsrender;
mod rsreply;
mod rsserve;
mod schema;
mod spec;
mod special;
#[cfg(test)]
mod tests;
mod whole;

use kiln_abi::header;
use kiln_abi::plugin::Options;

/// The plugin's version, written in the header of each file.
const VERSION: &str = "v0.2.0";

/// The editions the plugin supports. The default is proto2 to edition 2024.
fn options() -> Options {
    Options::default()
}

/// Sets up the header of the generated files. The tests call it too, where
/// the program is the test binary, so the header names the plugin.
fn setup() {
    header::set_tool("protoc-gen-bridge");
    header::set_project("github.com/the-protobuf-project/bridge");
}

fn main() {
    setup();
    options().run(generate::generate);
}
