//! One Spring MVC parse shared by every export channel.
//!
//! Paths and constants go through [`super::parse`], which is the same code Copy
//! API URL already tests. Types, generics, Jackson, and validation are read
//! from the same tree and from files the caller loads by simple name.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use super::parse::{
    Mapping, annotation_arguments, annotation_declaration, annotation_name, annotations, children,
    constants, merge_scope, node_text, parse_tree, read_mapping, visible,
};
use super::{offset, position};
use crate::config::Config;
use crate::model::{
    ApiFile, Constraints, Field, HttpMethod, Operation, ParamIn, Parameter, Schema, SchemaBody,
};
use crate::spring::{self, format_urls};

/// `load` returns every file whose public type has this simple name.
/// An empty list means the type is not in the project.
pub fn analyze(
    path: &str,
    source: &str,
    caret: Option<(u32, u32)>,
    config: &Config,
    load: &mut dyn FnMut(&str) -> Vec<(String, String)>,
) -> Result<ApiFile, String> {
    let mut world = World {
        config,
        types: Vec::new(),
        files: BTreeMap::new(),
        seen: BTreeSet::new(),
        load,
    };
    ingest(&mut world, path, source)?;
    apply_external(&mut world)?;
    let tree = parse_tree(source)?;
    let root = tree.root_node();
    let selection = select(root, source, caret)?;
    let mut built = Built::default();
    let mut operations = Vec::new();
    let focus_names: Vec<String> = selection.types.clone();
    let mut selected_errors = Vec::new();
    let mut jobs = Vec::new();
    for (type_index, ty) in world.types.iter().enumerate() {
        if ty.path != path || !selection.types.iter().any(|name| name == &ty.name) {
            continue;
        }
        for (method_index, method) in ty.methods.iter().enumerate() {
            if selection.methods.contains(&method.start) {
                jobs.push((type_index, method_index));
            }
        }
    }
    for (type_index, method_index) in jobs {
        let ty = world.types[type_index].clone();
        let method = ty.methods[method_index].clone();
        if let Some(error) = &method.error {
            selected_errors.push(error.clone());
            continue;
        }
        if let Some(error) = &ty.class_error {
            selected_errors.push(error.clone());
            continue;
        }
        if !method.mapping.present {
            if selection.single_method {
                return Err(not_endpoint(&method.name));
            }
            continue;
        }
        if config.ignores_operation(&ty.name, &method.name) {
            continue;
        }
        match operation_of(&mut world, &mut built, &ty, &method) {
            Ok(operation) => operations.push(operation),
            Err(error) if selection.single_method => return Err(error),
            Err(error) => built
                .warnings
                .push(format!("skipped `{}.{}`: {error}", ty.name, method.name)),
        }
    }
    if selection.single_method
        && let Some(error) = selected_errors.first()
    {
        return Err(error.clone());
    }
    let focus_schema = focus_schema(&mut world, &mut built, &selection, &operations);
    if operations.is_empty() && focus_schema.is_none() {
        if let Some(error) = selected_errors.into_iter().next() {
            return Err(error);
        }
        return Err(empty_selection(&selection, &focus_names));
    }
    let focused = if selection.single_method {
        operations.first()
    } else {
        None
    };
    let focus_request = focused
        .and_then(|operation| operation.body.clone())
        .or_else(|| focused.and_then(|operation| query_object(&operation.parameters)));
    let focus_response = focused.and_then(|operation| operation.response.clone());
    for warning in stereotype_warnings(&world, path, &operations) {
        if !built.warnings.contains(&warning) {
            built.warnings.push(warning);
        }
    }
    Ok(ApiFile {
        title: config.title.clone(),
        version: config.version.clone(),
        server: config.server.clone(),
        operations,
        schemas: built.schemas,
        warnings: built.warnings,
        focus_schema,
        focus_request,
        focus_response,
    })
}

fn not_endpoint(method: &str) -> String {
    format!(
        "`{method}` is not a Spring MVC endpoint. Recognized mappings are @RequestMapping, @GetMapping, @PostMapping, @PutMapping, @DeleteMapping, @PatchMapping, and annotations that are themselves annotated with one of those."
    )
}

fn empty_selection(selection: &Selection, types: &[String]) -> String {
    if selection.single_method {
        return "the caret is not inside a method".into();
    }
    match types {
        [name] => format!("`{name}` has no Spring MVC endpoint"),
        [] => "the caret is not inside a method".into(),
        [first, ..] => format!("`{first}` has no Spring MVC endpoint"),
    }
}

fn stereotype_warnings(world: &World, path: &str, operations: &[Operation]) -> Vec<String> {
    let mut warnings = Vec::new();
    for ty in world
        .types
        .iter()
        .filter(|ty| ty.path == path && !ty.controller)
    {
        if operations
            .iter()
            .any(|operation| operation.class_name == ty.name)
        {
            warnings.push(format!(
                "`{}` is not annotated with @Controller or @RestController",
                ty.name
            ));
        }
    }
    warnings
}

fn query_object(parameters: &[Parameter]) -> Option<Schema> {
    let fields: Vec<Field> = parameters
        .iter()
        .filter(|parameter| parameter.location == ParamIn::Query)
        .map(|parameter| Field {
            name: parameter.name.clone(),
            required: parameter.required,
            description: if parameter.description.is_empty() {
                None
            } else {
                Some(parameter.description.clone())
            },
            schema: parameter.schema.clone(),
        })
        .collect();
    if fields.is_empty() {
        None
    } else {
        Some(Schema::inline(SchemaBody::Object { fields }))
    }
}

fn focus_schema(
    world: &mut World,
    built: &mut Built,
    selection: &Selection,
    operations: &[Operation],
) -> Option<Schema> {
    let name = selection.focus_type.as_deref()?;
    let index = world.types.iter().position(|ty| ty.name == name)?;
    let has_shape = world.types[index].fields.iter().any(|field| !field.skip)
        || !world.types[index].enum_constants.is_empty()
        || world.types[index].kind == Kind::Record;
    if has_shape {
        let ty = Ty::named(name);
        return Some(schema_for(
            world,
            built,
            &ty,
            &BTreeMap::new(),
            &mut Vec::new(),
        ));
    }
    operations
        .first()
        .and_then(|operation| operation.response.clone())
}

struct Selection {
    /// Type simple names in scope.
    types: Vec<String>,
    /// Method start bytes in scope.
    methods: Vec<usize>,
    single_method: bool,
    focus_type: Option<String>,
}

fn select(root: Node, source: &str, caret: Option<(u32, u32)>) -> Result<Selection, String> {
    let Some((line, column)) = caret else {
        return Ok(whole_file(root, source));
    };
    let byte = offset(source, line, column)
        .ok_or_else(|| "the caret is past the end of the file".to_owned())?;
    if let Some(method) = super::parse::method_at(root, byte, source) {
        let ty = super::parse::enclosing_type(method);
        let name = ty
            .and_then(|ty| ty.child_by_field_name("name"))
            .map(|name| node_text(name, source).to_owned());
        return Ok(Selection {
            types: name.clone().into_iter().collect(),
            methods: vec![method.start_byte()],
            single_method: true,
            focus_type: name,
        });
    }
    if let Some(ty) = innermost_type(root, byte) {
        let name = ty
            .child_by_field_name("name")
            .map(|name| node_text(name, source).to_owned());
        let mut methods = Vec::new();
        collect_method_starts(ty, &mut methods);
        return Ok(Selection {
            types: name.clone().into_iter().collect(),
            methods,
            single_method: false,
            focus_type: name,
        });
    }
    Ok(whole_file(root, source))
}

