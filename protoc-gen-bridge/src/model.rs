// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The neutral model: what each method calls and how each message pairs
//! with a schema of the source API. It names nothing of any language or SDK
//! generator; a renderer adds those names.

/// Everything the plugin generates from, for all files.
#[derive(Debug, Default)]
pub struct Model {
    pub services: Vec<Service>,
    pub converters: Vec<Converter>,
    pub enums: Vec<Enum>,
}

#[derive(Debug, Default)]
pub struct Service {
    /// The proto file that declares it.
    pub file: String,
    /// The full name.
    pub name: String,
    pub ops: Vec<Op>,
}

/// One method and the operation of the source API that answers it.
#[derive(Debug, Default)]
pub struct Op {
    pub name: String,
    pub input: String,
    pub output: String,
    pub verb: String,
    pub path: String,
    /// The operationId in the source document.
    pub id: String,
    pub read_only: bool,
    /// False for a method that changes data and is not listed under writes.
    pub enabled: bool,
    /// Why no call is generated, or "" when one is.
    pub unsupported: String,
    /// The path parameters, in the order of the path.
    pub args: Vec<Pair>,
    /// The query and header parameters that a request field fills.
    pub params: Vec<Pair>,
    /// Whether the operation has any query, header or cookie parameter.
    pub has_params: bool,
    pub body: Option<Pair>,
    /// The status of the reply that carries the result, such as "200".
    pub status: String,
    pub reply: Option<Pair>,
    /// Request fields that go nowhere, and parameters that nothing fills.
    pub unsent: Vec<String>,
    /// Every parameter that is not in the path, by name, filled or not.
    pub all_params: Vec<String>,
    /// Every field of the reply message, by short name.
    pub out_fields: Vec<String>,
    /// A reply that is the whole reply message: its properties by field.
    pub whole: Vec<Pair>,
    /// Fields of the reply message that a whole reply does not fill.
    pub unread: Vec<String>,
    /// The properties of such a reply that no field holds.
    pub dropped: Vec<String>,
    /// A reply field whose message pairs with an object written in place:
    /// the pairs of its fields, which the method reads itself.
    pub inline: Option<Converter>,
    /// The name in components of a reply that is a list of such objects.
    pub list: String,
    /// A reply field that names resources the source sends whole: the one
    /// property read from each, and what each is.
    pub named: Option<(String, String)>,
    /// The parameter whose value in the Link header is next_page_token.
    pub next: Option<String>,
    /// A body that the request's own fields spread over.
    pub spread: Option<Spread>,
}

/// A body written from the request's own fields: the rule's body is "*".
#[derive(Debug, Default)]
pub struct Spread {
    /// The body's schema in components, or "" for one written in place.
    pub schema: String,
    pub fields: Vec<Pair>,
    /// The properties that no field fills; none of them is required.
    pub spare: Vec<String>,
    /// Whether the source lets the body be null: an Option in progenitor.
    pub nullable: bool,
}

/// A proto field paired with a property, a parameter or a whole body.
#[derive(Debug, Default, Clone)]
pub struct Pair {
    /// The proto field, by short name.
    pub field: String,
    /// The property or parameter of the source API.
    pub source: String,
    /// Whether the source always has it; if not, it may be absent.
    pub required: bool,
    pub shape: Shape,
    pub kind: Kind,
    /// Whether the proto field tells unset from its zero value.
    pub presence: bool,
    /// Whether the source may write null for it.
    pub nullable: bool,
    /// Whether the source marks the property read-only or write-only:
    /// oapi-codegen then holds it by pointer, required or not.
    pub guarded: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    #[default]
    One,
    List,
    Map,
}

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
}

/// How to turn a message into the schema it pairs with, and back.
#[derive(Debug, Default)]
pub struct Converter {
    pub file: String,
    pub message: String,
    pub schema: String,
    /// Whether a reply needs it read from the source.
    pub from: bool,
    /// Whether a request needs it written for the source.
    pub to: bool,
    pub fields: Vec<Pair>,
    /// Fields and properties with no partner, with the reason.
    pub skipped: Vec<String>,
    /// The fields with no partner, and the properties with none and whether
    /// the source always has each.
    pub spare_fields: Vec<String>,
    pub spare_properties: Vec<(String, bool)>,
}

/// An enum and what the source sends for each value.
#[derive(Debug, Default)]
pub struct Enum {
    pub file: String,
    pub name: String,
    pub values: Vec<Rename>,
}

#[derive(Debug, Default, Clone)]
pub struct Rename {
    pub name: String,
    pub source: String,
    /// For an enum value, its number.
    pub number: i32,
}
