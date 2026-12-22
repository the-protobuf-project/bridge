// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Go expressions that convert one value between the protos and the SDK,
//! and the imports they need.

use crate::gonames::{pb_scalar, sdk, sdk_enum, sdk_scalar};
use crate::gotype::GoTypes;
use crate::model::Kind;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;

/// The Go file being written: its proto file, and what it imports so far.
pub struct Scope<'a> {
    pub types: &'a GoTypes,
    pub file: &'a str,
    /// The import path of the SDK.
    pub sdk: &'a str,
    /// Import path and alias ("" for none).
    pub imports: BTreeSet<(String, String)>,
}

impl<'a> Scope<'a> {
    pub fn new(types: &'a GoTypes, file: &'a str, sdk: &'a str) -> Self {
        Scope {
            types,
            file,
            sdk,
            imports: BTreeSet::new(),
        }
    }

    pub fn import(&mut self, path: &str, alias: &str) {
        self.imports.insert((path.to_owned(), alias.to_owned()));
    }

    /// A type of the SDK, qualified.
    pub fn sdk_type(&mut self, name: &str) -> String {
        self.import(self.sdk, "sdk");
        format!("sdk.{name}")
    }

    /// The Go name of a message or an enum, qualified when it is in another
    /// Go package than this file.
    pub fn pb(&mut self, full: &str) -> Res<String> {
        let (file, ident) = self.types.ident(full)?;
        let (here, there) = (self.types.package(self.file)?, self.types.package(file)?);
        if here.path == there.path {
            return Ok(ident.to_owned());
        }
        let (path, name) = (there.path.clone(), there.name.clone());
        self.import(&path, &name);
        Ok(format!("{name}.{ident}"))
    }

    /// The SDK's Go type of one value of this kind.
    pub fn sdk_kind(&mut self, kind: &Kind) -> String {
        match kind {
            Kind::Scalar { source, format, .. } | Kind::Id { source, format, .. } => {
                sdk_scalar(source, format).to_owned()
            }
            Kind::Enum { home, .. } => self.sdk_type(&sdk_enum(home)),
            Kind::Message { schema, .. } => self.sdk_type(&sdk(schema)),
            Kind::Timestamp => {
                self.import("time", "");
                "time.Time".into()
            }
            Kind::Unsupported => "any".into(),
        }
    }

    /// The protos' Go type of one value of this kind.
    pub fn pb_kind(&mut self, kind: &Kind) -> Res<String> {
        Ok(match kind {
            Kind::Scalar { proto, .. } => pb_scalar(proto).to_owned(),
            Kind::Enum { name, .. } => self.pb(name)?,
            Kind::Message { name, .. } => format!("*{}", self.pb(name)?),
            Kind::Timestamp => {
                self.import("google.golang.org/protobuf/types/known/timestamppb", "");
                "*timestamppb.Timestamp".into()
            }
            _ => "string".into(),
        })
    }

    /// The proto value of the SDK value x. ptr is a pointer to x, when the
    /// caller has one.
    pub fn from(&mut self, kind: &Kind, x: &str, ptr: Option<&str>) -> Res<String> {
        Ok(match kind {
            Kind::Scalar {
                proto,
                source,
                format,
            } if pb_scalar(proto) == sdk_scalar(source, format) => x.to_owned(),
            Kind::Scalar { proto, .. } => format!("{}({x})", pb_scalar(proto)),
            Kind::Enum { name, .. } => format!("{}FromSDK(string({x}))", self.pb(name)?),
            Kind::Message { name, .. } => match ptr {
                Some(p) => format!("{}FromSDK({p})", self.pb(name)?),
                None => format!("{}FromSDK(&{x})", self.pb(name)?),
            },
            Kind::Timestamp => {
                self.import("google.golang.org/protobuf/types/known/timestamppb", "");
                format!("timestamppb.New({x})")
            }
            Kind::Id { prefix, .. } => {
                self.import("fmt", "");
                format!("{prefix:?} + fmt.Sprint({x})")
            }
            Kind::Unsupported => {
                return Err("a value that does not pair reached the renderer".into());
            }
        })
    }

    /// The SDK value of the proto value x, and whether the expression also
    /// returns an error.
    pub fn to(&mut self, kind: &Kind, x: &str) -> Res<(String, bool)> {
        Ok(match kind {
            Kind::Scalar {
                proto,
                source,
                format,
            } if pb_scalar(proto) == sdk_scalar(source, format) => (x.to_owned(), false),
            Kind::Scalar { source, format, .. } => {
                (format!("{}({x})", sdk_scalar(source, format)), false)
            }
            Kind::Enum { name, .. } => (
                format!("{}({}ToSDK({x}))", self.sdk_kind(kind), self.pb(name)?),
                false,
            ),
            Kind::Message { name, .. } => (format!("{}ToSDK({x})", self.pb(name)?), true),
            Kind::Timestamp => (format!("{x}.AsTime()"), false),
            Kind::Id {
                prefix,
                source,
                format,
            } if source == "integer" => (
                format!("bridgeID[{}]({prefix:?}, {x})", sdk_scalar(source, format)),
                true,
            ),
            Kind::Id { prefix, .. } => {
                self.import("strings", "");
                (format!("strings.TrimPrefix({x}, {prefix:?})"), false)
            }
            Kind::Unsupported => {
                return Err("a value that does not pair reached the renderer".into());
            }
        })
    }
}
