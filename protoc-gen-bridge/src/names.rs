// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Resource names. The AIPs give a resource the name "pets/123"; the source
//! API has the id 123. The pattern is in the protos.

use kiln_abi::irv1;
use std::collections::BTreeMap;

/// A resource type, such as "petstore.example.com/Pet", to its message and
/// its first pattern.
pub type Resources = BTreeMap<String, (String, String)>;

/// Adds the resources that a file's messages declare.
pub fn index(f: &irv1::File, out: &mut Resources) {
    let mut stack: Vec<_> = f.messages.iter().collect();
    while let Some(m) = stack.pop() {
        if let Some(pattern) = m
            .resource
            .as_ref()
            .and_then(|r| r.patterns.first().map(|p| (r, p)))
        {
            out.insert(
                pattern.0.node.name.clone(),
                (m.node.name.clone(), pattern.1.clone()),
            );
        }
        stack.extend(m.messages.iter());
    }
}