fn whole_file(root: Node, source: &str) -> Selection {
    let mut types = Vec::new();
    let mut methods = Vec::new();
    fn walk(node: Node, source: &str, types: &mut Vec<String>, methods: &mut Vec<usize>) {
        if super::parse::TYPE_KINDS.contains(&node.kind())
            && let Some(name) = node.child_by_field_name("name")
        {
            types.push(node_text(name, source).to_owned());
        }
        if node.kind() == "method_declaration" {
            methods.push(node.start_byte());
        }
        for (_, child) in children(node) {
            walk(child, source, types, methods);
        }
    }
    walk(root, source, &mut types, &mut methods);
    let focus_type = types.first().cloned();
    Selection {
        types,
        methods,
        single_method: false,
        focus_type,
    }
}

fn innermost_type(node: Node, byte: usize) -> Option<Node> {
    for (_, child) in children(node) {
        if byte >= child.start_byte()
            && byte < child.end_byte()
            && let Some(found) = innermost_type(child, byte)
        {
            return Some(found);
        }
    }
    (super::parse::TYPE_KINDS.contains(&node.kind())
        && byte >= node.start_byte()
        && byte < node.end_byte())
    .then_some(node)
}

fn collect_method_starts(node: Node, into: &mut Vec<usize>) {
    if node.kind() == "method_declaration" {
        into.push(node.start_byte());
    }
    for (_, child) in children(node) {
        if !super::parse::TYPE_KINDS.contains(&child.kind()) {
            collect_method_starts(child, into);
        }
    }
}

struct World<'a> {
    config: &'a Config,
    types: Vec<JType>,
    files: BTreeMap<String, String>,
    seen: BTreeSet<String>,
    load: &'a mut dyn FnMut(&str) -> Vec<(String, String)>,
}

#[derive(Clone)]
struct JType {
    path: String,
    package: String,
    name: String,
    kind: Kind,
    params: Vec<String>,
    superclass: Option<Ty>,
    fields: Vec<JField>,
    enum_constants: Vec<String>,
    methods: Vec<JMethod>,
    controller: bool,
    class_paths: Vec<String>,
    class_methods: Vec<HttpMethod>,
    class_error: Option<String>,
    meta_present: bool,
    meta_paths: Vec<String>,
    meta_methods: Vec<HttpMethod>,
    description: String,
    ignored_properties: Vec<String>,
    tag: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Class,
    Interface,
    Enum,
    Record,
    Annotation,
}

#[derive(Clone)]
struct JMethod {
    name: String,
    start: usize,
    mapping: Mapping,
    error: Option<String>,
    unhandled: Vec<String>,
    params: Vec<JParam>,
    ret: Ty,
    summary: String,
    description: String,
    deprecated: bool,
    authenticated: bool,
    syntax_error: bool,
}

#[derive(Clone)]
struct JParam {
    name: String,
    ty: Ty,
    annotations: Vec<String>,
    attr: BTreeMap<String, String>,
    description: String,
    required_attr: Option<bool>,
}

#[derive(Clone)]
struct JField {
    name: String,
    ty: Ty,
    required: bool,
    description: Option<String>,
    constraints: Constraints,
    skip: bool,
}

#[derive(Clone, Debug)]
enum Ty {
    Void,
    Named {
        name: String,
        args: Vec<Ty>,
        array: bool,
    },
}

impl Ty {
    fn named(name: &str) -> Self {
        Self::Named {
            name: name.to_owned(),
            args: Vec::new(),
            array: false,
        }
    }

    fn simple(&self) -> &str {
        match self {
            Self::Void => "void",
            Self::Named { name, .. } => name,
        }
    }
}

#[derive(Default)]
struct Built {
    schemas: BTreeMap<String, Schema>,
    warnings: Vec<String>,
}

fn ingest(world: &mut World, path: &str, source: &str) -> Result<(), String> {
    if !world.seen.insert(path.to_owned()) {
        return Ok(());
    }
    world.files.insert(path.to_owned(), source.to_owned());
    let tree = parse_tree(source)?;
    let root = tree.root_node();
    let mut scope = constants(root, source);
    preload(root, source, &mut scope, world.load, &mut BTreeSet::new())?;
    let package = package_of(root, source);
    let mut stack = Vec::new();
    collect_types(world, root, source, &scope, path, &package, &mut stack);
    Ok(())
}

fn preload(
    root: Node,
    source: &str,
    scope: &mut super::parse::Scope,
    load: &mut dyn FnMut(&str) -> Vec<(String, String)>,
    seen: &mut BTreeSet<String>,
) -> Result<(), String> {
    let mut owners = Vec::new();
    owners_in(root, source, &mut owners);
    owners.sort();
    owners.dedup();
    for owner in owners {
        if !seen.insert(owner.clone()) {
            continue;
        }
        for (path, text) in load(&owner) {
            let tree = parse_tree(&text)?;
            merge_scope(scope, constants(tree.root_node(), &text));
            preload(tree.root_node(), &text, scope, load, seen)?;
            let _ = path;
        }
    }
    Ok(())
}

fn owners_in(node: Node, source: &str, into: &mut Vec<String>) {
    if node.kind() == "annotation" || node.kind() == "marker_annotation" {
        owner_names(node, source, into);
        return;
    }
    for (_, child) in children(node) {
        owners_in(child, source, into);
    }
}

fn owner_names(node: Node, source: &str, into: &mut Vec<String>) {
    if node.kind() == "field_access"
        && let Some(object) = node.child_by_field_name("object")
    {
        let object = visible(object);
        if object.kind() == "identifier" {
            into.push(node_text(object, source).to_owned());
        }
    }
    for (_, child) in children(node) {
        owner_names(child, source, into);
    }
}

fn collect_types(
    world: &mut World,
    node: Node,
    source: &str,
    scope: &super::parse::Scope,
    path: &str,
    package: &str,
    stack: &mut Vec<String>,
) {
    if super::parse::TYPE_KINDS.contains(&node.kind()) {
        if let Some(ty) = extract_type(node, source, scope, path, package, stack) {
            let name = ty.name.clone();
            world.types.push(ty);
            stack.push(name);
            if let Some(body) = body_of(node) {
                for (_, child) in children(body) {
                    collect_types(world, child, source, scope, path, package, stack);
                }
            }
            stack.pop();
        }
        return;
    }
    for (_, child) in children(node) {
        collect_types(world, child, source, scope, path, package, stack);
    }
}

fn body_of(node: Node) -> Option<Node> {
    node.child_by_field_name("body").or_else(|| {
        children(node)
            .into_iter()
            .map(|(_, child)| child)
            .find(|child| {
                matches!(
                    child.kind(),
                    "class_body" | "interface_body" | "enum_body" | "annotation_type_body"
                )
            })
    })
}

