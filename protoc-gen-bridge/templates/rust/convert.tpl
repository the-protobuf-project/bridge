{%- if let Some(list) = from %}
/// Converts the source API's {{ schema }} to the message {{ name }}.
pub fn {{ func }}_from_sdk({{ arg }}: {{ sdk }}) -> {{ ret }} {
    {{ wrap.0 }}{{ pb }} {
{%- for (field, expr) in list %}
        {{ field }}: {{ expr }},
{%- endfor %}
    }{{ wrap.1 }}
}
{% endif -%}
{%- if let Some(list) = to %}
/// Converts the message {{ name }} to the source API's {{ schema }}.
pub fn {{ func }}_to_sdk({{ arg }}: {{ pb }}) -> Result<{{ sdk }}, tonic::Status> {
    Ok({{ sdk }} {
{%- for (field, expr) in list %}
        {{ field }}: {{ expr }},
{%- endfor %}
    })
}
{% endif -%}
