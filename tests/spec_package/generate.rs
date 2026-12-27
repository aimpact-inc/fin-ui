//! Projects the Rust snapshot contract into `packages/fin-ui-spec`.
//!
//! The shape comes from the source of the types themselves, read as NSH's `JsObject` and `PropEnum` derives read
//! it: every public `JsObject` struct, `PropEnum` enum and type alias in `src/cards/spec`, `Locale`, the Sankey's
//! `FlowTone`, and the widget components of `FinanceComponent` / `OwnedFinanceItem` in `src/exports.rs`. The value
//! bounds and cross-field rules come from `fin_ui::cards::spec::contract::CONTRACTS` and the limits from
//! `fin_ui::cards::spec::LIMITS`. Anything this reader does not recognize fails the test rather than guessing.

use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::path::Path;

use fin_ui::cards::spec::LIMITS;
use fin_ui::cards::spec::contract::{CONTRACTS, Check, FLOW_TOLERANCE, Format, Order, Rule};
use serde_json::{Map, Value, json};
use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Fields, GenericArgument, Item, LitStr, PathArguments, Token, Type};

/// The command that rewrites the package from the Rust spec.
pub const REGEN: &str = "FIN_UI_BLESS=1 cargo test --test spec_package";

const HEADER: &str = "Generated from src/cards/spec by `FIN_UI_BLESS=1 cargo test --test spec_package`. Do not edit.";

/// The largest integer a JS number holds exactly.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// A member's type as it crosses to JS.
#[derive(Debug, Clone)]
pub enum Ty {
    Str,
    Num,
    /// A non-negative integer up to this.
    Int(u64),
    Bool,
    /// Null or the inner value (inside an array, record or tuple).
    Nullable(Box<Ty>),
    Array(Box<Ty>),
    Record(Box<Ty>),
    Tuple(Vec<Ty>),
    Named(String),
}

/// Whether a member must be present and whether it may be null.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    Required,
    /// Present, and null when it has no value.
    Nullable,
    /// Absent when it has no value.
    Optional,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub wire: String,
    pub doc: String,
    pub ty: Ty,
    pub presence: Presence,
}

#[derive(Debug, Clone)]
pub enum Kind {
    Struct { exact: bool, fields: Vec<Field> },
    Enum(Vec<(String, String)>),
    Alias(Ty),
}

#[derive(Debug, Clone)]
pub struct Def {
    pub name: String,
    pub doc: String,
    pub kind: Kind,
}

/// A widget component: its wire name, props type and snapshot type.
#[derive(Debug, Clone)]
pub struct Component {
    pub wire: String,
    pub props: String,
    pub snapshot: String,
}

/// The contract as read from the source.
pub struct Spec {
    pub defs: Vec<Def>,
    pub components: Vec<Component>,
}

