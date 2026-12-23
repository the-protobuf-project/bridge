// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Go expressions that convert one value between the protos and the SDK,
//! and the imports they need.

use crate::gonames::{pb_scalar, sdk, sdk_enum, sdk_scalar};
use crate::gotype::GoTypes;
use crate::model::Kind;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;

/// What a run generates against.
pub struct Target<'a> {
    pub types: &'a GoTypes,
    /// The import path of the SDK.
    pub sdk: &'a str,
    /// The import path of the shared helpers package, bridgex.
    pub helpers: &'a str,
    /// The Go module of protoc-gen-service's output, or "" for none.
    pub service: &'a str,
}

/// The Go file being written: its proto file, and what it imports so far.
pub struct Scope<'a> {
    pub types: &'a GoTypes,
    pub file: &'a str,
    sdk: &'a str,
    helpers: &'a str,
    /// Import path and alias ("" for none).
    pub imports: BTreeSet<(String, String)>,
}

impl<'a> Scope<'a> {
    pub fn new(t: &Target<'a>, file: &'a str) -> Self {
        Scope {
            types: t.types,
            file,
            sdk: t.sdk,
            helpers: t.helpers,
            imports: BTreeSet::new(),
        }
    }

    /// A function of the shared helpers package, qualified.
    pub fn helper(&mut self, name: &str) -> String {
        self.import(self.helpers, "");
        format!("bridgex.{name}")
    }

    /// The name that a message's or an enum's converters start with,
    /// qualified when they are in another bridge package than this file.
    pub fn conv(&mut self, full: &str) -> Res<String> {
        let (file, ident) = self.types.ident(full)?;
        let (here, there) = (self.types.bridge(self.file)?, self.types.bridge(file)?);
        if here.path == there.path {
            return Ok(ident.to_owned());
        }
        self.import(&there.path, "");
        Ok(format!("{}.{ident}", there.name))
    }

    pub fn import(&mut self, path: &str, alias: &str) {
        self.imports.insert((path.to_owned(), alias.to_owned()));
    }

    /// A type of the SDK, qualified by its package: the last part of its path.
    pub fn sdk_type(&mut self, name: &str) -> String {
        self.import(self.sdk, "");
        format!("{}.{name}", self.sdk.rsplit('/').next().unwrap_or_default())
    }

    /// The Go name of a message or an enum, qualified by its package.
    pub fn pb(&mut self, full: &str) -> Res<String> {
        let (file, ident) = self.types.ident(full)?;
        let there = self.types.package(file)?;
        let (path, name) = (there.path.clone(), there.name.clone());
        self.import(&path, "");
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
            Kind::Enum { name, .. } => format!("{}FromSDK(string({x}))", self.conv(name)?),
            Kind::Message { name, .. } => match ptr {
                Some(p) => format!("{}FromSDK({p})", self.conv(name)?),
                None => format!("{}FromSDK(&{x})", self.conv(name)?),
            },
            Kind::Timestamp => {
                self.import("google.golang.org/protobuf/types/known/timestamppb", "");
                format!("timestamppb.New({x})")
            }
            Kind::Id {
                prefix, property, ..
            } if !property.is_empty() => {
                self.import("fmt", "");
                let of = ptr.unwrap_or(x);
                format!("fmt.Sprint({prefix:?}, {of}.{})", sdk(property))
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
            Kind::Enum { name, .. } => {
                let (word, ty) = (self.helper("Word"), self.sdk_kind(kind));
                (
                    format!("{word}[{ty}]({}ToSDK({x}))", self.conv(name)?),
                    true,
                )
            }
            Kind::Message { name, .. } => (format!("{}ToSDK({x})", self.conv(name)?), true),
            Kind::Timestamp => (format!("{x}.AsTime()"), false),
            Kind::Id { property, .. } if !property.is_empty() => {
                return Err("a name made from a whole resource is never written".into());
            }
            Kind::Id {
                prefix,
                source,
                format,
                ..
            } if source == "integer" => {
                let ty = sdk_scalar(source, format);
                let call = match prefix.as_str() {
                    "" => format!("{}[{ty}]({x})", self.helper("Page")),
                    _ => format!("{}[{ty}]({prefix:?}, {x})", self.helper("ID")),
                };
                (call, true)
            }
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