fn extract_type(
    node: Node,
    source: &str,
    scope: &super::parse::Scope,
    path: &str,
    package: &str,
    stack: &[String],
) -> Option<JType> {
    let name = node.child_by_field_name("name")?;
    let name = node_text(name, source).to_owned();
    let kind = match node.kind() {
        "interface_declaration" => Kind::Interface,
        "enum_declaration" => Kind::Enum,
        "record_declaration" => Kind::Record,
        "annotation_type_declaration" => Kind::Annotation,
        _ => Kind::Class,
    };
    let mut enclosing: Vec<String> = stack.iter().rev().cloned().collect();
    enclosing.insert(0, name.clone());
    let mapping = match read_mapping(node, source, scope, &enclosing, node, &mut Vec::new()) {
        Ok(mapping) => (mapping, None),
        Err(error) => (
            Mapping {
                present: false,
                paths: Vec::new(),
                methods: Vec::new(),
            },
            Some(error),
        ),
    };
    let mut ty = JType {
        path: path.to_owned(),
        package: package.to_owned(),
        name,
        kind,
        params: type_params(node, source),
        superclass: superclass_of(node, source),
        fields: Vec::new(),
        enum_constants: Vec::new(),
        methods: Vec::new(),
        controller: annotations(node).into_iter().any(|annotation| {
            spring::is_controller_stereotype(&annotation_name(annotation, source))
        }),
        class_paths: mapping.0.paths,
        class_methods: mapping.0.methods,
        class_error: mapping.1,
        meta_present: false,
        meta_paths: Vec::new(),
        meta_methods: Vec::new(),
        description: doc_text(node, source),
        ignored_properties: ignored_properties(node, source),
        tag: tag_of(node, source),
    };
    if kind == Kind::Annotation {
        ty.meta_present =
            !ty.class_paths.is_empty() || !ty.class_methods.is_empty() || mapping.0.present;
        ty.meta_paths = ty.class_paths.clone();
        ty.meta_methods = ty.class_methods.clone();
        ty.class_paths.clear();
        ty.class_methods.clear();
    }
    if let Some(body) = body_of(node) {
        if kind == Kind::Enum {
            enum_constants(body, source, &mut ty.enum_constants);
        }
        if kind == Kind::Record {
            record_components(node, source, &mut ty.fields);
        }
        for (_, child) in children(body) {
            match child.kind() {
                "field_declaration" if kind != Kind::Interface => {
                    push_fields(child, source, &mut ty.fields)
                }
                "method_declaration" => {
                    if let Some(method) = extract_method(child, source, scope, &enclosing, node) {
                        ty.methods.push(method);
                    }
                }
                _ => {}
            }
        }
    }
    let _ = mapping.0.present;
    Some(ty)
}

fn extract_method(
    node: Node,
    source: &str,
    scope: &super::parse::Scope,
    enclosing: &[String],
    root: Node,
) -> Option<JMethod> {
    let name = node.child_by_field_name("name")?;
    let name = node_text(name, source).to_owned();
    let (mapping, error) = match read_mapping(node, source, scope, enclosing, root, &mut Vec::new())
    {
        Ok(mapping) => (mapping, None),
        Err(error) => (
            Mapping {
                present: false,
                paths: Vec::new(),
                methods: Vec::new(),
            },
            Some(error),
        ),
    };
    let mut unhandled = Vec::new();
    for annotation in annotations(node) {
        let simple = annotation_name(annotation, source);
        let handled = spring::mapping_spec(&simple).is_some()
            || annotation_declaration(root, &simple, source).is_some();
        if !handled {
            unhandled.push(simple);
        }
    }
    let mut params = Vec::new();
    if let Some(list) = node.child_by_field_name("parameters") {
        for (_, child) in children(list) {
            if (child.kind() == "formal_parameter" || child.kind() == "spread_parameter")
                && let Some(param) = extract_param(child, source)
            {
                params.push(param);
            }
        }
    }
    let ret = node
        .child_by_field_name("type")
        .map(|ty| read_ty(ty, source))
        .unwrap_or(Ty::Void);
    let description = doc_text(node, source);
    let summary = description
        .lines()
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_owned();
    Some(JMethod {
        name,
        start: node.start_byte(),
        mapping,
        error,
        unhandled,
        params,
        ret,
        summary,
        description,
        deprecated: annotations(node)
            .into_iter()
            .any(|annotation| annotation_name(annotation, source) == "Deprecated"),
        authenticated: false,
        syntax_error: node.has_error(),
    })
}

fn extract_param(node: Node, source: &str) -> Option<JParam> {
    let name = node.child_by_field_name("name")?;
    let mut ty = if node.kind() == "spread_parameter" {
        let raw = children(node)
            .into_iter()
            .map(|(_, child)| child)
            .find(|child| !matches!(child.kind(), "modifiers" | "identifier"))?;
        let mut ty = read_ty(raw, source);
        if let Ty::Named { array, .. } = &mut ty {
            *array = true;
        }
        ty
    } else {
        read_ty(node.child_by_field_name("type")?, source)
    };
    if node.child_by_field_name("dimensions").is_some()
        && let Ty::Named { array, .. } = &mut ty
    {
        *array = true;
    }
    let mut attr = BTreeMap::new();
    let mut names = Vec::new();
    let mut description = String::new();
    let mut required_attr = None;
    for annotation in annotations(node) {
        let simple = annotation_name(annotation, source);
        if matches!(
            simple.as_str(),
            "Parameter" | "ApiParam" | "Schema" | "ApiModelProperty"
        ) && let Some(text) = ann_string(&annotation, source, &["description", "value", "notes"])
        {
            description = text;
        }
        if let Some(flag) = ann_bool(&annotation, source, "required") {
            required_attr = Some(flag);
        }
        for key in ["value", "name", "defaultValue", "path"] {
            if let Some(text) = ann_string(&annotation, source, &[key]) {
                attr.insert(format!("{simple}.{key}"), text);
            }
        }
        names.push(simple);
    }
    Some(JParam {
        name: node_text(name, source).to_owned(),
        ty,
        annotations: names,
        attr,
        description,
        required_attr,
    })
}

fn push_fields(node: Node, source: &str, fields: &mut Vec<JField>) {
    let Some(ty_node) = node.child_by_field_name("type") else {
        return;
    };
    let ty = read_ty(ty_node, source);
    let skip = has_modifier(node, "static")
        || annotations(node)
            .iter()
            .any(|annotation| annotation_name(*annotation, source) == "JsonIgnore");
    let renamed = annotations(node).iter().find_map(|annotation| {
        (annotation_name(*annotation, source) == "JsonProperty")
            .then(|| ann_string(annotation, source, &["value"]))
            .flatten()
    });
    let description = annotations(node).iter().find_map(|annotation| {
        let simple = annotation_name(*annotation, source);
        if matches!(simple.as_str(), "Schema" | "ApiModelProperty") {
            ann_string(annotation, source, &["description", "value"])
        } else {
            None
        }
    });
    let required = annotations(node).iter().any(|annotation| {
        matches!(
            annotation_name(*annotation, source).as_str(),
            "NotNull" | "NotBlank" | "NotEmpty"
        )
    });
    let mut constraints = Constraints::default();
    for annotation in annotations(node) {
        apply_constraint(&annotation, source, &mut constraints);
    }
    for (_, child) in children(node) {
        if child.kind() != "variable_declarator" {
            continue;
        }
        let Some(name) = child.child_by_field_name("name") else {
            continue;
        };
        let mut field_ty = ty.clone();
        if child.child_by_field_name("dimensions").is_some()
            && let Ty::Named { array, .. } = &mut field_ty
        {
            *array = true;
        }
        fields.push(JField {
            name: renamed
                .clone()
                .unwrap_or_else(|| node_text(name, source).to_owned()),
            ty: field_ty,
            required,
            description: description.clone(),
            constraints: constraints.clone(),
            skip,
        });
    }
}

fn record_components(node: Node, source: &str, fields: &mut Vec<JField>) {
    let Some(list) = node.child_by_field_name("parameters") else {
        return;
    };
    for (_, child) in children(list) {
        if child.kind() != "formal_parameter" {
            continue;
        }
        let Some(param) = extract_param(child, source) else {
            continue;
        };
        fields.push(JField {
            name: param.name,
            ty: param.ty,
            required: param.required_attr.unwrap_or(true),
            description: if param.description.is_empty() {
                None
            } else {
                Some(param.description)
            },
            constraints: Constraints::default(),
            skip: false,
        });
    }
}

fn apply_constraint(annotation: &Node, source: &str, constraints: &mut Constraints) {
    match annotation_name(*annotation, source).as_str() {
        "Size" | "Length" => {
            constraints.min_length = ann_number(annotation, source, "min").map(|n| n as u64);
            constraints.max_length = ann_number(annotation, source, "max").map(|n| n as u64);
        }
        "Min" | "DecimalMin" => constraints.minimum = ann_number(annotation, source, "value"),
        "Max" | "DecimalMax" => constraints.maximum = ann_number(annotation, source, "value"),
        "Positive" => {
            constraints.minimum = Some(0.0);
            constraints.exclusive_minimum = true;
        }
        "Pattern" => constraints.pattern = ann_string(annotation, source, &["regexp", "value"]),
        "Email" => constraints.format = Some("email".into()),
        _ => {}
    }
}