impl Spec {
    /// Reads the crate at `root`.
    pub fn read(root: &Path) -> Self {
        let mut defs = Vec::new();
        let mut files: Vec<_> = std::fs::read_dir(root.join("src/cards/spec"))
            .expect("src/cards/spec is readable")
            .map(|entry| entry.expect("a directory entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect();
        files.sort();
        for path in &files {
            for item in parse(path).items {
                if let Some(def) = def_of(&item) {
                    defs.push(def);
                }
            }
        }
        let locale = parse(&root.join("src/base/locale.rs"));
        defs.push(def_of(named_item(&locale, "Locale")).expect("`Locale` is a public `PropEnum`"));
        let sankey = parse(&root.join("src/charts/sankey.rs"));
        defs.push(
            def_of(named_item(&sankey, "FlowTone")).expect("`FlowTone` is a public `PropEnum`"),
        );

        let exports = parse(&root.join("src/exports.rs"));
        let component = def_of(named_item(&exports, "FinanceComponent"))
            .expect("`FinanceComponent` is a public `PropEnum`");
        let Kind::Enum(variants) = &component.kind else {
            unreachable!("def_of reads a PropEnum as an enum")
        };
        let idents = variant_idents(named_item(&exports, "FinanceComponent"));
        let items = owned_items(named_item(&exports, "OwnedFinanceItem"));
        assert_eq!(
            idents,
            items
                .iter()
                .map(|(ident, ..)| ident.clone())
                .collect::<Vec<_>>(),
            "`FinanceComponent` and `OwnedFinanceItem` in src/exports.rs must list the same components in the same order"
        );
        let components = variants
            .iter()
            .zip(items)
            .map(|((wire, _), (_, props, snapshot))| Component {
                wire: wire.clone(),
                props,
                snapshot,
            })
            .collect();
        defs.push(component);

        let spec = Self { defs, components };
        spec.check_names();
        spec
    }

    fn def(&self, name: &str) -> &Def {
        self.defs
            .iter()
            .find(|def| def.name == name)
            .unwrap_or_else(|| panic!("`{name}` is not a contract type"))
    }

    /// Every name is defined once and every named type, component type and contract entry is defined.
    fn check_names(&self) {
        let mut seen = BTreeSet::new();
        for def in &self.defs {
            assert!(seen.insert(&def.name), "`{}` is defined twice", def.name);
        }
        let mut used = Vec::new();
        for def in &self.defs {
            match &def.kind {
                Kind::Struct { fields, .. } => {
                    fields.iter().for_each(|f| names_in(&f.ty, &mut used))
                }
                Kind::Alias(ty) => names_in(ty, &mut used),
                Kind::Enum(_) => {}
            }
        }
        for component in &self.components {
            used.push(component.props.clone());
            used.push(component.snapshot.clone());
        }
        used.extend(CONTRACTS.iter().map(|contract| contract.name.to_owned()));
        for name in used {
            assert!(
                seen.contains(&name),
                "`{name}` is used but is not a public `JsObject`, `PropEnum` or type alias in src/cards/spec"
            );
        }
        let mut contracts = BTreeSet::new();
        for contract in CONTRACTS {
            assert!(
                contracts.insert(contract.name),
                "`{}` has two contracts",
                contract.name
            );
            assert!(
                matches!(self.def(contract.name).kind, Kind::Struct { .. }),
                "the contract of `{}` must be on a struct",
                contract.name
            );
        }
    }

    /// Every generated file, by its path in the package.
    pub fn files(&self) -> Vec<(&'static str, String)> {
        let schema = self.schema();
        let json = serde_json::to_string_pretty(&schema).expect("the schema serializes") + "\n";
        vec![
            ("schema.json", json),
            ("contract.js", self.module(&schema)),
            ("contract.d.ts", self.declarations()),
        ]
    }

    // JSON Schema

    fn schema(&self) -> Value {
        let mut defs = Map::new();
        for def in &self.defs {
            defs.insert(def.name.clone(), self.def_schema(def));
        }
        let components: Map<String, Value> = self
            .components
            .iter()
            .map(|c| {
                (
                    c.wire.clone(),
                    json!({ "props": c.props, "snapshot": c.snapshot }),
                )
            })
            .collect();
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$comment": HEADER,
            "title": "fin-ui finance snapshot contract",
            "x-fin-ui-components": components,
            "$defs": defs,
        })
    }

