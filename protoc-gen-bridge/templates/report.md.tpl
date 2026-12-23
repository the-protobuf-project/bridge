# Bridge report

What protoc-gen-bridge generated, and what it left out and why.
{% for s in model.services %}
## {{ s.name }}

| Method | Calls | Reads only | Generated | Switched on |
| --- | --- | --- | --- | --- |
{%- for op in s.ops %}
| {{ op.name }} | {{ op.id }}: {{ op.verb }} {{ op.path }} | {% if op.read_only %}yes{% else %}no{% endif %} | {% if op.unsupported.is_empty() %}yes{% else %}no{% endif %} | {% if op.enabled %}yes{% else %}no{% endif %} |
{%- endfor %}
{% for op in s.ops %}{% if !op.unsupported.is_empty() %}
- {{ op.name }} is not generated and returns UNIMPLEMENTED: {{ op.unsupported }}.
{%- endif %}{% endfor %}
{%- for op in s.ops %}{% if op.unsupported.is_empty() && op.enabled %}{% for u in op.unsent %}
- {{ op.name }} does not send {{ u }}.
{%- endfor %}{% for u in op.unread %}
- {{ op.name }} does not fill field {{ u }}.
{%- endfor %}{% for u in op.dropped %}
- {{ op.name }} does not read the property {{ u }}.
{%- endfor %}{% if let Some(c) = op.inline %}{% for k in c.skipped %}
- {{ op.name }} does not convert, in its reply's {{ c.message }}: {{ k }}.
{%- endfor %}{% endif %}{% if let Some((property, what)) = op.named %}
- {{ op.name }} reads only the property {{ property }} of each {{ what }} in its reply, for the resource name.
{%- endif %}{% endif %}{% endfor %}
{% endfor %}
A method that is generated and not switched on changes data and is not
listed under writes in bridge.yaml; it returns PERMISSION_DENIED.

## Messages
{% for c in model.converters %}
- {{ c.message }} pairs with the schema {{ c.schema }}.
{%- for k in c.skipped %}
  - Not converted: {{ k }}.
{%- endfor %}
{%- endfor %}
