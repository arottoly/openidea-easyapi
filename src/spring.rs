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

/// `@RequestMapping` and the verb shortcuts. Jakarta annotations are separate.
pub fn is_spring_mapping(simple_name: &str) -> bool {
    matches!(
        simple_name,
        "GetMapping"
            | "PostMapping"
            | "PutMapping"
            | "DeleteMapping"
            | "PatchMapping"
            | "RequestMapping"
    )
}

/// Simple name of a Spring or Jakarta mapping annotation, after the last `.`.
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

/// Combine a class path and a method path the way Spring Framework 6.2
/// `PathPattern.combine` does.
///
/// Both empty becomes `/`, which is the root mapping this plugin exports.
/// A pattern such as `/api/*` or `/api/**` contributes its prefix, and a file
/// pattern such as `/*.html` contributes its extension. Two concrete extensions
/// whose directories do not match are an error, as they are in Spring.
pub fn combine_paths(class_path: &str, method_path: &str) -> Result<String, String> {
    if class_path.is_empty() && method_path.is_empty() {
        return Ok("/".to_owned());
    }
    if class_path.is_empty() {
        return Ok(ensure_leading_slash(method_path));
    }
    if method_path.is_empty() {
        return Ok(ensure_leading_slash(class_path));
    }
    Ok(ensure_leading_slash(&combine_patterns(
        class_path,
        method_path,
    )?))
}

fn combine_patterns(first: &str, second: &str) -> Result<String, String> {
    validate_pattern(first).map_err(|_| pattern_error(first, second))?;
    validate_pattern(second).map_err(|_| pattern_error(first, second))?;
    if first != second && capture_count(first) == 0 && pattern_matches(first, second) {
        return Ok(second.to_owned());
    }
    if ends_with_separator_wildcard(first) {
        let prefix = if first.len() > 2 {
            &first[..first.len() - 2]
        } else {
            "/"
        };
        return Ok(concat(prefix, second));
    }
    // Spring PathPattern.combine treats both `/**` and `{*var}` as catch-all and
    // strips the last three characters before concatenating. Empty prefixes make
    // Spring's concat throw; a broken `{` left behind fails when Spring re-parses.
    if is_catch_all(first) {
        if first.len() < 3 {
            return Err(pattern_error(first, second));
        }
        let prefix = &first[..first.len() - 3];
        if prefix.is_empty() {
            return Err(pattern_error(first, second));
        }
        let combined = concat(prefix, second);
        if !braces_balanced(&combined) {
            return Err(pattern_error(first, second));
        }
        return Ok(combined);
    }
    let star_dot = first.find("*.");
    if capture_count(first) != 0 || star_dot.is_none() {
        return Ok(concat(first, second));
    }
    combine_extension(first, second, star_dot.unwrap())
}

fn combine_extension(first: &str, second: &str, star_dot: usize) -> Result<String, String> {
    let first_extension = &first[star_dot + 1..];
    let second_dot = second.find('.');
    let second_extension = second_dot.map(|index| &second[index..]).unwrap_or("");
    let first_wild = first_extension == ".*" || first_extension.is_empty();
    let second_wild = second_extension == ".*" || second_extension.is_empty();
    if !first_wild && !second_wild {
        return Err(pattern_error(first, second));
    }
    let first_dir = first.rsplit_once('/').map(|(head, _)| head).unwrap_or("");
    let second_dir = second.rsplit_once('/').map(|(head, _)| head).unwrap_or("");
    if !pattern_matches(first_dir, second_dir) {
        return Err(pattern_error(first, second));
    }
    let second_file = match second_dot {
        Some(index) => &second[..index],
        None => second,
    };
    let extension = if first_wild {
        second_extension
    } else {
        first_extension
    };
    Ok(format!("{second_file}{extension}"))
}

fn pattern_error(first: &str, second: &str) -> String {
    format!("cannot combine patterns: {first} and {second}")
}

fn ends_with_separator_wildcard(pattern: &str) -> bool {
    pattern.ends_with("/*") && !pattern.ends_with("/**")
}

fn is_catch_all(pattern: &str) -> bool {
    pattern == "**" || pattern.ends_with("/**") || pattern.contains("{*")
}