    fn def_schema(&self, def: &Def) -> Value {
        let mut schema = match &def.kind {
            Kind::Enum(variants) => json!({
                "type": "string",
                "enum": variants.iter().map(|(wire, _)| wire.clone()).collect::<Vec<_>>(),
            }),
            Kind::Alias(ty) => self.build(ty, Vec::new()),
            Kind::Struct { exact, fields } => {
                let contract = CONTRACTS.iter().find(|c| c.name == def.name);
                let mut checks: Vec<(VecDeque<String>, Check)> = contract
                    .map(|c| {
                        c.checks
                            .iter()
                            .map(|(path, check)| (segments(path), *check))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut properties = Map::new();
                let mut required = Vec::new();
                for field in fields {
                    let mine: Vec<_> = checks
                        .iter()
                        .filter(|(path, _)| path[0] == field.wire)
                        .map(|(path, check)| (path.iter().skip(1).cloned().collect(), *check))
                        .collect();
                    checks.retain(|(path, _)| path[0] != field.wire);
                    let inner = self.build(&field.ty, mine);
                    let mut property = if field.presence == Presence::Nullable {
                        json!({ "anyOf": [inner, { "type": "null" }] })
                    } else {
                        inner
                    };
                    if !field.doc.is_empty() {
                        property["description"] = json!(field.doc);
                    }
                    properties.insert(field.wire.clone(), property);
                    if field.presence != Presence::Optional {
                        required.push(json!(field.wire));
                    }
                }
                if let Some((path, _)) = checks.first() {
                    panic!("`{}` has no member `{}`", def.name, path[0]);
                }
                let mut schema = json!({
                    "type": "object",
                    "properties": properties,
                    "required": required,
                });
                if *exact {
                    schema["additionalProperties"] = json!(false);
                }
                if let Some(contract) = contract
                    && !contract.rules.is_empty()
                {
                    let rules: Vec<Value> = contract
                        .rules
                        .iter()
                        .map(|rule| self.rule(&def.name, rule))
                        .collect();
                    schema["x-fin-ui-rules"] = Value::Array(rules);
                }
                schema
            }
        };
        let doc = full_doc(def);
        if !doc.is_empty() {
            schema["description"] = json!(doc);
        }
        schema
    }

    /// The schema of `ty`, with the `checks` whose remaining paths start at it.
    fn build(&self, ty: &Ty, checks: Vec<(VecDeque<String>, Check)>) -> Value {
        if let Ty::Nullable(inner) = ty {
            // A bound applies to the value, not to the null in its place.
            return json!({ "anyOf": [self.build(inner, checks), { "type": "null" }] });
        }
        let (here, below): (Vec<_>, Vec<_>) =
            checks.into_iter().partition(|(path, _)| path.is_empty());
        let mut schema = match ty {
            Ty::Str => json!({ "type": "string" }),
            Ty::Num => json!({ "type": "number" }),
            Ty::Int(max) => json!({ "type": "integer", "minimum": 0, "maximum": max }),
            Ty::Bool => json!({ "type": "boolean" }),
            Ty::Nullable(_) => unreachable!("handled above"),
            Ty::Array(item) => {
                json!({ "type": "array", "items": self.build(item, step(below, ty, |seg| seg == "*")) })
            }
            Ty::Record(value) => json!({
                "type": "object",
                "additionalProperties": self.build(value, step(below, ty, |seg| seg == "*")),
            }),
            Ty::Tuple(items) => {
                let mut below = below;
                let prefix: Vec<Value> = items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let at = index.to_string();
                        let (mine, rest): (Vec<_>, Vec<_>) =
                            below.drain(..).partition(|(path, _)| path[0] == at);
                        below = rest;
                        self.build(
                            item,
                            mine.into_iter()
                                .map(|(mut path, check)| {
                                    path.pop_front();
                                    (path, check)
                                })
                                .collect(),
                        )
                    })
                    .collect();
                if let Some((path, _)) = below.first() {
                    panic!("a tuple of {} has no position `{}`", items.len(), path[0]);
                }
                json!({
                    "type": "array",
                    "prefixItems": prefix,
                    "items": false,
                    "minItems": items.len(),
                    "maxItems": items.len(),
                })
            }
            Ty::Named(name) => {
                if below.is_empty() {
                    json!({ "$ref": format!("#/$defs/{name}") })
                } else if let Kind::Alias(target) = &self.def(name).kind {
                    // A bound inside an alias applies to this use only, so the alias is spelled out here.
                    self.build(target, below)
                } else {
                    panic!("a check reaches into `{name}`: put it on `{name}`'s own contract");
                }
            }
        };
        for (_, check) in here {
            apply(&mut schema, ty, &check);
        }
        schema
    }

    // Rules

