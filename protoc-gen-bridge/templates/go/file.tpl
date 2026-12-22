{{ header }}

package {{ package }}
{% if !imports.is_empty() %}
import (
{%- for i in imports %}
{% if !i.is_empty() %}	{{ i }}{% endif %}
{%- endfor %}
)
{% endif -%}
{% for b in bodies %}{{ b }}{% endfor -%}
