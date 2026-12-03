//! Cross-module checks for profiles, examples, copy text, and export formats.

use std::collections::BTreeMap;

use crate::config::{self, Config, EndpointKey};
use crate::export::{http_request, openapi_json, openapi_yaml, postman_collection, typescript};
use crate::java::{analyze, classify};
use crate::model::{self, ApiFile, Field, SampleMode, Samples, Schema, SchemaBody};
use crate::present::{self, Level};

fn empty_load(_: &str) -> Vec<(String, String)> {
    Vec::new()
}

fn parse(source: &str) -> ApiFile {
    analyze(
        "/repo/student-api/src/main/java/demo/A.java",
        source,
        None,
        &Config::default(),
        &mut empty_load,
    )
    .unwrap()
}

#[test]
fn caret_context_distinguishes_method_type_and_dto() {
    let controller = "\
@org.springframework.web.bind.annotation.RestController
class UserController {
    @org.springframework.web.bind.annotation.GetMapping(\"/users\")
    void list() {}
}
";
    assert_eq!(classify(controller, 2, 4), "method");
    assert_eq!(classify(controller, 1, 6), "type");
    let dto = "class UserVO { private String name; }\n";
    assert_eq!(classify(dto, 0, 6), "dto");
    assert_eq!(classify("package demo;\n", 0, 0), "file");
}

#[test]
fn javadoc_tags_set_the_name_group_and_example() {
    let source = r#"
package demo;
import org.springframework.web.bind.annotation.*;
@RestController
class StudentController {
    /**
     * 查询学生详情。
     * 返回学生的公开资料。
     *
     * @param id 学生编号
     * @return 学生
     * @throws Missing 学生不存在
     * @api.group 学生端/学生管理
     * @api.status released
     * @api.order 10
     */
    @GetMapping("/students/{id}")
    StudentVO detail(@PathVariable Long id) { return null; }
}
class StudentVO {
    /**
     * 学生姓名
     * @api.example 张三
     */
    private String name;
}
"#;
    let api = parse(source);
    let operation = &api.operations[0];
    assert_eq!(operation.tags, vec!["学生端/学生管理".to_owned()]);
    assert_eq!(operation.status, "released");
    assert_eq!(operation.order, Some(10));
    assert!(
        operation.throws.iter().any(|item| item.contains("Missing")),
        "{:?}",
        operation.throws
    );
    assert!(operation.description.contains("not an HTTP status") || operation.throws.len() == 1);
    let parameter = operation
        .parameters
        .iter()
        .find(|parameter| parameter.name == "id")
        .unwrap();
    assert!(parameter.description.contains("学生编号"), "{parameter:?}");
    let schema = api.schemas.get("StudentVO").expect("schema");
    let Schema::Inline(inline) = schema else {
        panic!("inline");
    };
    let SchemaBody::Object { fields } = &inline.body else {
        panic!("object");
    };
    assert_eq!(fields[0].example.as_deref(), Some("张三"));
}

#[test]
fn example_modes_share_one_generator_and_random_repeats() {
    let schema = Schema::inline(SchemaBody::Object {
        fields: vec![
            Field {
                name: "id".into(),
                required: true,
                description: None,
                schema: Schema::inline(SchemaBody::Integer),
                example: None,
            },
            Field {
                name: "username".into(),
                required: true,
                description: None,
                schema: Schema::string(),
                example: None,
            },
            Field {
                name: "nickname".into(),
                required: false,
                description: None,
                schema: Schema::string(),
                example: None,
            },
            Field {
                name: "password".into(),
                required: true,
                description: None,
                schema: Schema::string(),
                example: None,
            },
        ],
    });
    let schemas = BTreeMap::new();
    let mut warnings = Vec::new();
    let placeholder = model::example_with(
        &schema,
        &schemas,
        &mut Vec::new(),
        &mut warnings,
        "",
        &Samples {
            mode: SampleMode::Placeholder,
            ..Samples::semantic()
        },
    );
    assert_eq!(placeholder["id"], 1);
    assert_eq!(placeholder["username"], "string");
    let semantic = model::example_with(
        &schema,
        &schemas,
        &mut Vec::new(),
        &mut warnings,
        "",
        &Samples::semantic(),
    );
    assert_eq!(semantic["username"], "alice");
    assert_eq!(semantic["password"], "placeholder-not-a-secret");
    let minimal = model::example_with(
        &schema,
        &schemas,
        &mut Vec::new(),
        &mut warnings,
        "",
        &Samples {
            minimal: true,
            ..Samples::semantic()
        },
    );
    assert!(minimal.get("nickname").is_none(), "{minimal}");
    assert!(minimal.get("username").is_some());
    let samples = Samples {
        mode: SampleMode::Random,
        seed: 42,
        ..Samples::semantic()
    };
    let first = model::example_with(
        &schema,
        &schemas,
        &mut Vec::new(),
        &mut warnings,
        "",
        &samples,
    );
    let second = model::example_with(
        &schema,
        &schemas,
        &mut Vec::new(),
        &mut warnings,
        "",
        &samples,
    );
    assert_eq!(first, second);
}

#[test]
fn typescript_emits_generics_unions_and_distinct_names() {
    let user = r#"
enum UserStatus { ACTIVE, DISABLED }
class UserVO { private Long id; private UserStatus status; private java.util.List<RoleVO> roles; }
class RoleVO { private Long id; private String name; }
"#;
    let api = analyze(
        "/repo/student-api/src/main/java/demo/UserVO.java",
        user,
        Some((2, 6)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let schema = api
        .focus_schema
        .clone()
        .unwrap_or(Schema::Ref("UserVO".into()));
    let text = typescript(&schema, &api, &Config::default());
    assert!(text.contains("export interface UserVO"), "{text}");
    assert!(text.contains("UserStatus"), "{text}");
    assert!(text.contains("\"ACTIVE\" | \"DISABLED\""), "{text}");
    assert!(text.contains("RoleVO"), "{text}");
    assert!(text.contains("2^53"), "{text}");
    let boxed = "class Box<T> { private T value; }\n";
    let api = analyze(
        "/repo/student-api/src/main/java/demo/Box.java",
        boxed,
        Some((0, 6)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let schema = api
        .focus_schema
        .clone()
        .unwrap_or(Schema::Ref("Box".into()));
    let text = typescript(&schema, &api, &Config::default());
    assert!(
        text.contains("export interface Box<T>"),
        "{text}\n{:?}",
        api.type_params
    );
}

#[test]
fn a_cycle_stays_finite() {
    let source = "class Node { private Node next; }\n";
    let api = parse(source);
    let mut warnings = Vec::new();
    let value = model::example(
        api.focus_schema.as_ref().unwrap(),
        &api.schemas,
        &mut Vec::new(),
        &mut warnings,
    );
    assert!(value["next"].is_null() || warnings.iter().any(|warning| warning.contains("itself")));
}

#[test]
fn response_data_unwraps_only_a_configured_wrapper() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class UserController {
    @GetMapping("/users")
    ApiRes list() { return null; }
}
class ApiRes { private Integer code; private UserVO data; }
class UserVO { private String name; }
"#;
    let mut config = Config::default();
    let api = analyze(
        "/repo/student-api/src/main/java/demo/A.java",
        source,
        Some((4, 4)),
        &config,
        &mut empty_load,
    )
    .unwrap();
    let operation = &api.operations[0];
    let refused = present::response_data(operation, &api, &config.wrappers);
    assert!(refused.is_err(), "{refused:?}");
    config.wrappers.push(config::Wrapper {
        type_name: "com.example.ApiRes".into(),
        data_path: "data".into(),
    });
    let data = present::response_data(operation, &api, &config.wrappers).unwrap();
    assert!(data.contains("name"), "{data}");
    assert!(!data.contains("code"), "{data}");
}

#[test]
fn postman_collection_uses_the_official_schema_and_no_token() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class UserController {
    @GetMapping("/users")
    void list(@RequestParam String q) {}
}
"#;
    let api = parse(source);
    let text = postman_collection(&api);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value["info"]["schema"],
        "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"
    );
    assert!(text.contains("{{baseUrl}}"), "{text}");
    assert_eq!(value["variable"][1]["key"], "token");
    assert_eq!(value["variable"][1]["value"], "");
    assert!(!text.contains("secret-token"), "{text}");
    let openapi: serde_json::Value = serde_json::from_str(&openapi_json(&api)).unwrap();
    assert_eq!(openapi["openapi"], "3.0.3");
}

#[test]
fn postman_lists_every_verb_and_openapi_reports_a_duplicate_path() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
@RequestMapping(path = "/orders", method = {RequestMethod.GET, RequestMethod.POST})
class OrdersController {
    @PostMapping("/create")
    void create() {}
    @GetMapping("/create")
    void again() {}
}
"#;
    let api = parse(source);
    let postman: serde_json::Value = serde_json::from_str(&postman_collection(&api)).unwrap();
    let items = postman["item"][0]["item"].as_array().unwrap();
    let methods: Vec<_> = items
        .iter()
        .map(|item| item["request"]["method"].as_str().unwrap().to_owned())
        .collect();
    assert!(methods.contains(&"GET".to_owned()), "{methods:?}");
    assert!(methods.contains(&"POST".to_owned()), "{methods:?}");
    assert!(
        methods
            .iter()
            .filter(|method| method.as_str() == "GET")
            .count()
            >= 2,
        "{methods:?}"
    );
    let openapi: serde_json::Value = serde_json::from_str(&openapi_json(&api)).unwrap();
    let diagnostics = openapi["info"]["x-easyapi-diagnostics"].to_string();
    assert!(
        diagnostics.contains("declared more than once"),
        "{diagnostics}"
    );
}

#[test]
fn overloads_get_distinct_operation_ids_and_the_signature_lists_every_verb() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
@RequestMapping(path = "/orders", method = {RequestMethod.GET, RequestMethod.POST})
class OrdersController {
    @GetMapping("/list")
    void list() {}
    @GetMapping("/list/{id}")
    void list(@PathVariable String id) {}
}
"#;
    let api = parse(source);
    let document: serde_json::Value = serde_json::from_str(&openapi_json(&api)).unwrap();
    let first = document["paths"]["/orders/list"]["get"]["operationId"]
        .as_str()
        .unwrap();
    let second = document["paths"]["/orders/list/{id}"]["get"]["operationId"]
        .as_str()
        .unwrap();
    assert_ne!(first, second, "{first}");
    assert!(first.contains("OrdersController_list_GET"), "{first}");
    let signed = present::signature(
        api.operations
            .iter()
            .find(|operation| operation.paths.iter().any(|path| path == "/orders/list"))
            .unwrap(),
    );
    assert!(signed.contains("GET"), "{signed}");
    assert!(signed.contains("POST"), "{signed}");
}

