//! Spring MVC path and HTTP method combination.
//!
//! Annotation trees are read in [`crate::java`]. This module only combines the
//! paths and methods those trees produced, the same way Spring concatenates a
//! type-level `@RequestMapping` with a method-level mapping.

use crate::model::HttpMethod;

/// How a mapping annotation names its HTTP method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodSpec {
    /// `@GetMapping` and the other verb annotations.
    Fixed(HttpMethod),
    /// `@RequestMapping`, whose method comes from the `method` attribute.
    FromAttribute,
}

/// Simple name of a Spring mapping annotation, after the last `.`.
pub fn mapping_spec(simple_name: &str) -> Option<MethodSpec> {
    Some(match simple_name {
        "GetMapping" => MethodSpec::Fixed(HttpMethod::Get),
        "PostMapping" => MethodSpec::Fixed(HttpMethod::Post),
        "PutMapping" => MethodSpec::Fixed(HttpMethod::Put),
        "DeleteMapping" => MethodSpec::Fixed(HttpMethod::Delete),
        "PatchMapping" => MethodSpec::Fixed(HttpMethod::Patch),
        "RequestMapping" => MethodSpec::FromAttribute,
        // Jakarta REST / JAX-RS. `@Path` carries the path; the verb annotations carry the method.
        "Path" => MethodSpec::FromAttribute,
        "GET" => MethodSpec::Fixed(HttpMethod::Get),
        "POST" => MethodSpec::Fixed(HttpMethod::Post),
        "PUT" => MethodSpec::Fixed(HttpMethod::Put),
        "DELETE" => MethodSpec::Fixed(HttpMethod::Delete),
        "PATCH" => MethodSpec::Fixed(HttpMethod::Patch),
        "HEAD" => MethodSpec::Fixed(HttpMethod::Head),
        "OPTIONS" => MethodSpec::Fixed(HttpMethod::Options),
        _ => return None,
    })
}

pub fn is_controller_stereotype(simple_name: &str) -> bool {
    simple_name == "Controller" || simple_name == "RestController"
}

/// Spring `AntPathMatcher`-style concatenation of a class path and a method path.
pub fn combine_paths(class_path: &str, method_path: &str) -> String {
    if class_path.is_empty() && method_path.is_empty() {
        return "/".to_owned();
    }
    if class_path.is_empty() {
        return ensure_leading_slash(method_path);
    }
    if method_path.is_empty() {
        return ensure_leading_slash(class_path);
    }
    let combined = if class_path.ends_with('/') && method_path.starts_with('/') {
        format!("{}{}", class_path, &method_path[1..])
    } else if class_path.ends_with('/') || method_path.starts_with('/') {
        format!("{class_path}{method_path}")
    } else {
        format!("{class_path}/{method_path}")
    };
    ensure_leading_slash(&combined)
}

/// URL lines for verbs already chosen by [`effective_methods`].
///
/// An empty verb list is `*`: neither the class nor the method named a verb.
/// Class-level verbs apply only when the method annotation names none.
/// When both name verbs, [`effective_methods`] keeps the intersection, in method order.
/// `Operation.http_methods` stores that same list.
pub fn format_url_lines(
    class_paths: &[String],
    method_paths: &[String],
    verbs: &[HttpMethod],
) -> Vec<String> {
    let classes = if class_paths.is_empty() {
        &[String::new()][..]
    } else {
        class_paths
    };
    let methods_paths = if method_paths.is_empty() {
        &[String::new()][..]
    } else {
        method_paths
    };
    let mut urls = Vec::new();
    for class_path in classes {
        for method_path in methods_paths {
            let path = combine_paths(class_path, method_path);
            if verbs.is_empty() {
                push_unique(&mut urls, format!("* {path}"));
            } else {
                for verb in verbs {
                    push_unique(&mut urls, format!("{} {path}", verb.as_str()));
                }
            }
        }
    }
    urls
}

pub fn effective_methods(
    class_methods: &[HttpMethod],
    method_methods: &[HttpMethod],
) -> Result<Vec<HttpMethod>, String> {
    if method_methods.is_empty() {
        return Ok(class_methods.to_vec());
    }
    if class_methods.is_empty() {
        return Ok(method_methods.to_vec());
    }
    let kept: Vec<_> = method_methods
        .iter()
        .copied()
        .filter(|verb| class_methods.contains(verb))
        .collect();
    if kept.is_empty() {
        let class = class_methods
            .iter()
            .map(|m| m.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let method = method_methods
            .iter()
            .map(|m| m.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "the method allows {method}, but the class mapping only allows {class}"
        ));
    }
    Ok(kept)
}

fn ensure_leading_slash(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}

fn push_unique(urls: &mut Vec<String>, url: String) {
    if !urls.iter().any(|existing| existing == &url) {
        urls.push(url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_class_and_method_paths_like_spring() {
        assert_eq!(combine_paths("/api", "/users"), "/api/users");
        assert_eq!(combine_paths("/api/", "/users"), "/api/users");
        assert_eq!(combine_paths("/api", "users"), "/api/users");
        assert_eq!(combine_paths("/api", "/"), "/api/");
        assert_eq!(combine_paths("/api/", "/"), "/api/");
        assert_eq!(combine_paths("/api", ""), "/api");
        assert_eq!(combine_paths("", "/users"), "/users");
        assert_eq!(combine_paths("/", "/users"), "/users");
        assert_eq!(combine_paths("", ""), "/");
        assert_eq!(combine_paths("api", "users"), "/api/users");
    }

    #[test]
    fn class_verb_fills_in_a_request_mapping_without_one() {
        let verbs = effective_methods(&[HttpMethod::Get], &[]).unwrap();
        let urls = format_url_lines(&["/api".into()], &["/users".into()], &verbs);
        assert_eq!(verbs, vec![HttpMethod::Get]);
        assert_eq!(urls, vec!["GET /api/users".to_owned()]);
    }

    #[test]
    fn both_verbs_keep_the_intersection_in_method_order() {
        let verbs = effective_methods(
            &[HttpMethod::Get, HttpMethod::Post],
            &[HttpMethod::Post, HttpMethod::Put, HttpMethod::Get],
        )
        .unwrap();
        let urls = format_url_lines(&["/api".into()], &["/users".into()], &verbs);
        assert_eq!(verbs, vec![HttpMethod::Post, HttpMethod::Get]);
        assert_eq!(
            urls,
            vec!["POST /api/users".to_owned(), "GET /api/users".to_owned()]
        );
    }
}
