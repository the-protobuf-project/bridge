
// Register adds the bridge of every service of this package to srv. Each
// calls the source API with client.
func Register(srv grpc.ServiceRegistrar, client sdk.ClientWithResponsesInterface) {
{%- for s in services %}
	{{ pb }}.Register{{ s }}Server(srv, New{{ s }}Bridge(client))
{%- endfor %}
}