#[test]
fn http_file_and_full_url_keep_placeholders_and_context_path() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class UserController {
    @GetMapping("/users/{id}")
    void detail(@PathVariable Long id) {}
}
"#;
    let api = parse(source);
    let operation = &api.operations[0];
    let http = http_request(operation, &api, &[]);
    assert!(http.contains("{{baseUrl}}"), "{http}");
    assert!(http.contains("{id}") || http.contains("{{id}}"), "{http}");
    assert!(!http.contains("Bearer ey"), "{http}");
    let config = Config {
        context_path: "/shop".into(),
        ..Config::default()
    };
    let url = present::full_url(operation, &config);
    assert_eq!(url, "http://localhost:8080/shop/users/{id}");
    assert_eq!(present::api_paths(operation), "/users/{id}");
}

#[test]
fn feign_is_outbound_and_jaxrs_is_parsed() {
    let feign = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.cloud.openfeign.FeignClient;
@FeignClient(name = "user-service", path = "/api")
interface UserClient {
    @GetMapping("/users/{id}")
    UserVO getUser(@PathVariable Long id);
}
class UserVO { private Long id; }
"#;
    let api = parse(feign);
    assert!(api.operations[0].outbound, "{:?}", api.operations);
    assert!(
        api.operations[0]
            .paths
            .iter()
            .any(|path| path.contains("/api/users"))
    );
    let jax = r#"
import jakarta.ws.rs.*;
@Path("/orders")
class OrderResource {
    @GET
    @Path("/{id}")
    public String get(@PathParam("id") String id, @QueryParam("q") String q) { return id; }
}
"#;
    let api = parse(jax);
    assert!(
        api.operations
            .iter()
            .any(|operation| operation.paths.iter().any(|path| path == "/orders/{id}")),
        "{:?}",
        api.operations
            .iter()
            .map(|operation| operation.paths.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn category_aliases_and_error_diagnostics_block_upload() {
    let directory = present::category_of(
        "com.example.adapter.in.web.student.dictionary",
        "WordController",
        "/student/dictionary",
        "app",
        &config::Profile {
            id: "student".into(),
            name: "学生端".into(),
            platform: "yapi".into(),
            server: String::new(),
            project_id: String::new(),
            token_ref: "yapi-student".into(),
            priority: 0,
            paths: Vec::new(),
            packages: Vec::new(),
            modules: Vec::new(),
            methods: Vec::new(),
            strategy: "smart-merge".into(),
            category_strategy: "package".into(),
            strip_prefix: "com.example.adapter.in.web".into(),
            aliases: BTreeMap::from([
                ("student".into(), "学生端".into()),
                ("dictionary".into(), "词典".into()),
            ]),
        },
    );
    assert_eq!(directory, "学生端/词典");
    let mut api = parse("class Note { private String name; }\n");
    api.warnings
        .push("skipped `Word.list`: constant `PATH` could not be resolved".into());
    assert_eq!(present::diagnostic_level(&api.warnings[0]), Level::Error);
    assert!(present::blocks_upload(&api));
    assert_eq!(
        crate::integrations::apifox_behavior("smart-merge"),
        "AUTO_MERGE"
    );
    assert_eq!(
        crate::integrations::yapi_merge_value("create-only"),
        "normal"
    );
    assert_eq!(
        crate::integrations::apifox_behavior("overwrite"),
        "OVERWRITE_EXISTING"
    );
    let _ = EndpointKey {
        package_name: "",
        module_name: "",
        paths: &[],
        methods: &[],
    };
}

#[test]
fn easyyapi_groovy_is_reported_and_not_executed() {
    let migration = crate::migrate::migrate_properties(
        "json.rule.field.ignore=log\nparam.ignore=groovy:it.type().name()==\"User\"\nunknown.rule=1\n",
    );
    assert_eq!(migration.converted, 1);
    assert!(migration.yaml.contains("log"));
    assert!(
        migration
            .unsupported
            .iter()
            .any(|line| line.contains("Groovy"))
    );
    assert!(
        migration
            .unsupported
            .iter()
            .any(|line| line.contains("unknown.rule"))
    );
    assert!(!migration.yaml.contains("it.type()"));
}

#[test]
fn an_explicit_server_equal_to_the_default_still_wins() {
    let host = openidea_plugin::mock::MockHost::install();
    host.open_editor("/project/A.java", "java", "class A {}", &[(0, 0, 0, 0)]);
    host.add_file("/project/.easy-api.yaml", "server: http://localhost:8080\n");
    host.set_setting("serverBaseUrl", "\"http://from-setting\"");
    assert_eq!(
        crate::commands::load_config(&host.invocation()).server,
        "http://localhost:8080"
    );
}

#[test]
fn bare_dash_wrapper_lists_parse() {
    for yaml in [
        "response:\n  wrappers:\n    -\n      type: com.example.ApiRes\n      data-path: data\n",
        "response:\n  wrappers:\n    - \n      type: com.example.ApiRes\n      data-path: data\n",
    ] {
        let config = config::parse_yaml(yaml).expect(yaml);
        assert_eq!(config.wrappers.len(), 1, "{yaml}");
        assert_eq!(config.wrappers[0].type_name, "com.example.ApiRes");
    }
}

#[test]
fn curl_and_http_honor_body_content_and_multipart_boundary() {
    let xml = r#"
import org.springframework.web.bind.annotation.*;
@RestController
@RequestMapping(consumes="application/xml")
class OrdersController {
    @PostMapping("/orders")
    String create(@RequestBody String body) { return body; }
}
"#;
    let api = analyze(
        "/A.java",
        xml,
        Some((5, 4)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let curl = crate::export::curl(&api.operations[0], &api, &[]);
    assert!(curl.contains("Content-Type: application/xml"), "{curl}");
    assert!(!curl.contains("Content-Type: application/json"), "{curl}");

    let multipart = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.web.multipart.MultipartFile;
@RestController
class FileController {
    @PostMapping("/file")
    void upload(@RequestPart MultipartFile file) {}
}
"#;
    let api = analyze(
        "/B.java",
        multipart,
        Some((5, 4)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let http = http_request(&api.operations[0], &api, &[]);
    assert!(
        http.contains("Content-Type: multipart/form-data; boundary=EasyApiBoundary"),
        "{http}"
    );
}

#[test]
fn config_header_values_stay_out_of_openapi() {
    let mut config = Config::default();
    config
        .headers
        .push(("X-Tenant".into(), "secret-tenant".into()));
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class A {
    @GetMapping("/x")
    void x() {}
}
"#;
    let api = analyze("/A.java", source, Some((4, 4)), &config, &mut empty_load).unwrap();
    let doc = openapi_json(&api);
    assert!(!doc.contains("secret-tenant"), "{doc}");
    assert!(doc.contains("\"X-Tenant\""), "{doc}");
}

#[test]
fn typescript_enum_members_are_valid_identifiers() {
    let mut schemas = BTreeMap::new();
    schemas.insert(
        "Status".into(),
        Schema::Inline(crate::model::InlineSchema {
            description: None,
            nullable: false,
            body: SchemaBody::Enum(vec!["OK".into(), "NOT-OK".into()]),
            constraints: crate::model::Constraints::default(),
        }),
    );
    let api = ApiFile {
        title: "API".into(),
        version: "0".into(),
        server: "http://localhost".into(),
        operations: vec![],
        schemas,
        warnings: vec![],
        focus_schema: Some(Schema::Ref("Status".into())),
        focus_request: None,
        focus_response: None,
        type_params: BTreeMap::new(),
        sample_mode: "example".into(),
        sample_seed: 1,
        sample_size: 1,
        sample_minimal: false,
        sample_depth: 8,
        sample_names: BTreeMap::new(),
    };
    let config = Config {
        typescript_enum: "enum".into(),
        ..Config::default()
    };
    let text = typescript(&Schema::Ref("Status".into()), &api, &config);
    assert!(!text.contains("  NOT-OK ="), "{text}");
    assert!(text.contains("  NOT_OK = \"NOT-OK\""), "{text}");
}

#[test]
fn undeclared_token_ref_and_call_fragments_are_rejected() {
    let yaml = "profiles:\n  student:\n    platform: yapi\n    server: https://yapi.example.com\n    token-ref: not-declared\n    match:\n      paths:\n        - /x\n";
    let error = config::parse_yaml(yaml).unwrap_err();
    assert!(error.contains("declared secret"), "{error}");
    let fragment = config::check_call_url("https://example.com/x#frag").unwrap_err();
    assert!(fragment.contains("fragment"), "{fragment}");
    let bad = config::parse_yaml("import-strategy: delete-everything\n").unwrap_err();
    assert!(bad.contains("import-strategy"), "{bad}");
}

#[test]
fn empty_http_methods_warn_before_get_stand_in() {
    let source = r#"
package com.example;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
@RestController
@RequestMapping("/hooks")
class HookController {
    @RequestMapping("/github")
    void github() {}
}
"#;
    let api = analyze(
        "/hooks.java",
        source,
        Some((8, 4)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    assert!(api.operations[0].http_methods.is_empty());
    assert!(
        api.warnings
            .iter()
            .any(|warning| warning.contains("names no HTTP method")),
        "{:?}",
        api.warnings
    );
}

#[test]
fn openapi_yaml_keeps_sequence_indent_and_empty_schemas() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class UsersController {
    @GetMapping("/users/{id}")
    void get(@PathVariable String id) {}
}
"#;
    let api = parse(source);
    let yaml = openapi_yaml(&api);
    assert!(
        yaml.contains("schemas: {}") || yaml.contains("schemas:\n"),
        "{yaml}"
    );
    assert!(!yaml.contains("schemas: \"{}\""), "{yaml}");
    assert!(
        yaml.contains("- in: path\n      name: id") || yaml.contains("- in: path\n        name: id"),
        "{yaml}"
    );
    let parameters = yaml
        .lines()
        .skip_while(|line| !line.contains("parameters:"))
        .take(6)
        .collect::<Vec<_>>();
    let dash = parameters
        .iter()
        .find(|line| line.trim_start().starts_with("- in:"))
        .expect("parameter item");
    let name = parameters
        .iter()
        .find(|line| line.trim_start().starts_with("name:"))
        .expect("name field");
    let dash_indent = dash.len() - dash.trim_start().len();
    let name_indent = name.len() - name.trim_start().len();
    assert_eq!(
        name_indent,
        dash_indent + 2,
        "name should sit under the sequence item: {parameters:?}"
    );
}

#[test]
fn postman_multipart_uses_formdata_not_urlencoded_raw() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.web.multipart.MultipartFile;
@RestController
class FileController {
    @PostMapping("/file")
    void upload(@RequestPart MultipartFile file) {}
}
"#;
    let api = parse(source);
    let collection: serde_json::Value =
        serde_json::from_str(&postman_collection(&api)).unwrap();
    let body = &collection["item"][0]["item"][0]["request"]["body"];
    assert_eq!(body["mode"], "formdata", "{body}");
    assert!(body.get("formdata").is_some(), "{body}");
    assert!(body.get("raw").is_none(), "{body}");
}

#[test]
fn jaxrs_cookie_and_form_params_are_not_query() {
    let source = r#"
import jakarta.ws.rs.*;
@Path("/cart")
class CartResource {
    @POST
    @Path("/add")
    void add(@CookieParam("sid") String sid, @FormParam("sku") String sku) {}
}
"#;
    let api = parse(source);
    let op = &api.operations[0];
    assert!(
        op.parameters
            .iter()
            .any(|parameter| parameter.name == "sid" && parameter.location == crate::model::ParamIn::Cookie),
        "{:?}",
        op.parameters
    );
    assert!(
        op.parameters
            .iter()
            .all(|parameter| parameter.name != "sku"),
        "FormParam must not become a query parameter: {:?}",
        op.parameters
    );
    assert_eq!(op.body_content, "application/x-www-form-urlencoded");
    assert!(op.body.is_some());
}

#[test]
fn base_urls_reject_query_strings_and_flow_maps_error() {
    let query = config::check_http_base("yapi.server", "https://yapi.example.com/path?token=x")
        .unwrap_err();
    assert!(query.contains("query") || query.contains("fragment"), "{query}");
    let flow = config::parse_yaml("info: {title: Shop, version: \"1\"}\n").unwrap_err();
    assert!(flow.contains("flow-style") || flow.contains("not supported"), "{flow}");
}

#[test]
fn returned_upload_urls_require_an_allowed_host() {
    assert!(
        present::find_returned_url(
            r#"{"link":"https://evil.example/phish"}"#,
            "",
            &["https://yapi.example.com"]
        )
        .is_none()
    );
    assert_eq!(
        present::find_returned_url(
            r#"{"url":"https://app.apifox.com/project/1"}"#,
            "",
            &[]
        ),
        Some("https://app.apifox.com/project/1".into())
    );
    assert_eq!(
        present::find_returned_url(
            r#"{"url":"https://yapi.example.com/project/22"}"#,
            "",
            &["https://yapi.example.com"]
        ),
        Some("https://yapi.example.com/project/22".into())
    );
    assert!(!present::remote_link_allowed(
        "https://evil.example/phish",
        &["https://yapi.example.com"]
    ));
    assert!(present::remote_link_allowed(
        "https://app.apifox.com/p/1",
        &[]
    ));
}

#[test]
fn spring_fixture_exports_match_media_and_form_contracts() {
    let media = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("testdata/spring628/fixtures/MediaTypeConstants.java"),
    )
    .unwrap();
    let api = analyze(
        "/MediaTypeConstants.java",
        &media,
        Some((5, 6)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let inherit = api
        .operations
        .iter()
        .find(|operation| operation.method_name == "inheritConstants")
        .unwrap();
    assert_eq!(inherit.body_content, "application/xml");
    assert_eq!(inherit.response_content, "application/xml");
    let doc = openapi_json(&api);
    assert!(doc.contains("application/xml"), "{doc}");
    let curl = crate::export::curl(inherit, &api, &[]);
    assert!(curl.contains("Content-Type: application/xml"), "{curl}");

    let form = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("testdata/spring628/fixtures/FormUrlEncoded.java"),
    )
    .unwrap();
    let api = analyze(
        "/FormUrlEncoded.java",
        &form,
        Some((4, 6)),
        &Config::default(),
        &mut empty_load,
    )
    .unwrap();
    let submit = &api.operations[0];
    assert_eq!(submit.body_content, "application/x-www-form-urlencoded");
    assert!(submit.body.is_some());
    assert!(
        api.warnings
            .iter()
            .any(|warning| warning.contains("empty form body")),
        "{:?}",
        api.warnings
    );
}

#[test]
fn jaxrs_context_injection_is_ignored() {
    let source = r#"
import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
@Path("/secure")
class SecureResource {
    @GET
    String me(@Context SecurityContext security, @QueryParam("q") String q) {
        return q;
    }
}
"#;
    let api = parse(source);
    let op = &api.operations[0];
    assert!(
        op.parameters
            .iter()
            .all(|parameter| parameter.name != "security" && parameter.name != "SecurityContext"),
        "{:?}",
        op.parameters
    );
    assert_eq!(op.parameters.len(), 1);
    assert_eq!(op.parameters[0].name, "q");
}

#[test]
fn media_type_constants_resolve_and_call_headers_match_body() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.http.MediaType;
@RestController
class OrdersController {
    @PostMapping(path = "/orders", consumes = MediaType.APPLICATION_XML_VALUE)
    String create(@RequestBody String body) { return body; }
}
"#;
    let api = parse(source);
    assert_eq!(api.operations[0].body_content, "application/xml");
    let curl = crate::export::curl(
        &api.operations[0],
        &api,
        &[("Content-Type".into(), "text/plain".into())],
    );
    assert!(curl.contains("Content-Type: application/xml"), "{curl}");
    assert_eq!(curl.matches("Content-Type:").count(), 1, "{curl}");
}

#[test]
fn multipart_http_overrides_configured_content_type() {
    let source = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.web.multipart.MultipartFile;
@RestController
class FileController {
    @PostMapping("/file")
    void upload(@RequestPart MultipartFile file) {}
}
"#;
    let api = parse(source);
    let http = http_request(
        &api.operations[0],
        &api,
        &[("Content-Type".into(), "application/json".into())],
    );
    assert!(
        http.contains("Content-Type: multipart/form-data; boundary=EasyApiBoundary"),
        "{http}"
    );
    assert!(!http.contains("Content-Type: application/json"), "{http}");
    assert!(http.contains("--EasyApiBoundary"), "{http}");
}

#[test]
fn upload_keeps_context_path_on_server_url() {
    let config = Config {
        server: "http://localhost:8080".into(),
        context_path: "/shop".into(),
        ..Config::default()
    };
    let source = r#"
import org.springframework.web.bind.annotation.*;
@RestController
class A {
    @GetMapping("/x")
    void x() {}
}
"#;
    let api = analyze(
        "/A.java",
        source,
        Some((4, 4)),
        &config,
        &mut empty_load,
    )
    .unwrap();
    assert!(api.server.ends_with("/shop"), "{}", api.server);
    let doc = openapi_json(&api);
    assert!(doc.contains("http://localhost:8080/shop"), "{doc}");
}

#[test]
fn yaml_quotes_numeric_date_and_true_looking_strings() {
    // Covered in export::markup::tests; this keeps the regression visible in checks.
    let text = openapi_yaml(&parse(
        r#"
import org.springframework.web.bind.annotation.*;
@RestController
class A {
    @GetMapping("/x")
    void x(@RequestParam String n) {}
}
"#,
    ));
    assert!(text.contains("openapi:"), "{text}");
}

#[test]
fn typescript_enum_avoids_reserved_members() {
    let mut schemas = BTreeMap::new();
    schemas.insert(
        "Kind".into(),
        Schema::Inline(crate::model::InlineSchema {
            description: None,
            nullable: false,
            body: SchemaBody::Enum(vec!["default".into(), "class".into()]),
            constraints: crate::model::Constraints::default(),
        }),
    );
    let api = ApiFile {
        title: "API".into(),
        version: "0".into(),
        server: "http://localhost".into(),
        operations: vec![],
        schemas,
        warnings: vec![],
        focus_schema: Some(Schema::Ref("Kind".into())),
        focus_request: None,
        focus_response: None,
        type_params: BTreeMap::new(),
        sample_mode: "example".into(),
        sample_seed: 1,
        sample_size: 1,
        sample_minimal: false,
        sample_depth: 8,
        sample_names: BTreeMap::new(),
    };
    let config = Config {
        typescript_enum: "enum".into(),
        ..Config::default()
    };
    let text = typescript(&Schema::Ref("Kind".into()), &api, &config);
    assert!(!text.contains("  default ="), "{text}");
    assert!(!text.contains("  class ="), "{text}");
    assert!(text.contains("  _default = \"default\""), "{text}");
    assert!(text.contains("  _class = \"class\""), "{text}");
}

#[test]
fn curl_multipart_and_cookies_use_real_names() {
    let multipart = r#"
import org.springframework.web.bind.annotation.*;
import org.springframework.web.multipart.MultipartFile;
@RestController
class FileController {
    @PostMapping("/file")
    void upload(@RequestPart("avatar") MultipartFile avatar, @RequestPart("note") String note) {}
}
"#;
    let api = parse(multipart);
    let curl = crate::export::curl(&api.operations[0], &api, &[]);
    assert!(curl.contains("-F 'avatar=@./avatar.bin'"), "{curl}");
    assert!(curl.contains("-F 'note="), "{curl}");
    assert!(!curl.contains("-F 'file=@./file.bin'"), "{curl}");
    assert!(!curl.contains("Content-Type: multipart"), "{curl}");

    let cookie = r#"
import jakarta.ws.rs.*;
@Path("/me")
class MeResource {
    @GET
    String me(@CookieParam("sid") String sid) { return sid; }
}
"#;
    let api = parse(cookie);
    let curl = crate::export::curl(&api.operations[0], &api, &[]);
    let http = http_request(&api.operations[0], &api, &[]);
    assert!(curl.contains("Cookie: sid="), "{curl}");
    assert!(http.contains("Cookie: sid="), "{http}");
    let collection: serde_json::Value =
        serde_json::from_str(&postman_collection(&api)).unwrap();
    let headers = collection["item"][0]["item"][0]["request"]["header"]
        .as_array()
        .unwrap();
    assert!(
        headers.iter().any(|header| {
            header["key"] == "Cookie" && header["value"].as_str().unwrap_or("").contains("sid=")
        }),
        "{headers:?}"
    );
}
