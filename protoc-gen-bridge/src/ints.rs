// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Whole number types of Go and of Rust, and whether every value of one is
//! a value of another. A conversion that is not such is checked when it runs.

/// A whole number type: whether it has a sign, and how many bits it has at
/// least and at most. Go's int and uint have 32 or 64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Int {
    signed: bool,
    least: u8,
    most: u8,
}

/// The whole number type that Go or Rust calls by this name, or None for any
/// other type: "int32", "uint", "i64", "u8".
pub fn int(name: &str) -> Option<Int> {
    let (signed, bits) = match name {
        _ if name.starts_with("uint") => (false, &name[4..]),
        _ if name.starts_with("int") => (true, &name[3..]),
        _ if name.starts_with('u') => (false, &name[1..]),
        _ if name.starts_with('i') => (true, &name[1..]),
        _ => return None,
    };
    let (least, most) = match bits {
        "" => (32, 64),
        _ => {
            let n = bits.parse().ok()?;
            (n, n)
        }
    };
    Some(Int {
        signed,
        least,
        most,
    })
}

/// Whether the conversion between two types, by name, must be checked: both
/// are whole numbers, and some value of from is not a value of to.
pub fn checked(from: &str, to: &str) -> bool {
    match (int(from), int(to)) {
        (Some(from), Some(to)) => !match (from.signed, to.signed) {
            (true, false) => false,
            (false, true) => from.most < to.least,
            _ => from.most <= to.least,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::checked;

    #[test]
    fn which_conversions_are_checked() {
        for (from, to) in [("int32", "int64"), ("i32", "i64"), ("u32", "i64")] {
            assert!(!checked(from, to), "{from} to {to}");
        }
        assert!(!checked("int32", "int"));
        assert!(!checked("uint8", "int32"));
        assert!(!checked("float64", "int32"));
        assert!(!checked("String", "i32"));
        for (from, to) in [("int64", "int32"), ("i64", "i32"), ("u64", "i64")] {
            assert!(checked(from, to), "{from} to {to}");
        }
        assert!(checked("int", "int32"));
        assert!(checked("int64", "int"));
        assert!(checked("uint", "int64"));
        assert!(checked("int64", "uint64"));
        assert!(checked("i64", "u8"));
        assert!(checked("u32", "i32"));
    }
}
