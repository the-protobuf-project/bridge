
/// A part of the methods of {{ name }}: it adds its methods to those of the
/// parts before it, and {% if next.is_empty() %}writes the impl of tonic's trait with them all{% else %}hands them all on to the next part{% endif %}.
macro_rules! {{ this }} {
    ($($methods:tt)*) => {
{%- if next.is_empty() %}
        #[tonic::async_trait]
        impl {{ server }} for {{ name }}Bridge {
{%- else %}
        {{ next }}! {
{%- endif %}
            $($methods)*
{%- for m in methods %}
            async fn {{ m.name }}(
                &self,
                {{ m.arg }}: tonic::Request<{{ m.input }}>,
            ) -> Result<tonic::Response<{{ m.output }}>, tonic::Status> {
                {{ m.body }}
            }
{%- endfor %}
        }
    };
}
pub(crate) use {{ this }};
