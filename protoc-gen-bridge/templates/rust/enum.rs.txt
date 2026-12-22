
/// The number of the {{ name }} that the source API writes as s. A value the
/// protos do not know is 0, UNSPECIFIED.
pub fn {{ func }}_from_sdk(s: &str) -> i32 {
    match s {
{%- for v in values %}
        "{{ v.source }}" => {{ v.number }},
{%- endfor %}
        _ => 0,
    }
}

/// What the source API writes for the {{ name }} numbered e, or "" for a
/// value it has no word for.
pub fn {{ func }}_to_sdk(e: i32) -> &'static str {
    match e {
{%- for v in values %}
        {{ v.number }} => "{{ v.source }}",
{%- endfor %}
        _ => "",
    }
}
