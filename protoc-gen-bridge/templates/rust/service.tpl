
/// {{ name }}Bridge answers {{ name }} by calling the source API through its
/// SDK. A method it has no call for returns UNIMPLEMENTED; bridge.report.md
/// lists each one and why.
pub struct {{ name }}Bridge {
{%- if idle %}
    #[allow(dead_code)]
{%- endif %}
    client: {{ sdk }}::Client,
}

impl {{ name }}Bridge {
    /// Returns a {{ name }} that calls the source API with client. The client
    /// carries the address, the credentials and the HTTP settings; the bridge
    /// adds none.
    pub fn new(client: {{ sdk }}::Client) -> Self {
        Self { client }
    }
{%- if !handlers.is_empty() %}

    /// Returns protoc-gen-service's {{ name }}Handlers filled with the
    /// bridge's methods, for its {{ name }}Server, which runs its checks and
    /// hooks around each call.
    pub fn handlers(&self) -> {{ handlers }} {
        {{ fill }}
    }
{%- endif %}
}
{% if first.is_empty() %}
#[tonic::async_trait]
impl {{ server }} for {{ name }}Bridge {
{%- for m in methods %}
    async fn {{ m.name }}(&self, {{ m.arg }}: tonic::Request<{{ m.input }}>) -> Result<tonic::Response<{{ m.output }}>, tonic::Status> {
        {{ m.body }}
    }
{%- endfor %}
}
{%- else %}
// The methods of {{ name }} are written in parts, each a macro in a file of
// its own. This starts the first, and the last writes the impl of the trait.
{{ first }}! {}
{%- endif %}
