{{ header }}

//! What every generated bridge of this module shares.

use tonic::{Code, Status};

/// A date-time of the source API as a Timestamp.
pub fn timestamp(t: chrono::DateTime<chrono::Utc>) -> prost_types::Timestamp {
    prost_types::Timestamp { seconds: t.timestamp(), nanos: t.timestamp_subsec_nanos() as i32 }
}

/// A Timestamp as a date-time of the source API.
pub fn datetime(t: prost_types::Timestamp) -> Result<chrono::DateTime<chrono::Utc>, Status> {
    chrono::DateTime::from_timestamp(t.seconds, t.nanos.max(0) as u32)
        .ok_or_else(|| Status::invalid_argument("a timestamp is out of range"))
}

/// A word of the source API as the SDK's type for it. The empty word is
/// what a value with no word converts to.
pub fn parse<T: std::str::FromStr>(s: &str) -> Result<T, Status> {
    let bad = || Status::invalid_argument("an enum value has no word in the source API");
    if s.is_empty() {
        return Err(bad());
    }
    s.parse().map_err(|_| bad())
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

/// The page's number in a page token, which is the number alone.
pub fn page<T: std::str::FromStr>(token: &str) -> Result<T, Status> {
    let bad = || format!("the page token {token:?} is not one that this method gave");
    token.parse().map_err(|_| Status::invalid_argument(bad()))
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

/// The number at the end of a resource name: 10 of "pets/10".
pub fn id<T: std::str::FromStr>(prefix: &str, name: &str) -> Result<T, Status> {
    name.strip_prefix(prefix)
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| Status::invalid_argument(format!("{name:?} is not a name that starts with {prefix}")))
}

/// A date of the protos as the SDK's type for a date. A date with no year,
/// month or day, or one that is not in the calendar, is refused.
pub fn day(year: i32, month: i32, day: i32) -> Result<chrono::NaiveDate, Status> {
    let bad = || Status::invalid_argument(format!("{year:04}-{month:02}-{day:02} is not a date"));
    let (m, d) = (u32::try_from(month).map_err(|_| bad())?, u32::try_from(day).map_err(|_| bad())?);
    chrono::NaiveDate::from_ymd_opt(year, m, d)
        .filter(|_| (1..=9999).contains(&year))
        .ok_or_else(bad)
}

/// The id at the end of a resource name, as text.
pub fn id_text(prefix: &str, name: &str) -> String {
    name.strip_prefix(prefix).unwrap_or(name).to_owned()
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
        return Status::internal(format!("the source API's answer to {op} could not be read"));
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
