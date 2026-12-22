
// {{ name }}Bridge answers {{ name }} by calling the source API through its
// SDK. A method it has no call for returns UNIMPLEMENTED; bridge.report.md
// lists each one and why.
type {{ name }}Bridge struct {
	{{ pb }}.Unimplemented{{ name }}Server
	sdk sdk.ClientWithResponsesInterface
}

// New{{ name }}Bridge returns a {{ name }}Server that calls the source API
// with client. The client carries the address, the credentials and the HTTP
// settings; the bridge adds none.
func New{{ name }}Bridge(client sdk.ClientWithResponsesInterface) *{{ name }}Bridge {
	return &{{ name }}Bridge{sdk: client}
}
{%- if let Some(svc) = svc %}

// Handlers gives the bridge's methods to protoc-gen-service's
// {{ name }}Server, which runs its checks and hooks around each call.
func (b *{{ name }}Bridge) Handlers() {{ svc }}.{{ name }}Handlers {
	var h {{ svc }}.{{ name }}Handlers
{%- for m in methods %}
	h.{{ m }} = b.{{ m }}
{%- endfor %}
	return h
}
{%- endif %}