/// Spring PathPatternParser rejects `**` or `{*...}` that are not at the end.
fn validate_pattern(pattern: &str) -> Result<(), ()> {
    if let Some(index) = pattern.find("**")
        && index + 2 != pattern.len()
    {
        return Err(());
    }
    if let Some(start) = pattern.find("{*") {
        let rest = &pattern[start..];
        let Some(end) = rest.find('}') else {
            return Err(());
        };
        if start + end + 1 != pattern.len() {
            return Err(());
        }
    }
    Ok(())
}

fn braces_balanced(pattern: &str) -> bool {
    let mut depth = 0i32;
    for ch in pattern.chars() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn capture_count(pattern: &str) -> usize {
    pattern.chars().filter(|ch| *ch == '{').count()
}

fn pattern_matches(pattern: &str, path: &str) -> bool {
    match_segments(&segments(pattern), &segments(path))
}

fn segments(value: &str) -> Vec<&str> {
    value.split('/').filter(|part| !part.is_empty()).collect()
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    if pattern.first() == Some(&"**") {
        if match_segments(&pattern[1..], path) {
            return true;
        }
        return !path.is_empty() && match_segments(pattern, &path[1..]);
    }
    if pattern.is_empty() {
        return path.is_empty();
    }
    if path.is_empty() {
        return false;
    }
    segment_matches(pattern[0], path[0]) && match_segments(&pattern[1..], &path[1..])
}

fn segment_matches(pattern: &str, segment: &str) -> bool {
    if pattern == "*" || pattern.starts_with('{') {
        return true;
    }
    glob_match(pattern, segment)
}

fn glob_match(pattern: &str, text: &str) -> bool {
    if let Some(rest) = pattern.strip_prefix('*') {
        if glob_match(rest, text) {
            return true;
        }
        let mut chars = text.chars();
        if chars.next().is_none() {
            return false;
        }
        return glob_match(pattern, chars.as_str());
    }
    // Spring PathPattern `?` matches exactly one character.
    if let Some(rest) = pattern.strip_prefix('?') {
        let mut chars = text.chars();
        if chars.next().is_none() {
            return false;
        }
        return glob_match(rest, chars.as_str());
    }
    if pattern.is_empty() {
        return text.is_empty();
    }
    let mut pattern_chars = pattern.chars();
    let mut text_chars = text.chars();
    match (pattern_chars.next(), text_chars.next()) {
        (Some(left), Some(right)) if left == right => {
            glob_match(pattern_chars.as_str(), text_chars.as_str())
        }
        _ => false,
    }
}

fn concat(path1: &str, path2: &str) -> String {
    if path1.is_empty() {
        return path2.to_owned();
    }
    if path2.is_empty() {
        return path1.to_owned();
    }
    let path1_ends = path1.ends_with('/');
    let path2_starts = path2.starts_with('/');
    if path1_ends && path2_starts {
        format!("{path1}{}", &path2[1..])
    } else if path1_ends || path2_starts {
        format!("{path1}{path2}")
    } else {
        format!("{path1}/{path2}")
    }
}

/// URL lines for verbs already chosen by [`effective_methods`].
///
/// An empty verb list is `*`: neither the class nor the method named a verb.
/// A verb list on only one of the two levels is used as written.
/// When both name verbs, [`effective_methods`] keeps their union.
/// `Operation.http_methods` stores that same list.
pub fn format_url_lines(
    class_paths: &[String],
    method_paths: &[String],
    verbs: &[HttpMethod],
) -> Result<Vec<String>, String> {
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
            let path = combine_paths(class_path, method_path)?;
            if verbs.is_empty() {
                push_unique(&mut urls, format!("* {path}"));
            } else {
                for verb in verbs {
                    push_unique(&mut urls, format!("{} {path}", verb.as_str()));
                }
            }
        }
    }
    Ok(urls)
}

/// Spring `RequestMethodsRequestCondition.combine` for a class mapping and a method mapping.
///
/// An empty side keeps the other side, in the order that side was written.
/// When both name verbs, the result is the class verbs followed by any method
/// verb not already present. The same list is stored on the operation.
pub fn effective_methods(
    class_methods: &[HttpMethod],
    method_methods: &[HttpMethod],
) -> Vec<HttpMethod> {
    if method_methods.is_empty() {
        return dedup(class_methods);
    }
    if class_methods.is_empty() {
        return dedup(method_methods);
    }
    let mut verbs = dedup(class_methods);
    for verb in method_methods {
        if !verbs.contains(verb) {
            verbs.push(*verb);
        }
    }
    verbs
}

