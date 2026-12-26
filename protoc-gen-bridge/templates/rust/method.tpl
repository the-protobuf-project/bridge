
/// {{ op.name }} calls {{ op.id }} ({{ op.verb }} {{ op.path }}) of the source API.
pub async fn {{ func }}(client: &{{ sdk }}::Client, {{ req }}: {{ input }}) -> Result<{{ output }}, tonic::Status> {
{%- for (name, expr) in lets %}
    let {{ name }} = {{ expr }};
{%- endfor %}
    let r = client.{{ call }}({{ args }}).await;
{%- if let Some(param) = op.next %}
    let r = r.map_err(|e| bridgex::error("{{ op.id }}", {{ post }}, e))?;
    let link = r.headers().get("link").and_then(|v| v.to_str().ok());
    let next = bridgex::next_page(link.unwrap_or_default(), "{{ param }}");
    let v = r.into_inner();
{%- else if reply %}
    let v = r.map_err(|e| bridgex::error("{{ op.id }}", {{ post }}, e))?.into_inner();
{%- else %}
    r.map_err(|e| bridgex::error("{{ op.id }}", {{ post }}, e))?;
{%- endif %}
    {{ wrap.0 }}{{ output }} {
{%- for (field, expr) in out %}
        {{ field }}: {{ expr }},
{%- endfor %}
    }{{ wrap.1 }}
}