    /// The rule as the validator reads it, after checking that its paths exist on `owner`.
    fn rule(&self, owner: &str, rule: &Rule) -> Value {
        let path = |path: &str| {
            self.resolve(owner, path);
        };
        let under = |items: &str, key: &str| {
            if key.is_empty() {
                path(&format!("{items}/*"));
            } else {
                path(&format!("{items}/*/{key}"));
            }
        };
        match *rule {
            Rule::Unique { items, key } => {
                path(items);
                key.iter().for_each(|k| under(items, k));
                json!({ "rule": "unique", "items": items, "key": key })
            }
            Rule::Distinct { members, key } => {
                for member in members {
                    path(member);
                    key.iter().for_each(|k| path(&format!("{member}/{k}")));
                }
                json!({ "rule": "distinct", "members": members, "key": key })
            }
            Rule::ExactKeys { record, ids } => {
                path(record);
                path(ids);
                json!({ "rule": "exactKeys", "record": record, "ids": ids })
            }
            Rule::Ordered { items, key, order } => {
                under(items, key);
                let order = match order {
                    Order::StrictlyAscending => "strictlyAscending",
                    Order::Ascending => "ascending",
                    Order::Descending => "descending",
                };
                json!({ "rule": "ordered", "items": items, "key": key, "order": order })
            }
            Rule::Aligned { items, with, each } => {
                path(items);
                path(with);
                json!({ "rule": "aligned", "items": items, "with": with, "each": each })
            }
            Rule::PositiveFirst { items } => {
                path(items);
                json!({ "rule": "positiveFirst", "items": items })
            }
            Rule::NotSingle { items } => {
                path(items);
                json!({ "rule": "notSingle", "items": items })
            }
            Rule::NullWithout { when, then } => {
                path(when);
                path(then);
                json!({ "rule": "nullWithout", "when": when, "then": then })
            }
            Rule::MemberOf { value, of } => {
                path(value);
                path(of);
                json!({ "rule": "memberOf", "value": value, "of": of })
            }
            Rule::IndexOf { index, items } => {
                path(index);
                path(items);
                json!({ "rule": "indexOf", "index": index, "items": items })
            }
            Rule::Scale { kinds } => {
                path(kinds);
                path("unit");
                path("currency");
                json!({ "rule": "scale", "kinds": kinds })
            }
            Rule::CompanyScale { single_currency } => {
                path("metrics/*/kind");
                path("companies/*/currency");
                path("unit");
                json!({ "rule": "companyScale", "singleCurrency": single_currency })
            }
            Rule::Requires {
                when,
                is,
                then,
                must,
            } => {
                path(when);
                path(then);
                json!({ "rule": "requires", "when": when, "is": is, "then": then, "must": must })
            }
            Rule::OnlyWhen { fields, when, is } => {
                for field in fields {
                    assert_eq!(
                        self.member(owner, field).presence,
                        Presence::Optional,
                        "`{owner}.{field}` must be optional to be allowed only sometimes"
                    );
                }
                path(when);
                json!({ "rule": "onlyWhen", "fields": fields, "when": when, "is": is })
            }
            Rule::NullPointers { record } => {
                path(record);
                json!({ "rule": "nullPointers", "record": record })
            }
            Rule::OneOf { members } => {
                for member in members {
                    assert_eq!(
                        self.member(owner, member).presence,
                        Presence::Optional,
                        "`{owner}.{member}` must be optional to be one of several"
                    );
                }
                json!({ "rule": "oneOf", "members": members })
            }
            Rule::Absent { paths } => {
                paths.iter().for_each(|p| path(p));
                json!({ "rule": "absent", "paths": paths })
            }
            Rule::PointerKeys { record, paths } => {
                path(record);
                paths.iter().for_each(|p| path(p));
                json!({ "rule": "pointerKeys", "record": record, "paths": paths })
            }
            Rule::Flow { links } => {
                for member in ["source", "target", "value"] {
                    under(links, member);
                }
                json!({ "rule": "flow", "links": links, "tolerance": FLOW_TOLERANCE })
            }
        }
    }

    fn member(&self, owner: &str, wire: &str) -> &Field {
        let Kind::Struct { fields, .. } = &self.def(owner).kind else {
            panic!("`{owner}` has no members");
        };
        fields
            .iter()
            .find(|field| field.wire == wire)
            .unwrap_or_else(|| panic!("`{owner}` has no member `{wire}`"))
    }

    /// The type at `path` from `owner`'s object.
    fn resolve(&self, owner: &str, path: &str) -> Ty {
        let mut ty = Ty::Named(owner.to_owned());
        for segment in path.split('/') {
            ty = loop {
                match ty {
                    Ty::Nullable(inner) => ty = *inner,
                    Ty::Named(name) => match &self.def(&name).kind {
                        Kind::Alias(target) => ty = target.clone(),
                        Kind::Struct { .. } => break self.member(&name, segment).ty.clone(),
                        Kind::Enum(_) => {
                            panic!("`{path}` from `{owner}` reaches into the enum `{name}`")
                        }
                    },
                    Ty::Array(item) | Ty::Record(item) if segment == "*" => break *item,
                    Ty::Tuple(items) if segment.parse::<usize>().is_ok_and(|i| i < items.len()) => {
                        break items[segment.parse::<usize>().expect("checked")].clone();
                    }
                    other => {
                        panic!("`{path}` from `{owner}`: `{segment}` does not apply to {other:?}")
                    }
                }
            };
        }
        ty
    }

    // contract.js

