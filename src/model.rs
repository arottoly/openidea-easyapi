//! The API description every export channel will share.
//!
//! Phase 1 only fills the method, the class, and the concrete URL lines.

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

/// One controller method the caret resolved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocatedApi {
    pub class_name: String,
    pub method_name: String,
    /// `GET /api/users/{id}`, one line per method and path combination.
    pub urls: Vec<String>,
    /// Parsed successfully, with something the user should see.
    pub warnings: Vec<String>,
}
