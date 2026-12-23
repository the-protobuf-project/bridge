{%- macro from(f) %}
{%- match f.layout %}
{%- when Layout::One %}
{{ f.pad }}	{{ f.dst }} = {{ f.expr }}
{%- when Layout::Optional %}
{{ f.pad }}	if {{ f.src }} != nil {
{{ f.pad }}		{{ f.dst }} = {{ f.expr }}
{{ f.pad }}	}
{%- when Layout::List %}
{{ f.pad }}	for _, v := range {{ f.src }} {
{%- if !f.null.is_empty() %}
{{ f.pad }}		if v == nil {
{{ f.pad }}			{{ f.dst }} = append({{ f.dst }}, {{ f.null }})
{{ f.pad }}			continue
{{ f.pad }}		}
{%- endif %}
{{ f.pad }}		{{ f.dst }} = append({{ f.dst }}, {{ f.expr }})
{{ f.pad }}	}
{%- when Layout::Map %}
{{ f.pad }}	{{ f.dst }} = make({{ f.make }}, len({{ f.src }}))
{{ f.pad }}	for k, v := range {{ f.src }} {
{{ f.pad }}		{{ f.dst }}[k] = {{ f.expr }}
{{ f.pad }}	}
{%- endmatch %}
{%- endmacro %}

{%- macro to(f) %}
{%- match f.layout %}
{%- when Layout::One %}
{%- if f.fallible %}
	if {{ f.dst }}, err = {{ f.expr }}; err != nil {
		{{ f.fail }}
	}
{%- else %}
	{{ f.dst }} = {{ f.expr }}
{%- endif %}
{%- when Layout::Optional %}
	if {{ f.cond }} {
{%- if f.fallible %}
		v, err := {{ f.expr }}
		if err != nil {
			{{ f.fail }}
		}
{%- else %}
		v := {{ f.expr }}
{%- endif %}
		{{ f.dst }} = &v
	}
{%- when Layout::List %}
	{{ f.open }}
		list := make([]{{ f.elem }}, 0, len({{ f.src }}))
		for _, x := range {{ f.src }} {
{%- if f.fallible %}
			v, err := {{ f.expr }}
			if err != nil {
				{{ f.fail }}
			}
			list = append(list, v)
{%- else %}
			list = append(list, {{ f.expr }})
{%- endif %}
		}
		{{ f.dst }} = {{ f.amp }}list
	}
{%- when Layout::Map %}
	{{ f.open }}
		m := make(map[string]{{ f.elem }}, len({{ f.src }}))
		for k, x := range {{ f.src }} {
{%- if f.fallible %}
			v, err := {{ f.expr }}
			if err != nil {
				{{ f.fail }}
			}
			m[k] = v
{%- else %}
			m[k] = {{ f.expr }}
{%- endif %}
		}
		{{ f.dst }} = {{ f.amp }}m
	}
{%- endmatch %}
{%- endmacro %}
