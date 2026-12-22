{%- import "go/fields.tpl" as fields -%}
{% if !op.enabled %}
// {{ op.name }} would call {{ op.id }} ({{ op.verb }} {{ op.path }}), which changes data. It
// is not listed under writes in bridge.yaml, so it is refused.
func (b *{{ service }}Bridge) {{ op.name }}(context.Context, *{{ input }}) (*{{ output }}, error) {
	return nil, status.Error(codes.PermissionDenied, "{{ op.name }} changes data and is not switched on: list it under writes in bridge.yaml")
}
{% else %}
// {{ op.name }} calls {{ op.id }} ({{ op.verb }} {{ op.path }}) of the source API.
func (b *{{ service }}Bridge) {{ op.name }}(ctx context.Context, req *{{ input }}) (*{{ output }}, error) {
{%- if let Some(f) = body %}
	body, err := {{ f.expr }}
	if err != nil {
		return nil, err
	}
{%- endif %}
{%- if let Some(p) = params %}
	params := &{{ p }}{}
{%- for f in param_fields %}{% call fields::to(f) %}{% endcall %}{% endfor %}
{%- endif %}
	r, err := b.sdk.{{ call }}
	if err != nil {
		return nil, bridgex.CallError(err)
	}
	if r.StatusCode() != {{ op.status }} {
		return nil, bridgex.StatusError("{{ op.id }}", r.StatusCode(), {{ post }})
	}
	out := &{{ output }}{}
{%- if let Some(f) = reply %}{% call fields::from(f) %}{% endcall %}{% endif %}
	return out, nil
}
{% endif -%}
