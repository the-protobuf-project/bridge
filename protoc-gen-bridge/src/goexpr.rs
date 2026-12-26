// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Go expressions that convert one value between the protos and the SDK.

use crate::gonames::{pb_scalar, sdk, sdk_enum, sdk_param, sdk_scalar};
use crate::goscope::Scope;
use crate::model::{Home, Kind};

type Res<T> = Result<T, String>;

impl Scope<'_> {
    /// The SDK's Go type of one value of this kind.
    pub fn sdk_kind(&mut self, kind: &Kind) -> String {
        match kind {
            Kind::Scalar { source, format, .. } | Kind::Id { source, format, .. } => {
                sdk_scalar(source, format).to_owned()
            }
            Kind::Enum {
                home: Home::Strings,
                ..
            } => sdk_enum(&Home::Strings),
            Kind::Enum { home, .. } => self.sdk_type(&sdk_enum(home)),
            Kind::Message { schema, .. } => self.sdk_type(&sdk(schema)),
            Kind::Timestamp => {
                self.import("time", "");
                "time.Time".into()
            }
            Kind::Date => {
                self.import("github.com/oapi-codegen/runtime/types", "");
                "types.Date".into()
            }
            Kind::Either {
                op,
                param,
                component,
                ..
            } => self.sdk_type(&sdk_param(op, param, component)),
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
            Kind::Either { .. } | Kind::Date => {
                return Err("a union or a date is never read".into());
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
            Kind::Date => {
                let (day, ty) = (self.helper("Day"), self.sdk_kind(kind));
                let parts = format!("{x}.GetYear(), {x}.GetMonth(), {x}.GetDay()");
                (format!("{day}[{ty}]({parts})"), true)
            }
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
            Kind::Either { branch, .. } => {
                let (either, ty) = (self.helper("Either"), self.sdk_kind(kind));
                let from = ty.rsplit('.').next().unwrap_or_default();
                (format!("{either}({x}, (*{ty}).From{from}{branch})"), true)
            }
            Kind::Unsupported => {
                return Err("a value that does not pair reached the renderer".into());
            }
        })
    }
}