fn enum_constants(body: Node, source: &str, into: &mut Vec<String>) {
    for (_, child) in children(body) {
        if child.kind() == "enum_constant"
            && let Some(name) = child.child_by_field_name("name")
        {
            into.push(node_text(name, source).to_owned());
        }
    }
}

fn apply_external(world: &mut World) -> Result<(), String> {
    let pending: Vec<(usize, usize, String)> = world
        .types
        .iter()
        .enumerate()
        .flat_map(|(type_index, ty)| {
            ty.methods
                .iter()
                .enumerate()
                .flat_map(move |(method_index, method)| {
                    method
                        .unhandled
                        .iter()
                        .map(move |name| (type_index, method_index, name.clone()))
                })
        })
        .collect();
    for (type_index, method_index, name) in pending {
        if world.types[type_index].methods[method_index]
            .mapping
            .present
            && world.types[type_index].methods[method_index]
                .unhandled
                .is_empty()
        {
            continue;
        }
        ensure(world, &name);
        let Some(meta) = world
            .types
            .iter()
            .find(|ty| ty.kind == Kind::Annotation && ty.name == name && ty.meta_present)
        else {
            continue;
        };
        let paths = meta.meta_paths.clone();
        let methods = meta.meta_methods.clone();
        let file = world
            .files
            .get(&world.types[type_index].path)
            .cloned()
            .unwrap_or_default();
        let start = world.types[type_index].methods[method_index].start;
        let use_paths = use_site_paths(&file, start, &name);
        let method = &mut world.types[type_index].methods[method_index];
        match use_paths {
            Err(error) => method.error = Some(error),
            Ok(use_paths) => {
                method.mapping.present = true;
                if use_paths.is_empty() {
                    method.mapping.paths.extend(paths);
                } else {
                    method.mapping.paths.extend(use_paths);
                }
                if method.mapping.methods.is_empty() {
                    method.mapping.methods.extend(methods);
                }
            }
        }
    }
    for ty in &mut world.types {
        for method in &mut ty.methods {
            method.authenticated = method.unhandled.iter().any(|name| {
                world
                    .config
                    .auth_annotations
                    .iter()
                    .any(|auth| auth == name)
            });
        }
    }
    Ok(())
}

fn use_site_paths(source: &str, start: usize, annotation: &str) -> Result<Vec<String>, String> {
    let tree = parse_tree(source)?;
    let root = tree.root_node();
    let Some(method) = find_method(root, start) else {
        return Ok(Vec::new());
    };
    let scope = constants(root, source);
    let enclosing = enclosing_of(method, source);
    for node in annotations(method) {
        if annotation_name(node, source) == annotation {
            return Ok(annotation_arguments(node, source, &scope, &enclosing)?.0);
        }
    }
    Ok(Vec::new())
}

fn find_method(node: Node, start: usize) -> Option<Node> {
    if node.kind() == "method_declaration" && node.start_byte() == start {
        return Some(node);
    }
    for (_, child) in children(node) {
        if let Some(found) = find_method(child, start) {
            return Some(found);
        }
    }
    None
}

fn enclosing_of(node: Node, source: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut current = node.parent();
    while let Some(candidate) = current {
        if super::parse::TYPE_KINDS.contains(&candidate.kind())
            && let Some(name) = candidate.child_by_field_name("name")
        {
            names.push(node_text(name, source).to_owned());
        }
        current = candidate.parent();
    }
    names
}

fn ensure(world: &mut World, simple: &str) {
    if simple.is_empty() || is_builtin(simple) || world.types.iter().any(|ty| ty.name == simple) {
        return;
    }
    let files = (world.load)(simple);
    for (path, source) in files {
        if let Err(error) = ingest(world, &path, &source) {
            world.types.push(placeholder(&path, simple, &error));
        }
    }
}

fn placeholder(path: &str, name: &str, _error: &str) -> JType {
    JType {
        path: path.to_owned(),
        package: String::new(),
        name: name.to_owned(),
        kind: Kind::Class,
        params: Vec::new(),
        superclass: None,
        fields: Vec::new(),
        enum_constants: Vec::new(),
        methods: Vec::new(),
        controller: false,
        class_paths: Vec::new(),
        class_methods: Vec::new(),
        class_error: None,
        meta_present: false,
        meta_paths: Vec::new(),
        meta_methods: Vec::new(),
        description: String::new(),
        ignored_properties: Vec::new(),
        tag: String::new(),
    }
}

