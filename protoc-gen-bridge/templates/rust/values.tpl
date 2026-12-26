{{ header }}

//! What the bridges share to convert one value: numbers, ids, and strings
//! whose format has a type of its own in the SDK.

use tonic::Status;

/// A value of the source API's answer that its field of the reply cannot
/// hold. The method then answers that it could not read the answer.
#[derive(Debug)]
pub struct Unfit;

/// A number of the source API's answer as the type of its field of the reply.
pub fn fit<T: TryFrom<N>, N>(n: N) -> Result<T, Unfit> {
    T::try_from(n).map_err(|_| Unfit)
}

/// A number of the request as the SDK's type for it. A number the SDK cannot
/// hold is refused.
pub fn narrow<T: TryFrom<N>, N>(n: N) -> Result<T, Status> {
    let bad = |_| Status::invalid_argument("a number is out of the range that the source API takes");
    T::try_from(n).map_err(bad)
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

/// The page's number in a page token, which is the number alone.
pub fn page<T: std::str::FromStr>(token: &str) -> Result<T, Status> {
    let bad = || format!("the page token {token:?} is not one that this method gave");
    token.parse().map_err(|_| Status::invalid_argument(bad()))
}

/// The number at the end of a resource name: 10 of "pets/10".
pub fn id<T: std::str::FromStr>(prefix: &str, name: &str) -> Result<T, Status> {
    name.strip_prefix(prefix)
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| Status::invalid_argument(format!("{name:?} is not a name that starts with {prefix}")))
}

/// The id at the end of a resource name, as text.
pub fn id_text(prefix: &str, name: &str) -> String {
    name.strip_prefix(prefix).unwrap_or(name).to_owned()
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

/// Text of the request as the SDK's type for a UUID, which reads it. Only the
/// form of 36 characters is taken, the one every SDK reads alike.
pub fn uuid<T: std::str::FromStr>(s: &str) -> Result<T, Status> {
    let bad = || Status::invalid_argument("a value is not a UUID");
    Some(s).filter(|s| s.len() == 36).and_then(|s| s.parse().ok()).ok_or_else(bad)
}

/// Whether s is an email address in its plain form: a name, "@" and a host,
/// each made of parts between single dots. It is the form that every SDK
/// reads alike and sends as it is.
fn address(s: &str) -> bool {
    let atom = |b: u8| b.is_ascii_alphanumeric() || !b.is_ascii() || b"!#$%&'*+-/=?^_`{|}~".contains(&b);
    let atoms = |s: &str| s.split('.').all(|part| !part.is_empty() && part.bytes().all(atom));
    s.split_once('@').is_some_and(|(name, host)| atoms(name) && atoms(host))
}

/// Text of the request as an email address for the SDK. Text that is not an
/// address in its plain form is refused.
pub fn email(s: String) -> Result<String, Status> {
    let bad = || Status::invalid_argument("a value is not an email address");
    Some(s).filter(|s| address(s)).ok_or_else(bad)
}

/// An email address of the source API's answer, which must be in its plain
/// form.
pub fn mail(s: String) -> Result<String, Unfit> {
    Some(s).filter(|s| address(s)).ok_or(Unfit)
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes of the request as the base64 text that the source API takes.
pub fn base64(bytes: impl AsRef<[u8]>) -> String {
    let mut out = String::new();
    for chunk in bytes.as_ref().chunks(3) {
        let n = chunk.iter().fold(0, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            let letter = BASE64[((n >> (18 - 6 * i)) & 63) as usize] as char;
            out.push(if i <= chunk.len() { letter } else { '=' });
        }
    }
    out
}

/// The bytes that base64 text of the source API's answer holds, read as the
/// Go SDK reads it: line ends are skipped, and the text must be padded.
pub fn bytes<T: From<Vec<u8>>>(text: String) -> Result<T, Unfit> {
    let text: Vec<u8> = text.bytes().filter(|b| *b != b'\r' && *b != b'\n').collect();
    let mut out = Vec::new();
    if !text.len().is_multiple_of(4) {
        return Err(Unfit);
    }
    for (i, four) in text.chunks(4).enumerate() {
        let last = (i + 1) * 4 == text.len();
        let pad = four.iter().rev().take_while(|b| last && **b == b'=').count();
        let mut n = 0;
        for b in &four[..4 - pad.min(2)] {
            n = (n << 6) | BASE64.iter().position(|c| c == b).ok_or(Unfit)? as u32;
        }
        out.extend_from_slice(&(n << (6 * pad.min(2))).to_be_bytes()[1..4 - pad.min(2)]);
    }
    Ok(out.into())
}