    fn module(&self, schema: &Value) -> String {
        let mut out = format!("/* @ts-self-types=\"./contract.d.ts\" */\n// {HEADER}\n\n");
        out += "/** JSON Schema (2020-12) of every contract type, with fin-ui's cross-field rules as `x-fin-ui-rules`. */\n";
        let _ = writeln!(
            out,
            "export const schema = {};\n",
            serde_json::to_string_pretty(schema).expect("the schema serializes")
        );
        out += "/** The finance widget components, in fin-ui's order. */\n";
        let names: Vec<String> = self
            .components
            .iter()
            .map(|c| format!("{:?}", c.wire))
            .collect();
        let _ = writeln!(
            out,
            "export const FINANCE_COMPONENTS = Object.freeze([{}]);\n",
            names.join(", ")
        );
        out += "/** fin-ui's finance data and rendering bounds. */\nexport const FIN_UI_LIMITS = Object.freeze({\n";
        for (name, value, doc) in LIMITS {
            let _ = writeln!(out, "{}  {name}: {value},", js_doc(doc.trim(), "  "));
        }
        out += "});\n";
        out
    }

    // contract.d.ts

    fn declarations(&self) -> String {
        let mut out = format!("// {HEADER}\n");
        for def in &self.defs {
            out.push('\n');
            out += &js_doc(&full_doc(def), "");
            match &def.kind {
                Kind::Enum(variants) => {
                    let union: Vec<String> = variants
                        .iter()
                        .map(|(wire, _)| format!("{wire:?}"))
                        .collect();
                    let _ = writeln!(out, "export type {} = {};", def.name, union.join(" | "));
                }
                Kind::Alias(ty) => {
                    let _ = writeln!(out, "export type {} = {};", def.name, ts(ty));
                }
                Kind::Struct { fields, .. } => {
                    let _ = writeln!(out, "export interface {} {{", def.name);
                    for field in fields {
                        out += &js_doc(&field.doc, "  ");
                        let (mark, ty) = match field.presence {
                            Presence::Required => ("", ts(&field.ty)),
                            Presence::Nullable => ("", format!("{} | null", ts(&field.ty))),
                            Presence::Optional => ("?", ts(&field.ty)),
                        };
                        let _ = writeln!(out, "  {}{mark}: {ty};", property_name(&field.wire));
                    }
                    out += "}\n";
                }
            }
        }
        out += "\n/** The snapshot each finance widget component renders. */\nexport interface FinanceSnapshotMap {\n";
        for c in &self.components {
            let _ = writeln!(out, "  {}: {};", c.wire, c.snapshot);
        }
        out += "}\n\n/** The display props of each finance widget component. */\nexport interface FinancePropsMap {\n";
        for c in &self.components {
            let _ = writeln!(out, "  {}: {};", c.wire, c.props);
        }
        out += "}\n\n/** Every contract type by name: what `validate` takes. */\nexport interface FinanceTypeMap {\n";
        let mut names: Vec<&str> = self.defs.iter().map(|def| def.name.as_str()).collect();
        names.sort_unstable();
        for name in names {
            let _ = writeln!(out, "  {name}: {name};");
        }
        out += "}\n\n/** JSON Schema (2020-12) of every contract type, with fin-ui's cross-field rules as `x-fin-ui-rules`. */\n";
        out += "export declare const schema: {\n  readonly $defs: { readonly [Name in keyof FinanceTypeMap]: object };\n";
        out += "  readonly \"x-fin-ui-components\": { readonly [C in FinanceComponent]: { readonly props: keyof FinanceTypeMap; readonly snapshot: keyof FinanceTypeMap } };\n";
        out += "  readonly [keyword: string]: unknown;\n};\n\n";
        out += "/** The finance widget components, in fin-ui's order. */\nexport declare const FINANCE_COMPONENTS: readonly FinanceComponent[];\n\n";
        out += "/** fin-ui's finance data and rendering bounds. */\nexport declare const FIN_UI_LIMITS: {\n";
        for (name, value, doc) in LIMITS {
            let _ = writeln!(
                out,
                "{}  readonly {name}: {value};",
                js_doc(doc.trim(), "  ")
            );
        }
        out += "};\n";
        out
    }
}

// Reading the source

fn parse(path: &Path) -> syn::File {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    syn::parse_file(&text).unwrap_or_else(|e| panic!("cannot parse {}: {e}", path.display()))
}

fn named_item<'a>(file: &'a syn::File, name: &str) -> &'a Item {
    file.items
        .iter()
        .find(|item| match item {
            Item::Enum(e) => e.ident == name,
            Item::Struct(s) => s.ident == name,
            _ => false,
        })
        .unwrap_or_else(|| panic!("`{name}` is not found where the generator reads it"))
}

fn is_public(vis: &syn::Visibility) -> bool {
    matches!(vis, syn::Visibility::Public(_))
}

fn derives(attrs: &[Attribute]) -> Vec<String> {
    let mut names = Vec::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        let paths = attr
            .parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .expect("a derive list");
        names.extend(
            paths
                .iter()
                .filter_map(|p| p.segments.last())
                .map(|s| s.ident.to_string()),
        );
    }
    names
}