fn operation_of(
    world: &mut World,
    built: &mut Built,
    ty: &JType,
    method: &JMethod,
) -> Result<Operation, String> {
    let class_paths = if ty.class_paths.is_empty() && ty.class_methods.is_empty() {
        Vec::new()
    } else {
        ty.class_paths.clone()
    };
    let urls = format_urls(
        &class_paths,
        &ty.class_methods,
        &method.mapping.paths,
        &method.mapping.methods,
    )?;
    let paths = urls
        .iter()
        .map(|line| {
            line.split_once(' ')
                .map(|(_, path)| path.to_owned())
                .unwrap_or_else(|| line.clone())
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let mut parameters = Vec::new();
    let mut body = None;
    let mut bindings = BTreeMap::new();
    for param in &method.params {
        bind_param(
            world,
            built,
            param,
            &mut parameters,
            &mut body,
            &mut bindings,
        )?;
    }
    synthesize_path_params(&paths, &mut parameters);
    for (name, value) in &world.config.headers {
        parameters.push(Parameter {
            name: name.clone(),
            location: ParamIn::Header,
            required: false,
            description: String::new(),
            schema: Schema::string(),
        });
        let _ = value;
    }
    let response_ty = unwrap_response(&method.ret);
    let response = match &response_ty {
        Ty::Void => None,
        Ty::Named { name, .. } if name == "void" => None,
        other => Some(schema_for(world, built, other, &bindings, &mut Vec::new())),
    };
    let mut tags = Vec::new();
    if !ty.tag.is_empty() {
        tags.push(ty.tag.clone());
    }
    if !world.config.group.is_empty() {
        tags.push(world.config.group.clone());
    }
    if tags.is_empty() {
        tags.push(ty.name.clone());
    }
    let point = position(
        world.files.get(&ty.path).map(String::as_str).unwrap_or(""),
        method.start,
    );
    if method.syntax_error {
        built.warnings.push(
            "this method has a syntax error; the URL uses only the mapping syntax that parsed"
                .into(),
        );
    }
    Ok(Operation {
        id: format!("{}.{}", ty.name, method.name),
        class_name: ty.name.clone(),
        method_name: method.name.clone(),
        http_methods: method.mapping.methods.clone(),
        paths,
        urls,
        summary: if method.summary.is_empty() {
            method.name.clone()
        } else {
            method.summary.clone()
        },
        description: method.description.clone(),
        tags,
        parameters,
        body,
        response,
        deprecated: method.deprecated,
        authenticated: method.authenticated
            || method.unhandled.iter().any(|name| {
                world
                    .config
                    .auth_annotations
                    .iter()
                    .any(|auth| auth == name)
            }),
        file: ty.path.clone(),
        start_line: point.line,
        start_column: point.character,
    })
}

fn bind_param(
    world: &mut World,
    built: &mut Built,
    param: &JParam,
    parameters: &mut Vec<Parameter>,
    body: &mut Option<Schema>,
    _bindings: &mut BTreeMap<String, Ty>,
) -> Result<(), String> {
    if world.config.ignores_type(param.ty.simple()) {
        return Ok(());
    }
    let description = param.description.clone();
    if let Some(name) = param_name(param, &["PathVariable"]) {
        parameters.push(Parameter {
            name,
            location: ParamIn::Path,
            required: param.required_attr.unwrap_or(true),
            description,
            schema: schema_for(world, built, &param.ty, &BTreeMap::new(), &mut Vec::new()),
        });
        return Ok(());
    }
    if let Some(name) = param_name(param, &["RequestHeader"]) {
        parameters.push(Parameter {
            name,
            location: ParamIn::Header,
            required: param.required_attr.unwrap_or(true),
            description,
            schema: schema_for(world, built, &param.ty, &BTreeMap::new(), &mut Vec::new()),
        });
        return Ok(());
    }
    if param.annotations.iter().any(|name| name == "RequestBody") {
        *body = Some(schema_for(
            world,
            built,
            &param.ty,
            &BTreeMap::new(),
            &mut Vec::new(),
        ));
        return Ok(());
    }
    if param.annotations.iter().any(|name| name == "RequestParam") || is_simple(world, &param.ty) {
        let required = if param.attr.keys().any(|key| key.ends_with(".defaultValue")) {
            false
        } else {
            param.required_attr.unwrap_or(true)
        };
        parameters.push(Parameter {
            name: param_name(param, &["RequestParam"]).unwrap_or_else(|| param.name.clone()),
            location: ParamIn::Query,
            required,
            description,
            schema: schema_for(world, built, &param.ty, &BTreeMap::new(), &mut Vec::new()),
        });
        return Ok(());
    }
    expand_query(
        world,
        built,
        &param.ty,
        "",
        0,
        &mut BTreeSet::new(),
        parameters,
    );
    Ok(())
}

fn param_name(param: &JParam, annotations: &[&str]) -> Option<String> {
    for annotation in annotations {
        if !param.annotations.iter().any(|name| name == annotation) {
            continue;
        }
        for key in ["value", "name"] {
            if let Some(value) = param.attr.get(&format!("{annotation}.{key}")) {
                return Some(value.clone());
            }
        }
        return Some(param.name.clone());
    }
    None
}

fn synthesize_path_params(paths: &[String], parameters: &mut Vec<Parameter>) {
    for path in paths {
        let mut rest = path.as_str();
        while let Some(start) = rest.find('{') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('}') else { break };
            let name = &rest[..end];
            rest = &rest[end + 1..];
            if name.is_empty()
                || parameters
                    .iter()
                    .any(|parameter| parameter.location == ParamIn::Path && parameter.name == name)
            {
                continue;
            }
            parameters.push(Parameter {
                name: name.to_owned(),
                location: ParamIn::Path,
                required: true,
                description: String::new(),
                schema: Schema::string(),
            });
        }
    }
}

fn expand_query(
    world: &mut World,
    built: &mut Built,
    ty: &Ty,
    prefix: &str,
    depth: usize,
    seen: &mut BTreeSet<String>,
    parameters: &mut Vec<Parameter>,
) {
    if depth > 4 {
        built
            .warnings
            .push(format!("stopped expanding `{prefix}` after 4 levels"));
        return;
    }
    let Ty::Named {
        name,
        args: _,
        array,
    } = ty
    else {
        return;
    };
    if *array || is_simple_name(name) {
        parameters.push(Parameter {
            name: if prefix.is_empty() {
                name.clone()
            } else {
                prefix.to_owned()
            },
            location: ParamIn::Query,
            required: false,
            description: String::new(),
            schema: schema_for(world, built, ty, &BTreeMap::new(), &mut Vec::new()),
        });
        return;
    }
    ensure(world, name);
    let Some(index) = resolve_index(world, name) else {
        built.warnings.push(format!("unresolved type `{name}`"));
        parameters.push(Parameter {
            name: if prefix.is_empty() {
                name.clone()
            } else {
                prefix.to_owned()
            },
            location: ParamIn::Query,
            required: false,
            description: format!("unresolved type `{name}`"),
            schema: Schema::inline(SchemaBody::Unresolved(name.clone())),
        });
        return;
    };
    if !seen.insert(world.types[index].name.clone()) {
        built.warnings.push(format!(
            "`{name}` refers to itself while expanding query fields"
        ));
        return;
    }
    let fields: Vec<(String, Ty, bool)> = world.types[index]
        .fields
        .iter()
        .filter(|field| {
            !field.skip
                && !world.config.ignores_field(&field.name)
                && !world.types[index]
                    .ignored_properties
                    .iter()
                    .any(|name| name == &field.name)
        })
        .map(|field| (field.name.clone(), field.ty.clone(), field.required))
        .collect();
    if fields.is_empty() && world.types[index].enum_constants.is_empty() {
        parameters.push(Parameter {
            name: if prefix.is_empty() {
                name.clone()
            } else {
                prefix.to_owned()
            },
            location: ParamIn::Query,
            required: false,
            description: format!("unresolved type `{name}`"),
            schema: Schema::inline(SchemaBody::Unresolved(name.clone())),
        });
        seen.remove(&world.types[index].name);
        return;
    }
    for (field, field_ty, required) in fields {
        let qualified = if prefix.is_empty() {
            field
        } else {
            format!("{prefix}.{field}")
        };
        if is_simple(world, &field_ty) {
            parameters.push(Parameter {
                name: qualified,
                location: ParamIn::Query,
                required,
                description: String::new(),
                schema: schema_for(world, built, &field_ty, &BTreeMap::new(), &mut Vec::new()),
            });
        } else {
            expand_query(
                world,
                built,
                &field_ty,
                &qualified,
                depth + 1,
                seen,
                parameters,
            );
        }
    }
    let type_name = world.types[index].name.clone();
    seen.remove(&type_name);
}

fn schema_for(
    world: &mut World,
    built: &mut Built,
    ty: &Ty,
    bindings: &BTreeMap<String, Ty>,
    stack: &mut Vec<String>,
) -> Schema {
    let Ty::Named { name, args, array } = ty else {
        return Schema::inline(SchemaBody::Object { fields: Vec::new() });
    };
    if let Some(bound) = bindings.get(name) {
        let mut bound = bound.clone();
        if let Ty::Named { array: slot, .. } = &mut bound
            && *array
        {
            *slot = true;
        }
        return schema_for(world, built, &bound, bindings, stack);
    }
    let mut schema = schema_named(world, built, name, args, bindings, stack);
    if *array {
        schema = Schema::inline(SchemaBody::Array(Box::new(schema)));
    }
    schema
}

fn schema_named(
    world: &mut World,
    built: &mut Built,
    name: &str,
    args: &[Ty],
    bindings: &BTreeMap<String, Ty>,
    stack: &mut Vec<String>,
) -> Schema {
    if let Some(mapped) = mapped_schema(world.config, name) {
        return mapped;
    }
    if let Some(schema) = builtin_schema(name, args, world, built, bindings, stack) {
        return schema;
    }
    ensure(world, name);
    let Some(index) = resolve_index(world, name) else {
        if !is_builtin(name) {
            let warning = format!("unresolved type `{name}`");
            if !built.warnings.contains(&warning) {
                built.warnings.push(warning);
            }
        }
        return Schema::inline(SchemaBody::Unresolved(name.to_owned()))
            .with_description(format!("unresolved type `{name}`"));
    };
    if world.types[index].kind == Kind::Enum {
        return named_enum(world, built, index);
    }
    let key = schema_key(&world.types[index], args);
    if stack.iter().any(|seen| seen == &key) {
        return Schema::Ref(key);
    }
    if built.schemas.contains_key(&key) {
        return Schema::Ref(key);
    }
    stack.push(key.clone());
    built.schemas.insert(
        key.clone(),
        Schema::inline(SchemaBody::Object { fields: Vec::new() }),
    );
    let mut next = bindings.clone();
    let params = world.types[index].params.clone();
    for (param, arg) in params.iter().zip(args.iter()) {
        next.insert(param.clone(), arg.clone());
    }
    let fields = fields_of(world, built, index, &next, stack);
    let description = world.types[index].description.clone();
    let mut schema = Schema::inline(SchemaBody::Object { fields });
    if !description.is_empty() {
        schema = schema.with_description(description);
    }
    built.schemas.insert(key.clone(), schema);
    stack.pop();
    Schema::Ref(key)
}

fn named_enum(world: &World, built: &mut Built, index: usize) -> Schema {
    let key = world.types[index].name.clone();
    if !built.schemas.contains_key(&key) {
        built.schemas.insert(
            key.clone(),
            Schema::inline(SchemaBody::Enum(world.types[index].enum_constants.clone())),
        );
    }
    Schema::Ref(key)
}

fn fields_of(
    world: &mut World,
    built: &mut Built,
    index: usize,
    bindings: &BTreeMap<String, Ty>,
    stack: &mut Vec<String>,
) -> Vec<Field> {
    let mut fields = Vec::new();
    let superclass = world.types[index].superclass.clone();
    let ignored = world.types[index].ignored_properties.clone();
    if let Some(super_ty) = superclass
        && let Ty::Named { name, args, .. } = super_ty
    {
        ensure(world, &name);
        if let Some(super_index) = resolve_index(world, &name) {
            let mut next = bindings.clone();
            for (param, arg) in world.types[super_index].params.iter().zip(args.iter()) {
                next.insert(param.clone(), arg.clone());
            }
            if !stack
                .iter()
                .any(|seen| seen == &world.types[super_index].name)
            {
                fields.extend(fields_of(world, built, super_index, &next, stack));
            }
        }
    }
    let own: Vec<JField> = world.types[index].fields.clone();
    if own.iter().any(|field| !field.skip) {
        for field in own {
            if field.skip
                || world.config.ignores_field(&field.name)
                || ignored.iter().any(|name| name == &field.name)
            {
                continue;
            }
            let mut schema = schema_for(world, built, &field.ty, bindings, stack);
            if let Schema::Inline(inline) = &mut schema {
                inline.constraints = field.constraints.clone();
                if field.description.is_some() {
                    inline.description = field.description.clone();
                }
            }
            fields.push(Field {
                name: field.name,
                required: field.required
                    || matches!(
                        field.ty.simple(),
                        "int" | "long" | "boolean" | "double" | "float" | "short" | "byte" | "char"
                    ),
                description: field.description,
                schema,
            });
        }
    } else {
        let methods: Vec<(String, Ty)> = world.types[index]
            .methods
            .iter()
            .filter_map(|method| getter_name(&method.name).map(|name| (name, method.ret.clone())))
            .filter(|(name, _)| name != "class" && !world.config.ignores_field(name))
            .collect();
        for (name, ret) in methods {
            fields.push(Field {
                name,
                required: false,
                description: None,
                schema: schema_for(world, built, &unwrap_response(&ret), bindings, stack),
            });
        }
    }
    fields
}

fn getter_name(method: &str) -> Option<String> {
    let rest = method
        .strip_prefix("get")
        .or_else(|| method.strip_prefix("is"))?;
    let mut chars = rest.chars();
    let first = chars.next()?;
    if !first.is_uppercase() {
        return None;
    }
    Some(format!("{}{}", first.to_lowercase(), chars.as_str()))
}

fn schema_key(ty: &JType, args: &[Ty]) -> String {
    if args.is_empty() {
        return ty.name.clone();
    }
    let args = args.iter().map(ty_key).collect::<Vec<_>>().join("_");
    format!("{}_{args}", ty.name)
}

fn ty_key(ty: &Ty) -> String {
    match ty {
        Ty::Void => "void".into(),
        Ty::Named { name, args, array } => {
            let mut key = if args.is_empty() {
                name.clone()
            } else {
                format!(
                    "{name}_{}",
                    args.iter().map(ty_key).collect::<Vec<_>>().join("_")
                )
            };
            if *array {
                key.push_str("Array");
            }
            key
        }
    }
}

fn builtin_schema(
    name: &str,
    args: &[Ty],
    world: &mut World,
    built: &mut Built,
    bindings: &BTreeMap<String, Ty>,
    stack: &mut Vec<String>,
) -> Option<Schema> {
    let scalar = match name {
        "String" | "CharSequence" | "char" | "Character" => Some(string_schema(None)),
        "int" | "Integer" | "long" | "Long" | "short" | "Short" | "byte" | "Byte" => {
            Some(Schema::inline(SchemaBody::Integer))
        }
        "float" | "Float" | "double" | "Double" | "BigDecimal" | "BigInteger" => {
            Some(Schema::inline(SchemaBody::Number))
        }
        "boolean" | "Boolean" => Some(Schema::inline(SchemaBody::Boolean)),
        "LocalDate" => Some(string_schema(Some("date"))),
        "LocalDateTime" | "Instant" | "OffsetDateTime" | "ZonedDateTime" | "Date" => {
            Some(string_schema(Some("date-time")))
        }
        "LocalTime" => Some(string_schema(Some("time"))),
        "UUID" => Some(string_schema(Some("uuid"))),
        "URI" | "URL" => Some(string_schema(Some("uri"))),
        _ => None,
    };
    if scalar.is_some() {
        return scalar;
    }
    if matches!(name, "List" | "Set" | "Collection" | "Iterable") {
        let item = args.first().cloned().unwrap_or_else(|| Ty::named("Object"));
        return Some(Schema::inline(SchemaBody::Array(Box::new(schema_for(
            world, built, &item, bindings, stack,
        )))));
    }
    if name == "Map" {
        let value = args.get(1).cloned().unwrap_or_else(|| Ty::named("Object"));
        if args.first().is_some_and(|key| key.simple() != "String") {
            built
                .warnings
                .push("Map key is not String; exported as string keys".into());
        }
        return Some(Schema::inline(SchemaBody::Map(Box::new(schema_for(
            world, built, &value, bindings, stack,
        )))));
    }
    if matches!(
        name,
        "Optional" | "ResponseEntity" | "HttpEntity" | "Mono" | "CompletableFuture" | "Future"
    ) {
        let inner = args.first().cloned().unwrap_or(Ty::Void);
        return Some(schema_for(world, built, &inner, bindings, stack));
    }
    if name == "Flux" {
        let item = args.first().cloned().unwrap_or_else(|| Ty::named("Object"));
        return Some(Schema::inline(SchemaBody::Array(Box::new(schema_for(
            world, built, &item, bindings, stack,
        )))));
    }
    None
}

fn string_schema(format: Option<&str>) -> Schema {
    let mut schema = Schema::inline(SchemaBody::String);
    if let Schema::Inline(inline) = &mut schema
        && let Some(format) = format
    {
        inline.constraints.format = Some(format.to_owned());
    }
    schema
}

fn mapped_schema(config: &Config, name: &str) -> Option<Schema> {
    let spec = config.type_mappings.get(name).or_else(|| {
        config
            .type_mappings
            .iter()
            .find(|(key, _)| key.rsplit('.').next() == Some(name))
            .map(|(_, value)| value)
    })?;
    let (kind, format) = spec.split_once(':').unwrap_or((spec.as_str(), ""));
    let mut schema = match kind {
        "integer" => Schema::inline(SchemaBody::Integer),
        "number" => Schema::inline(SchemaBody::Number),
        "boolean" => Schema::inline(SchemaBody::Boolean),
        _ => Schema::inline(SchemaBody::String),
    };
    if !format.is_empty()
        && let Schema::Inline(inline) = &mut schema
    {
        inline.constraints.format = Some(format.to_owned());
    }
    Some(schema)
}

fn unwrap_response(ty: &Ty) -> Ty {
    let Ty::Named { name, args, array } = ty else {
        return Ty::Void;
    };
    if *array {
        return ty.clone();
    }
    if matches!(
        name.as_str(),
        "ResponseEntity" | "HttpEntity" | "Optional" | "Mono" | "CompletableFuture" | "Future"
    ) {
        return args
            .first()
            .cloned()
            .map(|inner| unwrap_response(&inner))
            .unwrap_or(Ty::Void);
    }
    if name == "Flux" {
        let mut item = args.first().cloned().unwrap_or_else(|| Ty::named("Object"));
        if let Ty::Named { array, .. } = &mut item {
            *array = true;
        }
        return item;
    }
    ty.clone()
}

fn is_simple(world: &mut World, ty: &Ty) -> bool {
    let Ty::Named { name, array, .. } = ty else {
        return true;
    };
    if *array || is_simple_name(name) || mapped_schema(world.config, name).is_some() {
        return true;
    }
    ensure(world, name);
    match resolve_index(world, name).map(|index| world.types[index].kind) {
        Some(Kind::Enum) => true,
        Some(_) => false,
        None => false,
    }
}

fn is_simple_name(name: &str) -> bool {
    matches!(
        name,
        "String"
            | "CharSequence"
            | "int"
            | "Integer"
            | "long"
            | "Long"
            | "short"
            | "Short"
            | "byte"
            | "Byte"
            | "char"
            | "Character"
            | "float"
            | "Float"
            | "double"
            | "Double"
            | "boolean"
            | "Boolean"
            | "BigDecimal"
            | "BigInteger"
            | "LocalDate"
            | "LocalDateTime"
            | "LocalTime"
            | "Instant"
            | "OffsetDateTime"
            | "ZonedDateTime"
            | "Date"
            | "UUID"
            | "URI"
            | "URL"
    )
}

fn is_builtin(name: &str) -> bool {
    is_simple_name(name)
        || matches!(
            name,
            "List"
                | "Set"
                | "Collection"
                | "Iterable"
                | "Map"
                | "Optional"
                | "Object"
                | "void"
                | "Void"
        )
}

fn resolve_index(world: &World, simple: &str) -> Option<usize> {
    let mut hits: Vec<usize> = world
        .types
        .iter()
        .enumerate()
        .filter(|(_, ty)| ty.name == simple)
        .map(|(index, _)| index)
        .collect();
    if hits.is_empty() {
        return None;
    }
    if hits.len() == 1 {
        return Some(hits[0]);
    }
    hits.sort_by_key(|index| world.types[*index].package.len());
    Some(hits[0])
}

fn read_ty(node: Node, source: &str) -> Ty {
    let node = visible(node);
    match node.kind() {
        "void_type" => Ty::Void,
        "array_type" => {
            let element = node.child_by_field_name("element").unwrap_or(node);
            let mut ty = read_ty(element, source);
            if let Ty::Named { array, .. } = &mut ty {
                *array = true;
            }
            ty
        }
        "annotated_type" => children(node)
            .into_iter()
            .map(|(_, child)| child)
            .rev()
            .find(|child| child.kind() != "annotation" && child.kind() != "marker_annotation")
            .map(|child| read_ty(child, source))
            .unwrap_or_else(|| Ty::named("Object")),
        "generic_type" => {
            let args = type_args(node, source);
            let name = children(node)
                .into_iter()
                .map(|(_, child)| child)
                .find(|child| child.kind() != "type_arguments")
                .map(|child| simple_name(child, source))
                .unwrap_or_else(|| node_text(node, source).to_owned());
            Ty::Named {
                name,
                args,
                array: false,
            }
        }
        "wildcard" => children(node)
            .into_iter()
            .map(|(_, child)| child)
            .find(|child| !matches!(child.kind(), "annotation" | "marker_annotation" | "?"))
            .filter(|child| child.is_named() && child.kind() != "super")
            .map(|child| read_ty(child, source))
            .unwrap_or_else(|| Ty::named("Object")),
        "scoped_type_identifier"
        | "type_identifier"
        | "integral_type"
        | "floating_point_type"
        | "boolean_type"
        | "identifier" => Ty::named(&simple_name(node, source)),
        other => {
            let name = simple_name(node, source);
            if name.is_empty() {
                Ty::named(other)
            } else {
                Ty::named(&name)
            }
        }
    }
}

fn simple_name(node: Node, source: &str) -> String {
    if matches!(
        node.kind(),
        "type_identifier"
            | "identifier"
            | "integral_type"
            | "floating_point_type"
            | "boolean_type"
            | "void_type"
    ) {
        return node_text(node, source).to_owned();
    }
    children(node)
        .into_iter()
        .map(|(_, child)| child)
        .rfind(|child| child.kind() == "type_identifier" || child.kind() == "identifier")
        .map(|child| node_text(child, source).to_owned())
        .unwrap_or_else(|| node_text(node, source).to_owned())
}

fn type_args(node: Node, source: &str) -> Vec<Ty> {
    let Some(args) = children(node)
        .into_iter()
        .map(|(_, child)| child)
        .find(|child| child.kind() == "type_arguments")
    else {
        return Vec::new();
    };
    children(args)
        .into_iter()
        .map(|(_, child)| child)
        .filter(|child| child.is_named())
        .map(|child| read_ty(child, source))
        .collect()
}

fn type_params(node: Node, source: &str) -> Vec<String> {
    let Some(params) = node.child_by_field_name("type_parameters") else {
        return Vec::new();
    };
    children(params)
        .into_iter()
        .map(|(_, child)| child)
        .filter(|child| child.kind() == "type_parameter")
        .filter_map(|child| {
            child.child_by_field_name("name").or_else(|| {
                children(child)
                    .into_iter()
                    .map(|(_, node)| node)
                    .find(|node| node.kind() == "type_identifier")
            })
        })
        .map(|name| node_text(name, source).to_owned())
        .collect()
}

fn superclass_of(node: Node, source: &str) -> Option<Ty> {
    let superclass = node.child_by_field_name("superclass")?;
    let ty = children(superclass)
        .into_iter()
        .map(|(_, child)| child)
        .find(|child| child.is_named())?;
    Some(read_ty(ty, source))
}

fn package_of(root: Node, source: &str) -> String {
    for (_, child) in children(root) {
        if child.kind() == "package_declaration" {
            return children(child)
                .into_iter()
                .map(|(_, node)| node)
                .filter(|node| node.kind() == "identifier" || node.kind() == "scoped_identifier")
                .map(|node| dotted(node, source))
                .next_back()
                .unwrap_or_default();
        }
    }
    String::new()
}

fn dotted(node: Node, source: &str) -> String {
    match node.kind() {
        "identifier" => node_text(node, source).to_owned(),
        "scoped_identifier" => {
            let scope = node
                .child_by_field_name("scope")
                .map(|scope| dotted(scope, source))
                .unwrap_or_default();
            let name = node
                .child_by_field_name("name")
                .map(|name| node_text(name, source))
                .unwrap_or("");
            if scope.is_empty() {
                name.to_owned()
            } else {
                format!("{scope}.{name}")
            }
        }
        _ => node_text(node, source).to_owned(),
    }
}

fn tag_of(node: Node, source: &str) -> String {
    for annotation in annotations(node) {
        let simple = annotation_name(annotation, source);
        if (simple == "Tag" || simple == "Api")
            && let Some(value) = ann_string(&annotation, source, &["name", "value", "tags"])
        {
            return value;
        }
    }
    String::new()
}

fn ignored_properties(node: Node, source: &str) -> Vec<String> {
    for annotation in annotations(node) {
        if annotation_name(annotation, source) == "JsonIgnoreProperties" {
            return ann_strings(&annotation, source, "value");
        }
    }
    Vec::new()
}

fn doc_text(node: Node, source: &str) -> String {
    let mut current = node.prev_sibling();
    while let Some(sib) = current {
        if sib.kind() == "block_comment" {
            let text = node_text(sib, source);
            if text.starts_with("/**") {
                return clean_doc(text);
            }
        }
        if sib.is_named() && sib.kind() != "line_comment" && sib.kind() != "block_comment" {
            break;
        }
        current = sib.prev_sibling();
    }
    String::new()
}

fn clean_doc(raw: &str) -> String {
    let body = raw.trim().trim_start_matches("/**").trim_end_matches("*/");
    let mut lines = Vec::new();
    for line in body.lines() {
        let line = line.trim().trim_start_matches('*').trim();
        if line.starts_with('@') {
            continue;
        }
        lines.push(line);
    }
    lines.join("\n").trim().to_owned()
}

fn has_modifier(node: Node, keyword: &str) -> bool {
    annotations_parent(node).is_some_and(|modifiers| {
        children(modifiers)
            .into_iter()
            .any(|(_, child)| child.kind() == keyword)
    })
}

fn annotations_parent(node: Node) -> Option<Node> {
    children(node)
        .into_iter()
        .map(|(_, child)| child)
        .find(|child| child.kind() == "modifiers")
}

fn ann_string(annotation: &Node, source: &str, keys: &[&str]) -> Option<String> {
    let pairs = ann_pairs(annotation, source);
    for key in keys {
        if let Some(value) = pairs.iter().find(|(name, _)| name == key) {
            return Some(unquote(&value.1));
        }
    }
    None
}

fn ann_strings(annotation: &Node, source: &str, key: &str) -> Vec<String> {
    let Some(args) = annotation.child_by_field_name("arguments") else {
        return Vec::new();
    };
    for (_, child) in children(args) {
        let value = if child.kind() == "element_value_pair" {
            let pair_key = child
                .child_by_field_name("key")
                .map(|key| node_text(key, source))
                .unwrap_or("");
            if pair_key != key {
                continue;
            }
            child.child_by_field_name("value")
        } else if key == "value" {
            Some(child)
        } else {
            None
        };
        let Some(value) = value else { continue };
        let value = visible(value);
        if value.kind() == "element_value_array_initializer" {
            return children(value)
                .into_iter()
                .map(|(_, item)| item)
                .filter(|item| item.is_named())
                .map(|item| unquote(node_text(visible(item), source)))
                .collect();
        }
        return vec![unquote(node_text(value, source))];
    }
    Vec::new()
}

fn ann_bool(annotation: &Node, source: &str, key: &str) -> Option<bool> {
    let text = ann_string(annotation, source, &[key])?;
    match text.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn ann_number(annotation: &Node, source: &str, key: &str) -> Option<f64> {
    ann_string(annotation, source, &[key])?.parse().ok()
}

fn ann_pairs(annotation: &Node, source: &str) -> Vec<(String, String)> {
    let Some(args) = annotation.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut pairs = Vec::new();
    for (_, child) in children(args) {
        if !child.is_named() {
            continue;
        }
        if child.kind() == "element_value_pair" {
            let key = child
                .child_by_field_name("key")
                .map(|key| node_text(key, source).to_owned())
                .unwrap_or_default();
            let value = child
                .child_by_field_name("value")
                .map(|value| node_text(visible(value), source).to_owned())
                .unwrap_or_default();
            pairs.push((key, value));
        } else {
            pairs.push(("value".into(), node_text(visible(child), source).to_owned()));
        }
    }
    pairs
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].to_owned()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_generic_page_expands_the_user() {
        let controller = r#"
            package shop;
            import org.springframework.web.bind.annotation.*;
            @RestController
            @RequestMapping("/api")
            class UserController {
                /** Page of users. */
                @GetMapping("/users")
                ApiRes<PageRes<UserVO>> page(UserQuery query, @RequestHeader("X-Trace") String trace) { return null; }
            }
        "#;
        let user = r#"
            package shop;
            class UserVO {
                @com.fasterxml.jackson.annotation.JsonProperty("user_name")
                @jakarta.validation.constraints.NotBlank
                @jakarta.validation.constraints.Size(min = 1, max = 40)
                private String name;
                @com.fasterxml.jackson.annotation.JsonIgnore
                private String password;
                private Role role;
                private java.util.List<String> tags;
            }
        "#;
        let role = "package shop; enum Role { ADMIN, MEMBER }";
        let page = "package shop; class PageRes<T> { private java.util.List<T> records; private int total; }";
        let wrap = "package shop; class ApiRes<T> { private T data; }";
        let query =
            "package shop; class UserQuery { private String name; private Address address; }";
        let address = "package shop; class Address { private String city; }";
        let files = [
            ("UserVO.java", user),
            ("Role.java", role),
            ("PageRes.java", page),
            ("ApiRes.java", wrap),
            ("UserQuery.java", query),
            ("Address.java", address),
        ];
        let api = analyze(
            "/UserController.java",
            controller,
            Some((6, 20)),
            &Config::default(),
            &mut |name| {
                files
                    .iter()
                    .filter(|(file, _)| file.starts_with(name))
                    .map(|(file, text)| (file.to_string(), (*text).to_owned()))
                    .collect()
            },
        )
        .unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(api.operations.len(), 1);
        let operation = &api.operations[0];
        assert_eq!(operation.urls, vec!["GET /api/users".to_owned()]);
        assert!(
            operation
                .parameters
                .iter()
                .any(|parameter| parameter.name == "name" && parameter.location == ParamIn::Query)
        );
        assert!(
            operation
                .parameters
                .iter()
                .any(|parameter| parameter.name == "address.city")
        );
        assert!(
            operation
                .parameters
                .iter()
                .any(|parameter| parameter.name == "X-Trace"
                    && parameter.location == ParamIn::Header)
        );
        let response = operation.response.as_ref().unwrap();
        assert!(matches!(response, Schema::Ref(name) if name == "ApiRes_PageRes_UserVO"));
        let user_schema = api.schemas.get("UserVO").unwrap();
        let Schema::Inline(inline) = user_schema else {
            panic!("user schema")
        };
        let SchemaBody::Object { fields } = &inline.body else {
            panic!("object")
        };
        assert!(
            fields
                .iter()
                .any(|field| field.name == "user_name" && field.required)
        );
        assert!(
            !fields
                .iter()
                .any(|field| field.name == "password" || field.name == "name")
        );
        let mut warnings = Vec::new();
        let value = crate::model::example(response, &api.schemas, &mut Vec::new(), &mut warnings);
        let text = value.to_string();
        assert!(text.contains("user_name"), "{text}");
        assert!(text.contains("ADMIN") || text.contains("role"), "{text}");
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn a_cycle_becomes_a_ref_and_a_null_example() {
        let source =
            "package shop;\nclass Node {\n    private Node next;\n    private Missing extra;\n}\n";
        let api = analyze(
            "/Node.java",
            source,
            Some((1, 0)),
            &Config::default(),
            &mut |_| Vec::new(),
        )
        .unwrap();
        let schema = api.focus_schema.expect("focus");
        assert!(matches!(schema, Schema::Ref(ref name) if name == "Node"));
        let Schema::Inline(inline) = api.schemas.get("Node").unwrap() else {
            panic!("inline")
        };
        let SchemaBody::Object { fields } = &inline.body else {
            panic!("object")
        };
        assert!(matches!(fields[0].schema, Schema::Ref(ref name) if name == "Node"));
        assert!(
            matches!(fields[1].schema, Schema::Inline(ref inline) if matches!(inline.body, SchemaBody::Unresolved(_)))
        );
        let mut warnings = Vec::new();
        let value = crate::model::example(&schema, &api.schemas, &mut Vec::new(), &mut warnings);
        assert!(value["next"].is_null(), "{value}");
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("refers to itself"))
        );
        assert!(warnings.iter().any(|warning| warning.contains("Missing")));
    }
}
