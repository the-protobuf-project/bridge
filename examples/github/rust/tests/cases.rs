// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs ../cases, against every service of GitHub's API: the same files the
//! Go example runs. Each case is one gRPC
//! call, the HTTP request the bridge must make for it (none when http is
//! absent), what the mock answers, and the reply or the code the caller gets.

mod support;

use prost_reflect::DescriptorPool;
use support::case::Case;

#[tokio::test]
async fn cases() {
    let pool = DescriptorPool::decode(include_bytes!("../gen/github.binpb").as_ref()).unwrap();
    let mut files: Vec<_> = std::fs::read_dir("../cases")
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    let (mut ran, mut failed) = (0, Vec::new());
    for file in files {
        let cases: Vec<Case> = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for c in cases {
            ran += 1;
            let h = support::harness::Harness::start(c.timeout_ms).await;
            match support::run::run(&h, &pool, &c).await {
                Ok(misses) if misses.is_empty() => {}
                Ok(misses) => {
                    let why: Vec<String> = misses.iter().map(|m| m.to_string()).collect();
                    failed.push(format!("{}: {}", c.name, why.join("\n")));
                }
                Err(why) => failed.push(format!("{}: {why}", c.name)),
            }
        }
    }
    assert!(ran > 0, "no cases");
    assert!(
        failed.is_empty(),
        "{} of {ran} cases failed:\n{}",
        failed.len(),
        failed.join("\n\n")
    );
}
