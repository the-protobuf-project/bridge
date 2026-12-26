{%- import "go/fields.tpl" as fields -%}
{%- if let Some(list) = from %}
// {{ name }}FromSDK converts the source API's {{ schema }} to the message {{ name }}.{{ note }}
func {{ name }}FromSDK(in *{{ sdk }}{{ lost }}) *{{ ty }} {
	if in == nil {
		return nil
	}
	out := &{{ ty }}{}
{%- for f in list %}{% call fields::from(f) %}{% endcall %}{% endfor %}
	return out
}
{% endif -%}
{%- if let Some(list) = to %}
// {{ name }}ToSDK converts the message {{ name }} to the source API's {{ schema }}.
func {{ name }}ToSDK(in *{{ ty }}) (out {{ sdk }}, err error) {
{%- for f in list %}{% call fields::to(f) %}{% endcall %}{% endfor %}
	return out, nil
}
{% endif -%}