fn dedup(methods: &[HttpMethod]) -> Vec<HttpMethod> {
    let mut verbs = Vec::new();
    for verb in methods {
        if !verbs.contains(verb) {
            verbs.push(*verb);
        }
    }
    verbs
}

/// One `{name}` or `{name:regex}` or `{*name}` variable in a Spring path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateVariable {
    pub name: String,
    /// The constraint after `:`, without the surrounding braces.
    pub pattern: Option<String>,
    /// `{*name}` captures the remainder of the path.
    pub remainder: bool,
}

/// Rewrite a Spring path so each variable is `{name}`.
///
/// `{id:[0-9]+}` and `{id:[0-9]{2}}` both name `id`. `{*path}` names `path`.
/// The regex is returned separately so OpenAPI can put it on the parameter.
pub fn split_template(path: &str) -> (String, Vec<TemplateVariable>) {
    let chars: Vec<char> = path.chars().collect();
    let mut out = String::new();
    let mut variables = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '{' {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        let name_start = index;
        while index < chars.len() && chars[index] != ':' && chars[index] != '}' {
            index += 1;
        }
        if index >= chars.len() {
            out.extend(chars[start..].iter());
            break;
        }
        let mut name: String = chars[name_start..index].iter().collect();
        let mut pattern = None;
        if chars[index] == ':' {
            index += 1;
            let pattern_start = index;
            let mut depth = 0;
            while index < chars.len() {
                match chars[index] {
                    '{' => depth += 1,
                    '}' if depth == 0 => break,
                    '}' => depth -= 1,
                    _ => {}
                }
                index += 1;
            }
            if index >= chars.len() {
                out.extend(chars[start..].iter());
                break;
            }
            pattern = Some(chars[pattern_start..index].iter().collect());
        }
        index += 1;
        let remainder = name.starts_with('*');
        if remainder {
            name = name.trim_start_matches('*').to_owned();
        }
        if name.is_empty() {
            out.extend(chars[start..index].iter());
            continue;
        }
        out.push('{');
        out.push_str(&name);
        out.push('}');
        variables.push(TemplateVariable {
            name,
            pattern,
            remainder,
        });
    }
    (out, variables)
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

    fn path(class_path: &str, method_path: &str) -> String {
        combine_paths(class_path, method_path).unwrap()
    }

    #[test]
    fn combines_class_and_method_paths_like_spring() {
        assert_eq!(path("/api", "/users"), "/api/users");
        assert_eq!(path("/api/", "/users"), "/api/users");
        assert_eq!(path("/api", "users"), "/api/users");
        assert_eq!(path("/api", "/"), "/api/");
        assert_eq!(path("/api/", "/"), "/api/");
        assert_eq!(path("/api", ""), "/api");
        assert_eq!(path("", "/users"), "/users");
        assert_eq!(path("/", "/users"), "/users");
        assert_eq!(path("", ""), "/");
        assert_eq!(path("api", "users"), "/api/users");
        assert_eq!(path("/hotels", "/booking"), "/hotels/booking");
        assert_eq!(path("/hotels", "booking"), "/hotels/booking");
        assert_eq!(path("/hotels/", "booking"), "/hotels/booking");
        assert_eq!(path("/hotel/", "/booking"), "/hotel/booking");
        assert_eq!(path("/user", "/user"), "/user/user");
        assert_eq!(path("/hotels", "*"), "/hotels/*");
        assert_eq!(path("/hotels", "{hotel}"), "/hotels/{hotel}");
        assert_eq!(path("/hotels/*", "booking"), "/hotels/booking");
        assert_eq!(path("/hotels/*", "/booking"), "/hotels/booking");
        assert_eq!(
            path("/hotels/**", "/booking/rooms"),
            "/hotels/booking/rooms"
        );
        assert_eq!(path("/*.html", "/hotel.html"), "/hotel.html");
        assert_eq!(path("/*.html", "/hotel"), "/hotel.html");
        assert_eq!(path("/*", "/foo/bar"), "/foo/bar");
        assert_eq!(path("/*", "foo/bar"), "/foo/bar");
        assert_eq!(path("/{foo}", "/bar"), "/{foo}/bar");
        assert_eq!(
            path("/hotels/*/booking", "{booking}"),
            "/hotels/*/booking/{booking}"
        );
        assert_eq!(path("/hotels/*", "{hotel}"), "/hotels/{hotel}");
        assert_eq!(path("/*.html", "/hotel.*"), "/hotel.html");
        assert_eq!(path("/**", "/*.html"), "/*.html");
        assert_eq!(path("/*", "/*.html"), "/*.html");
        assert_eq!(path("/*.*", "/*.html"), "/*.html");
        assert_eq!(path("/1.0", "/foo/test"), "/1.0/foo/test");
        assert_eq!(
            combine_paths("/*.html", "/other/hotel.html").unwrap_err(),
            "cannot combine patterns: /*.html and /other/hotel.html"
        );
        assert_eq!(path("/t?st", "/test"), "/test");
        assert_eq!(path("/t?st", "/toast"), "/t?st/toast");
        assert_eq!(path("/customer?", "/customers"), "/customers");
        assert_eq!(path("/customer?", "/customer"), "/customer?/customer");
        assert_eq!(path("/*.h?ml", "/hotel.html"), "/hotel.html");
    }

    #[test]
    fn class_verb_fills_in_a_request_mapping_without_one() {
        let verbs = effective_methods(&[HttpMethod::Get], &[]);
        let urls = format_url_lines(&["/api".into()], &["/users".into()], &verbs).unwrap();
        assert_eq!(verbs, vec![HttpMethod::Get]);
        assert_eq!(urls, vec!["GET /api/users".to_owned()]);
    }

    #[test]
    fn both_levels_keep_a_deduplicated_union_in_class_then_method_order() {
        let verbs = effective_methods(
            &[HttpMethod::Get, HttpMethod::Post],
            &[HttpMethod::Post, HttpMethod::Put, HttpMethod::Get],
        );
        let urls = format_url_lines(&["/api".into()], &["/users".into()], &verbs).unwrap();
        assert_eq!(
            verbs,
            vec![HttpMethod::Get, HttpMethod::Post, HttpMethod::Put]
        );
        assert_eq!(
            urls,
            vec![
                "GET /api/users".to_owned(),
                "POST /api/users".to_owned(),
                "PUT /api/users".to_owned()
            ]
        );
    }

    #[test]
    fn a_method_verb_outside_the_class_list_is_kept() {
        let verbs = effective_methods(&[HttpMethod::Get], &[HttpMethod::Post]);
        assert_eq!(verbs, vec![HttpMethod::Get, HttpMethod::Post]);
    }

    #[test]
    fn path_variables_keep_the_name_and_not_the_regex() {
        let (path, variables) = split_template("/orders/{id:[0-9]+}/files/{*path}");
        assert_eq!(path, "/orders/{id}/files/{path}");
        assert_eq!(variables[0].name, "id");
        assert_eq!(variables[0].pattern.as_deref(), Some("[0-9]+"));
        assert!(!variables[0].remainder);
        assert_eq!(variables[1].name, "path");
        assert!(variables[1].pattern.is_none());
        assert!(variables[1].remainder);
        let (nested, variables) = split_template("/n/{id:[0-9]{2}}");
        assert_eq!(nested, "/n/{id}");
        assert_eq!(variables[0].pattern.as_deref(), Some("[0-9]{2}"));
        assert_eq!(
            combine_paths("/api/{tenant:[a-z]+}", "/{id}").unwrap(),
            "/api/{tenant:[a-z]+}/{id}"
        );
    }

    #[test]
    fn repeated_verbs_are_listed_once() {
        let verbs = effective_methods(
            &[HttpMethod::Get, HttpMethod::Get],
            &[HttpMethod::Post, HttpMethod::Get],
        );
        assert_eq!(verbs, vec![HttpMethod::Get, HttpMethod::Post]);
    }

    #[test]
    fn catch_all_and_illegal_patterns_match_spring_6_2_8() {
        assert_eq!(path("/**", "/*.html"), "/*.html");
        assert_eq!(path("/*", "/*"), "/*");
        assert_eq!(
            path("/spring/*.html", "/spring/index.html"),
            "/spring/index.html"
        );
        assert!(combine_paths("/spring/*.html", "/index.html").is_err());
        assert!(combine_paths("/**", "/**").is_err());
        assert!(combine_paths("/{*path}", "/x").is_err());
        assert!(combine_paths("/**/foo", "/bar").is_err());
        assert_eq!(path("/{x}.*", "/a.html"), "/{x}.*/a.html");
        assert_eq!(path("/api", "/users/"), "/api/users/");
    }
}
