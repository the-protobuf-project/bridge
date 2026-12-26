{{ header }}

//! What every generated bridge of this module shares.

use tonic::{Code, Status};
{% for (path, name) in parts %}
#[path = "{{ path }}"]
mod {{ name }};
pub use {{ name }}::*;
{%- endfor %}

/// A date-time of the source API as a Timestamp.
pub fn timestamp(t: chrono::DateTime<chrono::Utc>) -> prost_types::Timestamp {
    prost_types::Timestamp { seconds: t.timestamp(), nanos: t.timestamp_subsec_nanos() as i32 }
}

/// A Timestamp as a date-time of the source API.
pub fn datetime(t: prost_types::Timestamp) -> Result<chrono::DateTime<chrono::Utc>, Status> {
    chrono::DateTime::from_timestamp(t.seconds, t.nanos.max(0) as u32)
        .ok_or_else(|| Status::invalid_argument("a timestamp is out of range"))
}

/// The number of a word the source API may leave out, by the enum's
/// converter from; 0, UNSPECIFIED, when it is absent.
pub fn word<T: ToString>(x: Option<T>, from: fn(&str) -> i32) -> i32 {
    x.map(|x| from(&x.to_string())).unwrap_or_default()
}

/// A resource name from its id: "pets/10" from 10.
pub fn name(prefix: &str, id: impl std::fmt::Display) -> String {
    format!("{prefix}{id}")
}

/// The token of the next page: the value of param in the link that a Link
/// header marks rel="next", or "" when there is none.
pub fn next_page(link: &str, param: &str) -> String {
    for part in link.split(',') {
        let (target, rel) = part.split_once(';').unwrap_or((part, ""));
        if !rel.contains("rel=\"next\"") {
            continue;
        }
        let query = target.trim().trim_matches(['<', '>']).split_once('?').map_or("", |q| q.1);
        let found = query.split('&').filter_map(|kv| kv.split_once('=')).find(|kv| kv.0 == param);
        return found.map(|kv| kv.1.to_owned()).unwrap_or_default();
    }
    String::new()
}

/// The status for a call to the source API that failed. It names the
/// operation and the HTTP status and never the body, which may hold what
/// should not reach a log. A 401 means the bridge's own credential was
/// refused, which is not the caller's fault.
pub fn error<E>(op: &str, post: bool, e: {{ sdk }}::Error<E>) -> Status {
    match &e {
        {{ sdk }}::Error::CommunicationError(r) if r.is_timeout() => {
            return Status::deadline_exceeded("the source API did not answer in time");
        }
        {{ sdk }}::Error::CommunicationError(_) => return Status::unavailable("the source API could not be reached"),
        _ => {}
    }
    let Some(http) = e.status().map(|s| s.as_u16()) else {
        return unread(op);
    };
    let code = match http {
        400 | 422 => Code::InvalidArgument,
        401 => return Status::internal(format!("the source API refused the bridge's credential ({op} answered 401)")),
        403 => Code::PermissionDenied,
        404 => Code::NotFound,
        409 if post => Code::AlreadyExists,
        409 => Code::Aborted,
        429 => Code::ResourceExhausted,
        501 => Code::Unimplemented,
        502 | 503 => Code::Unavailable,
        504 => Code::DeadlineExceeded,
        500..=599 | 200..=299 => Code::Internal,
        _ => Code::Unknown,
    };
    Status::new(code, format!("the source API answered {http} to {op}"))
}

/// The status for an answer of the source API that could not be read, or that
/// holds a value its field of the reply cannot: a number too large, or text
/// that is not what its format says. It names the operation and never the
/// value.
pub fn unread(op: &str) -> Status {
    Status::internal(format!("the source API's answer to {op} could not be read"))
}
