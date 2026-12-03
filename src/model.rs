//! The API description every export channel shares.

use std::collections::BTreeMap;

use serde_json::Value;

/// HTTP method named by a Spring mapping annotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
    Trace,
}

impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
            Self::Trace => "TRACE",
        }
    }

    /// `RequestMethod.GET` and a static import `GET`.
    pub fn from_enum_constant(name: &str) -> Option<Self> {
        Some(match name {
            "GET" => Self::Get,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "DELETE" => Self::Delete,
            "PATCH" => Self::Patch,
            "HEAD" => Self::Head,
            "OPTIONS" => Self::Options,
            "TRACE" => Self::Trace,
            _ => return None,
        })
    }
}

/// Where a parameter is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamIn {
    Path,
    Query,
    Header,
}

/// One parsed API, shared by copy, export, preview, and upload.
#[derive(Clone, Debug, PartialEq)]
pub struct ApiFile {
    pub title: String,
    pub version: String,
    pub server: String,
    pub operations: Vec<Operation>,
    pub schemas: BTreeMap<String, Schema>,
    pub warnings: Vec<String>,
    /// Schema of the type at the caret, or the focused method's return type.
    pub focus_schema: Option<Schema>,
    pub focus_request: Option<Schema>,
    pub focus_response: Option<Schema>,
}

/// A Spring MVC method and every path it serves.
#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    pub id: String,
    pub class_name: String,
    pub method_name: String,
    pub http_methods: Vec<HttpMethod>,
    pub paths: Vec<String>,
    /// `GET /api/users/{id}` lines, the same text Copy API URL uses.
    pub urls: Vec<String>,
    pub summary: String,
    pub description: String,
    pub tags: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub body: Option<Schema>,
    pub response: Option<Schema>,
    pub deprecated: bool,
    pub authenticated: bool,
    pub file: String,
    pub start_line: u32,
    pub start_column: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub location: ParamIn,
    pub required: bool,
    pub description: String,
    pub schema: Schema,
}

/// A JSON schema node. Named objects live in [`ApiFile::schemas`] and are referenced.
#[derive(Clone, Debug, PartialEq)]
pub enum Schema {
    Ref(String),
    Inline(InlineSchema),
}

#[derive(Clone, Debug, PartialEq)]
pub struct InlineSchema {
    pub description: Option<String>,
    pub nullable: bool,
    pub body: SchemaBody,
    pub constraints: Constraints,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SchemaBody {
    String,
    Integer,
    Number,
    Boolean,
    Enum(Vec<String>),
    Object {
        fields: Vec<Field>,
    },
    Array(Box<Schema>),
    Map(Box<Schema>),
    /// The source named this type and no declaration could be read.
    Unresolved(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub required: bool,
    pub description: Option<String>,
    pub schema: Schema,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Constraints {
    pub min_length: Option<u64>,
    pub max_length: Option<u64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusive_minimum: bool,
    pub exclusive_maximum: bool,
    pub pattern: Option<String>,
    pub format: Option<String>,
}

impl Schema {
    pub fn string() -> Self {
        Self::inline(SchemaBody::String)
    }

    pub fn inline(body: SchemaBody) -> Self {
        Self::Inline(InlineSchema {
            description: None,
            nullable: false,
            body,
            constraints: Constraints::default(),
        })
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        let description = description.into();
        if description.is_empty() {
            return self;
        }
        match &mut self {
            Self::Inline(schema) => schema.description = Some(description),
            Self::Ref(_) => {}
        }
        self
    }
}

/// JSON example for a schema. A cycle becomes `null` and is reported in `warnings`.
pub fn example(
    schema: &Schema,
    schemas: &BTreeMap<String, Schema>,
    stack: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Value {
    match schema {
        Schema::Ref(name) => {
            if stack.iter().any(|seen| seen == name) {
                warnings.push(format!("`{name}` refers to itself; its example is null"));
                return Value::Null;
            }
            let Some(target) = schemas.get(name) else {
                warnings.push(format!("schema `{name}` is missing; its example is null"));
                return Value::Null;
            };
            stack.push(name.clone());
            let value = example(target, schemas, stack, warnings);
            stack.pop();
            value
        }
        Schema::Inline(schema) => match &schema.body {
            SchemaBody::String => Value::String(String::new()),
            SchemaBody::Integer => Value::from(0),
            SchemaBody::Number => serde_json::json!(0.0),
            SchemaBody::Boolean => Value::Bool(false),
            SchemaBody::Enum(values) => Value::String(values.first().cloned().unwrap_or_default()),
            SchemaBody::Array(item) => Value::Array(vec![example(item, schemas, stack, warnings)]),
            SchemaBody::Map(value) => {
                let mut object = serde_json::Map::new();
                object.insert("key".into(), example(value, schemas, stack, warnings));
                Value::Object(object)
            }
            SchemaBody::Object { fields } => {
                let mut object = serde_json::Map::new();
                for field in fields {
                    object.insert(
                        field.name.clone(),
                        example(&field.schema, schemas, stack, warnings),
                    );
                }
                Value::Object(object)
            }
            SchemaBody::Unresolved(name) => {
                warnings.push(format!("unresolved type `{name}`; its example is null"));
                Value::Null
            }
        },
    }
}
