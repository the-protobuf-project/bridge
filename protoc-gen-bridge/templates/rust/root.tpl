{{ header }}

{%- if top %}
//! The bridge of this API. Mount this file as one module, in the crate that
//! has prost's and tonic's code for the protos, with a path attribute that
//! names this file.
{%- else %}
//! A part of the list of the bridge's files, which is too long for one file.
{%- endif %}

{%- if top %}
#[path = "bridgex.rs"]
pub mod bridgex;
{%- else %}
// A glob may bring in nothing but the macros of a service's parts.
#![allow(unused_imports)]

use super::*;
{%- endif %}
{%- for (path, name) in modules %}
#[path = "{{ path }}"]
mod {{ name }};
{%- endfor %}
{% for (path, name) in modules %}
{% if name.contains("_parts") %}pub(crate) use{% else %}pub use{% endif %} {{ name }}::*;
{%- endfor %}
