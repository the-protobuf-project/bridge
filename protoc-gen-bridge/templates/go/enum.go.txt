
// {{ name }}FromSDK is the {{ name }} that the source API writes as s. A
// value the protos do not know is UNSPECIFIED.
func {{ name }}FromSDK(s string) {{ ty }} {
	switch s {
{%- for v in values %}
	case "{{ v.source }}":
		return {{ prefix }}_{{ v.name }}
{%- endfor %}
	}
	return 0
}

// {{ name }}ToSDK is what the source API writes for e, or "" for a value
// it has no word for.
func {{ name }}ToSDK(e {{ ty }}) string {
	switch e {
{%- for v in values %}
	case {{ prefix }}_{{ v.name }}:
		return "{{ v.source }}"
{%- endfor %}
	}
	return ""
}
