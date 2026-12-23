
/// A part of what fills protoc-gen-service's {{ name }}Handlers: it registers
/// its methods, each calling the same function as tonic's trait, and {% if next.is_empty() %}returns
/// the handlers{% else %}hands them on to the next part{% endif %}.
pub fn {{ this }}(
    {{ client }}: &{{ sdk }}::Client,
    mut h: {{ handlers }},
) -> {{ handlers }} {
{%- for m in methods %}
{%- match m.refusal %}
{%- when Some with (err) %}
    h = h.{{ m.name }}(|_ctx, _req| async {
        {{ err }}
    });
{%- when None %}
    h = h.{{ m.name }}({
        let client = client.clone();
        move |_ctx, req| {
            let client = client.clone();
            async move { {{ m.func }}(&client, req).await }
        }
    });
{%- endmatch %}
{%- endfor %}
{%- if next.is_empty() %}
    h
{%- else %}
    {{ next }}(client, h)
{%- endif %}
}
