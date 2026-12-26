// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! What one value of the neutral model is, on both sides, and where the
//! source document declares an enum.

/// What one value is, on both sides.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A proto scalar type and the source's type and format.
    Scalar {
        proto: String,
        source: String,
        format: String,
    },
    /// A proto enum, and where the source declares its values.
    Enum { name: String, home: Home },
    /// A message and the named schema it pairs with.
    Message { name: String, schema: String },
    /// google.protobuf.Timestamp and a date-time string.
    Timestamp,
    /// google.type.Date and a date string.
    Date,
    /// A string and a string that is a UUID.
    Uuid,
    /// A string and a string that is an email address.
    Email,
    /// bytes and a string that holds them in base64.
    Bytes,
    /// A string sent as the string branch of a parameter that is a union of
    /// an integer and a string: the operation, the parameter, its name in
    /// components or "", and the branch's place in the union.
    Either {
        op: String,
        param: String,
        component: String,
        branch: usize,
    },
    /// A resource name such as "pets/10", whose source is the id alone. With
    /// no prefix it is a page token, whose source is the page's number.
    Id {
        prefix: String,
        source: String,
        format: String,
        /// The property of an object that holds the id, where the source
        /// sends the whole resource; empty when the value is the id itself.
        property: String,
    },
    #[default]
    Unsupported,
}

/// Where the source document declares an enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Home {
    /// A schema of its own, by name.
    Schema(String),
    /// A property of a named schema.
    Property(String, String),
    /// A parameter of an operation, by operationId.
    Param(String, String),
    /// The items of a list parameter with a name in components, which
    /// oapi-codegen types as plain strings.
    Strings,
}
