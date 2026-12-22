// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Where protoc-gen-go puts each proto file and what it calls each message.

use kiln_abi::google::protobuf::{DescriptorProto, FileDescriptorProto};
use std::collections::HashMap;

/// The Go package of a proto file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GoPackage {
    /// The import path, such as "example.com/gen/pet/v1".
    pub path: String,
    /// The package name, such as "petpb".
    pub name: String,
}

/// The Go packages of the request's files and the Go names of its messages.
#[derive(Debug, Default)]
pub struct GoTypes {
    packages: HashMap<String, GoPackage>,
    /// A proto file's package, such as "petstore.pet.v1".
    protos: HashMap<String, String>,
    /// The full name of a message or an enum to its file and its Go name.
    messages: HashMap<String, (String, String)>,
    /// An enum's full name to what its values' Go names start with.
    prefixes: HashMap<String, String>,
}

impl GoTypes {
    pub fn new(files: &[FileDescriptorProto]) -> Self {
        let mut out = GoTypes::default();
        for f in files {
            let option = f
                .options
                .as_ref()
                .map(|o| o.go_package().to_owned())
                .unwrap_or_default();
            if let Some(pkg) = parse(&option) {
                out.packages.insert(f.name().to_owned(), pkg);
            }
            out.protos
                .insert(f.name().to_owned(), f.package().to_owned());
            for m in &f.message_type {
                out.message(f.name(), f.package(), "", m);
            }
            for e in &f.enum_type {
                let full = if f.package().is_empty() {
                    e.name().to_owned()
                } else {
                    format!("{}.{}", f.package(), e.name())
                };
                out.prefixes.insert(full.clone(), e.name().to_owned());
                out.messages
                    .insert(full, (f.name().to_owned(), e.name().to_owned()));
            }
        }
        out
    }

    fn message(&mut self, file: &str, scope: &str, outer: &str, m: &DescriptorProto) {
        let full = if scope.is_empty() {
            m.name().to_owned()
        } else {
            format!("{scope}.{}", m.name())
        };
        let ident = if outer.is_empty() {
            m.name().to_owned()
        } else {
            format!("{outer}_{}", m.name())
        };
        for inner in &m.nested_type {
            self.message(file, &full, &ident, inner);
        }
        for e in &m.enum_type {
            self.prefixes
                .insert(format!("{full}.{}", e.name()), ident.clone());
            self.messages.insert(
                format!("{full}.{}", e.name()),
                (file.to_owned(), format!("{ident}_{}", e.name())),
            );
        }
        self.messages.insert(full, (file.to_owned(), ident));
    }

    /// What the Go names of an enum's values start with: the enum's own
    /// name, or for an enum inside a message, the message's.
    pub fn prefix(&self, full: &str) -> Result<&str, String> {
        self.prefixes
            .get(full)
            .map(String::as_str)
            .ok_or_else(|| format!("no enum {full} in the request"))
    }

    /// The Go package of a proto file. It is an error when the file has no
    /// go_package option, since nothing else says where its Go code is.
    pub fn package(&self, file: &str) -> Result<&GoPackage, String> {
        self.packages.get(file).ok_or_else(|| {
            format!("{file} has no go_package option: add one (onramp writes it with --go-module)")
        })
    }

    /// The Go package of a file's bridge code: beside the protos' own, as
    /// protoc-gen-service puts its "svc" package.
    pub fn bridge(&self, file: &str) -> Result<GoPackage, String> {
        let pb = self.package(file)?;
        Ok(GoPackage {
            path: format!("{}/{}bridge", pb.path, pb.name),
            name: format!("{}bridge", pb.name),
        })
    }

    /// The Go package that protoc-gen-service writes for a file, under the
    /// Go module it was given.
    pub fn service(&self, file: &str, module: &str) -> Result<GoPackage, String> {
        let pb = self.package(file)?;
        let proto = self
            .protos
            .get(file)
            .map(|p| p.replace('.', "/"))
            .unwrap_or_default();
        Ok(GoPackage {
            path: format!("{module}/{proto}/{}svc", pb.name),
            name: format!("{}svc", pb.name),
        })
    }

    /// The proto package of a file, such as "petstore.pet.v1".
    pub fn proto_package(&self, file: &str) -> &str {
        self.protos
            .get(file)
            .map(String::as_str)
            .unwrap_or_default()
    }

    /// The proto file and the Go name of a message or an enum. A name that
    /// is not written as the style guide asks is an error, since
    /// protoc-gen-go would rewrite it.
    pub fn ident(&self, message: &str) -> Result<(&str, &str), String> {
        let (file, ident) = self
            .messages
            .get(message)
            .ok_or_else(|| format!("no message or enum {message} in the request"))?;
        let plain = ident
            .split('_')
            .all(|part| part.starts_with(|c: char| c.is_ascii_uppercase()));
        if !plain {
            return Err(format!(
                "the Go name of {message} needs protoc-gen-go's naming rule"
            ));
        }
        Ok((file, ident))
    }
}

/// Reads a go_package option: "path" or "path;name".
fn parse(option: &str) -> Option<GoPackage> {
    if option.is_empty() {
        return None;
    }
    let (path, name) = match option.split_once(';') {
        Some((path, name)) => (path, name.to_owned()),
        None => (
            option,
            option.rsplit('/').next().unwrap_or_default().to_owned(),
        ),
    };
    let name = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    Some(GoPackage {
        path: path.to_owned(),
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_package_option() {
        let p = parse("example.com/gen/pet/v1;petpb").unwrap();
        assert_eq!(
            (p.path.as_str(), p.name.as_str()),
            ("example.com/gen/pet/v1", "petpb")
        );
        assert_eq!(parse("example.com/gen/pet-v1").unwrap().name, "pet_v1");
        assert_eq!(parse(""), None);
    }
}
