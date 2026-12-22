
/// {{ op.name }} calls {{ op.id }} ({{ op.verb }} {{ op.path }}) of the source API.
pub async fn {{ func }}(client: &{{ sdk }}::Client, {{ req }}: {{ input }}) -> Result<{{ output }}, tonic::Status> {
{%- for (name, expr) in lets %}
    let {{ name }} = {{ expr }};
{%- endfor %}
    let r = client.{{ call }}({{ args }}).await;
{%- if reply %}
    let v = r.map_err(|e| bridgex::error("{{ op.id }}", {{ post }}, e))?.into_inner();
{%- else %}
    r.map_err(|e| bridgex::error("{{ op.id }}", {{ post }}, e))?;
{%- endif %}
    Ok({{ output }} {
{%- for (field, expr) in out %}
        {{ field }}: {{ expr }},
{%- endfor %}
    })
}
