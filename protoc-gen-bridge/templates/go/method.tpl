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
{%- if declare %}
	var err error
{%- endif %}
{%- if lossy %}
	lost := new(bool)
{%- endif %}
{%- for (name, expr) in checked %}
	{{ name }}, err := {{ expr }}
	if err != nil {
		return nil, err
	}
{%- endfor %}
{%- if let Some(f) = body %}
	body, err := {{ f.expr }}
	if err != nil {
		return nil, err
	}
{%- endif %}
{%- if let Some((get, ty)) = message %}
	msg := {{ get }}
	if msg == nil {
		msg = &{{ ty }}{}
	}
{%- endif %}
{%- if let Some((ty, list)) = spread %}
	var body {{ ty }}
{%- for f in list %}{% call fields::to(f) %}{% endcall %}{% endfor %}
{%- endif %}
{%- if let Some(p) = params %}
	params := &{{ p }}{}
{%- for f in param_fields %}{% call fields::to(f) %}{% endcall %}{% endfor %}
{%- endif %}
	r, err := b.sdk.{{ call }}
	if err != nil {
		return nil, bridgex.CallError("{{ op.id }}", err)
	}
	if r.StatusCode() != {{ op.status }} {
		return nil, bridgex.StatusError("{{ op.id }}", r.StatusCode(), {{ post }})
	}
	out := &{{ output }}{}
{%- if let Some(f) = reply %}{% call fields::from(f) %}{% endcall %}{% endif %}
{%- if let Some(i) = inline %}
	{{ i.head }}
		o := &{{ i.ty }}{}
{%- for f in i.fields %}{% call fields::from(f) %}{% endcall %}{% endfor %}
		{{ i.set }}
	}
{%- endif %}
{%- if !whole.is_empty() %}
	in := r.JSON{{ op.status }}
	if in == nil {
		return out, nil
	}
{%- for f in whole %}{% call fields::from(f) %}{% endcall %}{% endfor %}
{%- endif %}
{%- if lossy %}
	if *lost {
		return nil, bridgex.Unread("{{ op.id }}")
	}
{%- endif %}
{%- if let Some(param) = op.next %}
	out.NextPageToken = bridgex.NextPage(r.HTTPResponse.Header.Get("Link"), "{{ param }}")
{%- endif %}
	return out, nil
}
{% endif -%}
