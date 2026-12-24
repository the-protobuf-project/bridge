// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The differential test of every method that reads only and is generated
//! in both languages. casegen writes the cases to ../cases-all/cases.json,
//! the Go test runs them and records what the Go bridge did in
//! ../cases-all/go.json, and here the Rust bridge must do exactly the same:
//! the same HTTP request (method, path as sent, raw query, body) and the
//! same reply or code. A method where the two differ is a finding.
//! ../differences.txt lists the kinds known, and this fails on a
//! difference it does not list and on a listed one that no longer differs.

#[path = "../support/mod.rs"]
mod support;

mod kinds;
mod leaves;

use prost_reflect::DescriptorPool;
use support::case::Case;

#[tokio::test]
#[ignore = "just github runs it, after the Go test records ../cases-all/go.json"]
async fn same_as_go() {
    let pool = DescriptorPool::decode(include_bytes!("../../gen/github.binpb").as_ref()).unwrap();
    let data =
        std::fs::read("../cases-all/go.json").expect("the Go recording, ../cases-all/go.json");
    let cases: Vec<Case> = serde_json::from_slice(&data).unwrap();
    assert!(!cases.is_empty(), "no cases");
    let mut found = Vec::new();
    let mut broken = Vec::new();
    let h = support::harness::Harness::start(0).await;
    for c in &cases {
        assert_eq!(
            c.timeout_ms, 0,
            "{}: a generated case has no time limit",
            c.name
        );
        match support::run::run(&h, &pool, c).await {
            Ok(misses) => found.extend(misses.iter().flat_map(|m| kinds::of(c, m))),
            Err(why) => broken.push(format!("{}: {why}", c.name)),
        }
    }
    assert!(
        broken.is_empty(),
        "cases that cannot run:\n{}",
        broken.join("\n")
    );
    let known = std::fs::read_to_string("../differences.txt").unwrap_or_default();
    let report = kinds::compare(&found, &known);
    let all: Vec<&kinds::Found> = found.iter().collect();
    std::fs::write("../cases-all/differences.txt", kinds::summary(&all)).unwrap();
    println!(
        "{} cases, {} differences: ../cases-all/differences.txt",
        cases.len(),
        found.len()
    );
    assert!(report.is_empty(), "{report}");
}