/// The doc comment, one line per source line, without its leading space.
fn docs(attrs: &[Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        if let syn::Meta::NameValue(nv) = &attr.meta
            && let Expr::Lit(lit) = &nv.value
            && let syn::Lit::Str(s) = &lit.lit
        {
            let value = s.value();
            lines.push(
                value
                    .strip_prefix(' ')
                    .unwrap_or(&value)
                    .trim_end()
                    .to_owned(),
            );
        }
    }
    lines.join("\n").trim().to_owned()
}

#[derive(Default)]
struct PropAttr {
    rename: Option<String>,
    skip_none: bool,
    exact: bool,
}

fn prop_attr(attrs: &[Attribute], at: &str) -> PropAttr {
    let mut out = PropAttr::default();
    for attr in attrs.iter().filter(|a| a.path().is_ident("prop")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                out.rename = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("skip_none") {
                out.skip_none = true;
            } else if meta.path.is_ident("exact") {
                out.exact = true;
            } else {
                return Err(
                    meta.error("the spec package generator does not read this `prop` option")
                );
            }
            Ok(())
        })
        .unwrap_or_else(|e| panic!("{at}: {e}"));
    }
    out
}

/// A Rust name as NSH's derives write it in JS: `open_24h` is `open24h`, `r#type` is `type`, `SemiBold` is `semiBold`.
fn camel(name: &str) -> String {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let mut out = String::with_capacity(name.len());
    let mut upper = false;
    for (i, c) in name.chars().enumerate() {
        if c == '_' {
            upper = true;
        } else if i == 0 {
            out.push(c.to_ascii_lowercase());
        } else if upper {
            out.push(c.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

fn def_of(item: &Item) -> Option<Def> {
    match item {
        Item::Struct(s)
            if is_public(&s.vis) && derives(&s.attrs).iter().any(|d| d == "JsObject") =>
        {
            let name = s.ident.to_string();
            let Fields::Named(named) = &s.fields else {
                panic!("`{name}` must have named fields");
            };
            let fields = named
                .named
                .iter()
                .map(|field| {
                    let ident = field.ident.as_ref().expect("a named field").to_string();
                    let at = format!("{name}.{ident}");
                    let attr = prop_attr(&field.attrs, &at);
                    let ty = ty_of(&field.ty, &at);
                    let (ty, presence) = match (ty, attr.skip_none) {
                        (Ty::Nullable(inner), true) => (*inner, Presence::Optional),
                        (Ty::Nullable(inner), false) => (*inner, Presence::Nullable),
                        (_, true) => panic!("{at}: `skip_none` is for an `Option`"),
                        (ty, false) => (ty, Presence::Required),
                    };
                    Field {
                        wire: attr.rename.unwrap_or_else(|| camel(&ident)),
                        doc: docs(&field.attrs),
                        ty,
                        presence,
                    }
                })
                .collect();
            let exact = prop_attr(&s.attrs, &name).exact;
            Some(Def {
                doc: docs(&s.attrs),
                name,
                kind: Kind::Struct { exact, fields },
            })
        }
        Item::Enum(e) if is_public(&e.vis) && derives(&e.attrs).iter().any(|d| d == "PropEnum") => {
            let name = e.ident.to_string();
            let variants = e
                .variants
                .iter()
                .map(|v| {
                    assert!(
                        matches!(v.fields, Fields::Unit),
                        "`{name}::{}` must be a unit variant",
                        v.ident
                    );
                    let attr = prop_attr(&v.attrs, &format!("{name}::{}", v.ident));
                    (
                        attr.rename.unwrap_or_else(|| camel(&v.ident.to_string())),
                        docs(&v.attrs),
                    )
                })
                .collect();
            Some(Def {
                doc: docs(&e.attrs),
                name,
                kind: Kind::Enum(variants),
            })
        }
        Item::Type(t) if is_public(&t.vis) => {
            let name = t.ident.to_string();
            assert!(t.generics.params.is_empty(), "`{name}` must not be generic");
            Some(Def {
                doc: docs(&t.attrs),
                kind: Kind::Alias(ty_of(&t.ty, &name)),
                name,
            })
        }
        _ => None,
    }
}

fn ty_of(ty: &Type, at: &str) -> Ty {
    let Type::Path(path) = ty else {
        panic!("{at}: the generator reads only named types");
    };
    let last = path.path.segments.last().expect("a type name");
    let args: Vec<&Type> = match &last.arguments {
        PathArguments::None => Vec::new(),
        PathArguments::AngleBracketed(list) => list
            .args
            .iter()
            .map(|arg| match arg {
                GenericArgument::Type(ty) => ty,
                _ => panic!("{at}: only type arguments are read"),
            })
            .collect(),
        PathArguments::Parenthesized(_) => panic!("{at}: function types are not data"),
    };
    let one = || {
        assert_eq!(args.len(), 1, "{at}: `{}` takes one type", last.ident);
        ty_of(args[0], at)
    };
    match (last.ident.to_string().as_str(), args.len()) {
        ("SharedString" | "String", 0) => Ty::Str,
        ("f64" | "f32", 0) => Ty::Num,
        ("u8", 0) => Ty::Int(u8::MAX.into()),
        ("u16", 0) => Ty::Int(u16::MAX.into()),
        ("u32", 0) => Ty::Int(u32::MAX.into()),
        ("u64" | "usize", 0) => Ty::Int(MAX_SAFE_INTEGER),
        ("bool", 0) => Ty::Bool,
        ("Option", _) => Ty::Nullable(Box::new(one())),
        ("Vec", _) => Ty::Array(Box::new(one())),
        ("Record", _) => Ty::Record(Box::new(one())),
        ("InContext", 2) => Ty::Tuple(args.iter().map(|ty| ty_of(ty, at)).collect()),
        (name, 0) if name.starts_with(|c: char| c.is_ascii_uppercase()) => {
            Ty::Named(name.to_owned())
        }
        (name, _) => panic!("{at}: the generator does not read `{name}`"),
    }
}

fn variant_idents(item: &Item) -> Vec<String> {
    let Item::Enum(e) = item else {
        panic!("`FinanceComponent` must be an enum");
    };
    e.variants.iter().map(|v| v.ident.to_string()).collect()
}

/// `OwnedFinanceItem`'s variants: `(ident, props type, snapshot type)`.
fn owned_items(item: &Item) -> Vec<(String, String, String)> {
    let Item::Enum(e) = item else {
        panic!("`OwnedFinanceItem` must be an enum");
    };
    e.variants
        .iter()
        .map(|v| {
            let at = format!("OwnedFinanceItem::{}", v.ident);
            let Fields::Unnamed(fields) = &v.fields else {
                panic!("{at} must be `(Props, Snapshot)`");
            };
            let types: Vec<String> = fields
                .unnamed
                .iter()
                .map(|f| match ty_of(&f.ty, &at) {
                    Ty::Named(name) => name,
                    other => panic!("{at}: expected a named type, found {other:?}"),
                })
                .collect();
            let [props, snapshot] = <[String; 2]>::try_from(types)
                .unwrap_or_else(|_| panic!("{at} must be `(Props, Snapshot)`"));
            (v.ident.to_string(), props, snapshot)
        })
        .collect()
}

fn names_in(ty: &Ty, out: &mut Vec<String>) {
    match ty {
        Ty::Named(name) => out.push(name.clone()),
        Ty::Nullable(inner) | Ty::Array(inner) | Ty::Record(inner) => names_in(inner, out),
        Ty::Tuple(items) => items.iter().for_each(|item| names_in(item, out)),
        Ty::Str | Ty::Num | Ty::Int(_) | Ty::Bool => {}
    }
}

// Writing

fn segments(path: &str) -> VecDeque<String> {
    path.split('/').map(str::to_owned).collect()
}

/// The checks that continue past `ty` through a segment `matches` accepts, with that segment taken off.
fn step(
    checks: Vec<(VecDeque<String>, Check)>,
    ty: &Ty,
    matches: impl Fn(&str) -> bool,
) -> Vec<(VecDeque<String>, Check)> {
    checks
        .into_iter()
        .map(|(mut path, check)| {
            let segment = path.pop_front().expect("a remaining path");
            assert!(matches(&segment), "`{segment}` does not apply to {ty:?}");
            (path, check)
        })
        .collect()
}

fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() <= MAX_SAFE_INTEGER as f64 {
        json!(n as i64)
    } else {
        json!(n)
    }
}

fn apply(schema: &mut Value, ty: &Ty, check: &Check) {
    let numeric = matches!(ty, Ty::Num | Ty::Int(_));
    let fits = match check {
        Check::Chars { .. } | Check::Format(_) | Check::NonEmpty => matches!(ty, Ty::Str),
        Check::Items { .. } => matches!(ty, Ty::Array(_)),
        Check::KeyChars { .. } => matches!(ty, Ty::Record(_)),
        Check::Between(..) | Check::AtLeast(_) | Check::Positive => numeric,
    };
    assert!(fits, "{check:?} does not apply to {ty:?}");
    let object = schema.as_object_mut().expect("a schema object");
    let mut lower = |n: f64| {
        let current = object
            .get("minimum")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NEG_INFINITY);
        object.insert("minimum".into(), number(n.max(current)));
    };
    match *check {
        Check::Chars { min, max } => {
            if min > 0 {
                object.insert("minLength".into(), json!(min));
            }
            object.insert("maxLength".into(), json!(max));
        }
        Check::NonEmpty => {
            object.insert("minLength".into(), json!(1));
        }
        Check::Format(format) => {
            let (name, pattern) = match format {
                Format::Date => (Some("date"), r"^\d{4}-\d{2}-\d{2}$"),
                Format::DateTime => (Some("date-time"), r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$"),
                Format::DateOrDateTime => (
                    Some("date-or-date-time"),
                    r"^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}Z)?$",
                ),
                Format::Currency => (None, "^[A-Z]{3}$"),
                Format::Digits => (None, r"^(\d{1,3}(,\d{3})+|\d+)(\.\d+)?$"),
                Format::WebAddress => (None, r"^https?://[^\s/?#@]+([/?#]\S*)?$"),
                Format::Sha256 => (None, "^[0-9a-f]{64}$"),
            };
            if let Some(name) = name {
                object.insert("format".into(), json!(name));
            }
            object.insert("pattern".into(), json!(pattern));
        }
        Check::Items { min, max } => {
            if min > 0 {
                object.insert("minItems".into(), json!(min));
            }
            object.insert("maxItems".into(), json!(max));
        }
        Check::KeyChars { min, max } => {
            let mut names = json!({ "maxLength": max });
            if min > 0 {
                names["minLength"] = json!(min);
            }
            object.insert("propertyNames".into(), names);
        }
        Check::Between(min, max) => {
            lower(min);
            let current = object
                .get("maximum")
                .and_then(Value::as_f64)
                .unwrap_or(f64::INFINITY);
            object.insert("maximum".into(), number(max.min(current)));
        }
        Check::AtLeast(min) => lower(min),
        Check::Positive => {
            object.insert("exclusiveMinimum".into(), json!(0));
        }
    }
}

fn full_doc(def: &Def) -> String {
    let Kind::Enum(variants) = &def.kind else {
        return def.doc.clone();
    };
    let documented: Vec<String> = variants
        .iter()
        .filter(|(_, doc)| !doc.is_empty())
        .map(|(wire, doc)| format!("- `{wire}`: {}", doc.replace('\n', " ")))
        .collect();
    match (def.doc.is_empty(), documented.is_empty()) {
        (_, true) => def.doc.clone(),
        (true, false) => documented.join("\n"),
        (false, false) => format!("{}\n\n{}", def.doc, documented.join("\n")),
    }
}

fn js_doc(doc: &str, indent: &str) -> String {
    if doc.is_empty() {
        return String::new();
    }
    let doc = doc.replace("*/", "*\\/");
    if !doc.contains('\n') {
        return format!("{indent}/** {doc} */\n");
    }
    let mut out = format!("{indent}/**\n");
    for line in doc.lines() {
        if line.is_empty() {
            let _ = writeln!(out, "{indent} *");
        } else {
            let _ = writeln!(out, "{indent} * {line}");
        }
    }
    let _ = writeln!(out, "{indent} */");
    out
}

fn property_name(wire: &str) -> String {
    let plain = wire.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && wire.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if plain {
        wire.to_owned()
    } else {
        format!("{wire:?}")
    }
}

fn ts(ty: &Ty) -> String {
    match ty {
        Ty::Str => "string".into(),
        Ty::Num | Ty::Int(_) => "number".into(),
        Ty::Bool => "boolean".into(),
        Ty::Nullable(inner) => format!("{} | null", ts(inner)),
        Ty::Array(item) => match **item {
            Ty::Nullable(_) => format!("({})[]", ts(item)),
            _ => format!("{}[]", ts(item)),
        },
        Ty::Record(value) => format!("Record<string, {}>", ts(value)),
        Ty::Tuple(items) => format!("[{}]", items.iter().map(ts).collect::<Vec<_>>().join(", ")),
        Ty::Named(name) => name.clone(),
    }
}
