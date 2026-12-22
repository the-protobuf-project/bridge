{{ header }}

// The protos may mark a field as deprecated; the bridge still carries it.
#![allow(deprecated)]

#[allow(unused_imports)]
use super::*;
{% for b in bodies %}{{ b }}{% endfor -%}
