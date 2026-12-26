
{% if whole.is_empty() -%}
/// Adds the bridge of every service of {{ package }} to the routes. Each
/// calls the source API with client.
{%- else -%}
/// A part of {{ whole }}, which calls it.
{%- endif %}
pub fn {{ name }}(routes: &mut tonic::service::RoutesBuilder, client: &{{ sdk }}::Client) {
{%- for (server, bridge) in servers %}
    routes.add_service({{ server }}::new({{ bridge }}::new(client.clone())));
{%- endfor %}
{%- for p in parts %}
    {{ p }}(routes, client);
{%- endfor %}
}
