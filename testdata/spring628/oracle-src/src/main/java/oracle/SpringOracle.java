package oracle;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;
import java.util.stream.Collectors;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.SerializationFeature;
import fixtures.CombineControllers;
import org.springframework.context.annotation.AnnotationConfigApplicationContext;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.http.MediaType;
import org.springframework.mock.web.MockServletContext;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.context.support.AnnotationConfigWebApplicationContext;
import org.springframework.web.servlet.mvc.condition.ConsumesRequestCondition;
import org.springframework.web.servlet.mvc.condition.HeadersRequestCondition;
import org.springframework.web.servlet.mvc.condition.ParamsRequestCondition;
import org.springframework.web.servlet.mvc.condition.ProducesRequestCondition;
import org.springframework.web.servlet.mvc.condition.RequestMethodsRequestCondition;
import org.springframework.web.servlet.mvc.method.RequestMappingInfo;
import org.springframework.web.servlet.mvc.method.annotation.RequestMappingHandlerMapping;
import org.springframework.web.util.pattern.PathPattern;
import org.springframework.web.util.pattern.PathPatternParser;

/**
 * Dump Spring Framework 6.2.8 combine and RequestMappingHandlerMapping results
 * so EasyApi can compare against the same cases.
 */
public final class SpringOracle {
	private SpringOracle() {
	}

	public static void main(String[] args) throws Exception {
		Path out = Path.of(args.length > 0 ? args[0] : "spring628-oracle.json");
		Map<String, Object> report = new LinkedHashMap<>();
		report.put("springVersion", org.springframework.core.SpringVersion.getVersion());
		report.put("pathCombines", pathCombines());
		report.put("methodCombines", methodCombines());
		report.put("mediaCombines", mediaCombines());
		report.put("constraintCombines", constraintCombines());
		report.put("requestMappingInfos", requestMappingInfos());
		report.put("handlerMappings", handlerMappings());

		ObjectMapper mapper = new ObjectMapper().enable(SerializationFeature.INDENT_OUTPUT);
		Files.writeString(out, mapper.writeValueAsString(report) + "\n");
		System.out.println("wrote " + out.toAbsolutePath());
		System.out.println("spring " + report.get("springVersion"));
		System.out.println("handlerMappings " + ((List<?>) report.get("handlerMappings")).size());
	}

	private static List<Map<String, Object>> pathCombines() {
		PathPatternParser parser = new PathPatternParser();
		String[][] cases = {
				{"", ""},
				{"/hotels", ""},
				{"", "/hotels"},
				{"/hotels", "/booking"},
				{"/hotels", "booking"},
				{"/hotels/", "booking"},
				{"/1.0", "/foo/test"},
				{"/", "/hotel"},
				{"/hotel/", "/booking"},
				{"/user", "/user"},
				{"/hotels", "*"},
				{"/hotels", "{hotel}"},
				{"/hotels", "{hotel}.*"},
				{"/hotels/*", "booking"},
				{"/hotels/*", "/booking"},
				{"/hotels/**", "/booking/rooms"},
				{"/*.html", "/hotel.html"},
				{"/*.html", "/hotel"},
				{"/*", "/foo/bar"},
				{"/*", "foo/bar"},
				{"/{foo:.*[^0-9].*}", "/edit/"},
				{"/{foo}", "/bar"},
				{"/hotels/*/booking", "{booking}"},
				{"/hotels/*", "{hotel}"},
				{"/*.html", "/hotel.*"},
				{"/**", "/*.html"},
				{"/*", "/*.html"},
				{"/*.*", "/*.html"},
				{"/api", "/"},
				{"/api/", "/"},
				{"/", "/"},
				{"/api", "users"},
				{"api", "users"},
				{"/api/{tenant}", "/{id}"},
				{"/api/{tenant:[a-z]+}", "/{id}"},
				{"/*.html", "/other/hotel.html"},
				{"/*.html", "/*.txt"},
				{"/a/b/c/*.html", "/d/e/f/hotel.*"},
				{"/*", "/"},
				{"/**", "/"},
				{"/", "hotel"},
				{"/projects/*", "/spring-framework"},
				{"/projects/*.html", "/spring-framework.html"},
				{"/projects/**", "/*.html"},
				{"/projects/*", "/{project}"},
				{"/projects/*.html", "/spring-framework.*"},
				{"/projects/*/releases", "/{id}"},
				{"/web/{id:foo(bar)?}", "/goo"},
				{"/api/", "users"},
				{"/api", "/users/"},
				{"/api/", "/users/"},
				{"/a.b", "/c"},
				{"/*.jsp", "/index"},
				{"/resources/**", "/static/file.js"},
				{"/{foo:[a-z]{2}}", "/{bar}"},
				{"/*/foo", "/bar"},
				{"/*/foo", "bar"},
				{"/spring/*.html", "/spring/index.html"},
				{"/spring/*.html", "/index.html"},
				{"/*.html", "/dir/hotel.html"},
				{"", "booking"},
				{"booking", ""},
				{"/hotel", "/"},
				{"/**", "/**"},
				{"/*", "/*"},
				{"/*.*", "/test.html"},
				{"/{x}.*", "/a.html"},
				{"/test.{ext}", "/doc"},
				{"/projects/*", "/spring-framework.html"},
				{"/**/foo", "/bar"},
				{"/{*path}", "/x"},
				{"/files/{*path}", "/extra"},
				{"/foo/{*path}", ""},
				{"/foo", "/{*path}"},
				{"/{*a}", "/{*b}"},
				{"/{hotel}/booking", "{booking}"},
				{"/{hotel}/booking", "/{booking}"},
				{"/customer*", "/customer"},
				{"/customer*", "/-id"},
				{"/{filename:\\w+}.jsp", "/test"},
				{"/resources/**", "file.js"},
				{"/resources/**", "/file.js"},
				{"/{id}/edit", "/go"},
				{"/api/v{version:\\d+}", "/users"},
				{"/shops/{shopId}", "/items/{itemId}"},
				{"/a/{*path}", "/b"},
				{"/**", "/a/b"},
				{"/*", "/a/b/c"},
				{"/static/**", "/**"},
				{"/{*path}", ""},
				{"", "/{*path}"},
				{"/files/{*path}", ""},
				{"/one/{two}/three", "/four"},
				{"/*.do", "/test.do"},
				{"/*.do", "/test.*"},
				{"/*.do", "/*.jsp"},
				{"/spring/*/test", "/other"},
				{"/{x}.{y}", "/a.b"},
				{"/t?st", "/test"},
				{"/t?st", "/toast"},
				{"/customer?", "/customers"},
				{"/customer?", "/customer"},
				{"/*.h?ml", "/hotel.html"},
		};
		List<Map<String, Object>> rows = new ArrayList<>();
		for (String[] pair : cases) {
			Map<String, Object> row = new LinkedHashMap<>();
			row.put("classPath", pair[0]);
			row.put("methodPath", pair[1]);
			try {
				PathPattern left = parser.parse(pair[0]);
				PathPattern right = parser.parse(pair[1]);
				row.put("ok", true);
				row.put("path", left.combine(right).getPatternString());
			}
			catch (RuntimeException ex) {
				row.put("ok", false);
				row.put("error", ex.getClass().getSimpleName() + ": " + ex.getMessage());
			}
			rows.add(row);
		}
		return rows;
	}

	private static List<Map<String, Object>> methodCombines() {
		List<RequestMethod[]> lefts = List.of(
				new RequestMethod[] {},
				new RequestMethod[] {RequestMethod.GET},
				new RequestMethod[] {RequestMethod.POST},
				new RequestMethod[] {RequestMethod.GET, RequestMethod.POST},
				new RequestMethod[] {RequestMethod.POST, RequestMethod.GET},
				new RequestMethod[] {RequestMethod.GET, RequestMethod.POST, RequestMethod.PUT},
				new RequestMethod[] {RequestMethod.GET, RequestMethod.GET, RequestMethod.POST}
		);
		List<RequestMethod[]> rights = List.of(
				new RequestMethod[] {},
				new RequestMethod[] {RequestMethod.GET},
				new RequestMethod[] {RequestMethod.POST},
				new RequestMethod[] {RequestMethod.PUT},
				new RequestMethod[] {RequestMethod.POST, RequestMethod.PUT, RequestMethod.GET},
				new RequestMethod[] {RequestMethod.DELETE},
				new RequestMethod[] {RequestMethod.PATCH},
				new RequestMethod[] {RequestMethod.GET, RequestMethod.DELETE}
		);
		List<Map<String, Object>> rows = new ArrayList<>();
		for (RequestMethod[] left : lefts) {
			for (RequestMethod[] right : rights) {
				RequestMethodsRequestCondition combined =
						new RequestMethodsRequestCondition(left).combine(new RequestMethodsRequestCondition(right));
				Map<String, Object> row = new LinkedHashMap<>();
				row.put("classMethods", names(left));
				row.put("methodMethods", names(right));
				row.put("combined", names(combined.getMethods().toArray(RequestMethod[]::new)));
				rows.add(row);
			}
		}
		return rows;
	}

	private static List<Map<String, Object>> mediaCombines() {
		List<Map<String, Object>> rows = new ArrayList<>();
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {"application/json"}, "consumes"));
		rows.add(mediaRow(new String[] {}, new String[] {"application/json"}, "consumes"));
		rows.add(mediaRow(new String[] {}, new String[] {}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml", "text/xml"}, new String[] {"application/json"}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {"application/xml", "application/json"}, "consumes"));
		rows.add(mediaRow(new String[] {"text/plain;charset=UTF-8"}, new String[] {}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {}, "produces"));
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {"application/json"}, "produces"));
		rows.add(mediaRow(new String[] {}, new String[] {"text/plain"}, "produces"));
		rows.add(mediaRow(new String[] {}, new String[] {}, "produces"));
		rows.add(mediaRow(new String[] {"application/xml", "text/xml"}, new String[] {"application/json"}, "produces"));
		rows.add(mediaRow(new String[] {"text/plain;charset=UTF-8"}, new String[] {}, "produces"));
		rows.add(mediaRow(new String[] {"application/json"}, new String[] {"text/plain;charset=UTF-8"}, "produces"));
		rows.add(mediaRow(new String[] {"!application/json"}, new String[] {}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml"}, new String[] {"!application/xml"}, "consumes"));
		rows.add(mediaRow(new String[] {"application/xml", "!application/json"}, new String[] {}, "consumes"));
		rows.add(mediaRow(new String[] {}, new String[] {"!text/plain", "application/json"}, "produces"));
		return rows;
	}

	private static Map<String, Object> mediaRow(String[] classMedia, String[] methodMedia, String kind) {
		Map<String, Object> row = new LinkedHashMap<>();
		row.put("kind", kind);
		row.put("class", Arrays.asList(classMedia));
		row.put("method", Arrays.asList(methodMedia));
		if ("consumes".equals(kind)) {
			ConsumesRequestCondition combined =
					new ConsumesRequestCondition(classMedia).combine(new ConsumesRequestCondition(methodMedia));
			row.put("combined", combined.getConsumableMediaTypes().stream().map(MediaType::toString).toList());
		}
		else {
			ProducesRequestCondition combined =
					new ProducesRequestCondition(classMedia).combine(new ProducesRequestCondition(methodMedia));
			row.put("combined", combined.getProducibleMediaTypes().stream().map(MediaType::toString).toList());
		}
		return row;
	}

	private static List<Map<String, Object>> constraintCombines() {
		List<Map<String, Object>> rows = new ArrayList<>();
		ParamsRequestCondition params = new ParamsRequestCondition("token").combine(new ParamsRequestCondition("id"));
		HeadersRequestCondition headers = new HeadersRequestCondition("X-Tenant").combine(new HeadersRequestCondition("X-Trace"));
		Map<String, Object> paramsRow = new LinkedHashMap<>();
		paramsRow.put("kind", "params");
		paramsRow.put("combined", params.getExpressions().stream().map(Object::toString).toList());
		rows.add(paramsRow);
		Map<String, Object> headersRow = new LinkedHashMap<>();
		headersRow.put("kind", "headers");
		headersRow.put("combined", headers.getExpressions().stream().map(Object::toString).toList());
		rows.add(headersRow);
		ParamsRequestCondition expr = new ParamsRequestCondition("a=1", "b!=2", "!debug");
		Map<String, Object> exprRow = new LinkedHashMap<>();
		exprRow.put("kind", "params-expr");
		exprRow.put("combined", expr.getExpressions().stream().map(Object::toString).toList());
		rows.add(exprRow);
		HeadersRequestCondition headerExpr = new HeadersRequestCondition("X-Tenant=acme", "Accept=text/plain");
		Map<String, Object> headerExprRow = new LinkedHashMap<>();
		headerExprRow.put("kind", "headers-expr");
		headerExprRow.put("combined", headerExpr.getExpressions().stream().map(Object::toString).toList());
		rows.add(headerExprRow);
		return rows;
	}

	private static List<Map<String, Object>> requestMappingInfos() {
		List<Map<String, Object>> rows = new ArrayList<>();
		rows.add(infoRow("inherited-post",
				RequestMappingInfo.paths("/hooks").methods(RequestMethod.POST).build(),
				RequestMappingInfo.paths("/ping").build()));
		rows.add(infoRow("class-get-post-method-post",
				RequestMappingInfo.paths("/api").methods(RequestMethod.GET, RequestMethod.POST).build(),
				RequestMappingInfo.paths("/create").methods(RequestMethod.POST).build()));
		rows.add(infoRow("class-get-method-post",
				RequestMappingInfo.paths("/api").methods(RequestMethod.GET).build(),
				RequestMappingInfo.paths("/create").methods(RequestMethod.POST).build()));
		rows.add(infoRow("cartesian",
				RequestMappingInfo.paths("/a", "/b").build(),
				RequestMappingInfo.paths("/x", "/y").methods(RequestMethod.GET).build()));
		rows.add(infoRow("empty-empty",
				RequestMappingInfo.paths().build(),
				RequestMappingInfo.paths().build()));
		rows.add(infoRow("wildcard",
				RequestMappingInfo.paths("/hotels/*").build(),
				RequestMappingInfo.paths("/booking").methods(RequestMethod.GET).build()));
		rows.add(infoRow("root-class",
				RequestMappingInfo.paths("/").build(),
				RequestMappingInfo.paths("/hotel").methods(RequestMethod.GET).build()));
		rows.add(infoRow("media-override",
				RequestMappingInfo.paths("/api").consumes("application/xml").produces("application/xml").build(),
				RequestMappingInfo.paths("/json").methods(RequestMethod.POST)
						.consumes("application/json").produces("application/json").build()));
		rows.add(infoRow("media-inherit",
				RequestMappingInfo.paths("/api").consumes("application/xml").produces("application/xml").build(),
				RequestMappingInfo.paths("/xml").methods(RequestMethod.POST).build()));
		rows.add(infoRow("params-headers-union",
				RequestMappingInfo.paths("/secure").params("token").headers("X-Tenant").build(),
				RequestMappingInfo.paths("/item").methods(RequestMethod.GET).params("id").headers("X-Trace").build()));
		rows.add(infoRow("head-options-trace",
				RequestMappingInfo.paths("/verbs").methods(RequestMethod.HEAD, RequestMethod.OPTIONS).build(),
				RequestMappingInfo.paths("/meta").methods(RequestMethod.TRACE).build()));
		rows.add(infoRow("trailing-slash-cartesian",
				RequestMappingInfo.paths("/one/", "/two").build(),
				RequestMappingInfo.paths("three/", "/four").methods(RequestMethod.GET).build()));
		rows.add(infoRow("regex-path",
				RequestMappingInfo.paths("/files").build(),
				RequestMappingInfo.paths("/{id:[0-9]+}").methods(RequestMethod.GET).build()));
		rows.add(infoRow("remainder-path",
				RequestMappingInfo.paths("/files").build(),
				RequestMappingInfo.paths("/{*path}").methods(RequestMethod.GET).build()));
		rows.add(infoRow("empty-method-array",
				RequestMappingInfo.paths("/api").methods().build(),
				RequestMappingInfo.paths("/any").methods().build()));
		rows.add(infoRow("negated-params",
				RequestMappingInfo.paths("/flags").params("!debug").build(),
				RequestMappingInfo.paths("/run").methods(RequestMethod.POST).params("env").build()));
		return rows;
	}

	private static Map<String, Object> infoRow(String name, RequestMappingInfo type, RequestMappingInfo method) {
		RequestMappingInfo combined = type.combine(method);
		Map<String, Object> row = new LinkedHashMap<>();
		row.put("name", name);
		row.put("paths", new TreeSet<>(combined.getPatternValues()));
		row.put("methods", combined.getMethodsCondition().getMethods().stream().map(Enum::name).toList());
		row.put("consumes", combined.getConsumesCondition().getConsumableMediaTypes().stream()
				.map(MediaType::toString).toList());
		row.put("produces", combined.getProducesCondition().getProducibleMediaTypes().stream()
				.map(MediaType::toString).toList());
		row.put("params", combined.getParamsCondition().getExpressions().stream().map(Object::toString).toList());
		row.put("headers", combined.getHeadersCondition().getExpressions().stream()
				.filter(expression -> !expression.toString().equalsIgnoreCase("content-type")
						&& !expression.toString().equalsIgnoreCase("accept"))
				.map(Object::toString).toList());
		return row;
	}

	private static List<Map<String, Object>> handlerMappings() {
		AnnotationConfigWebApplicationContext context = new AnnotationConfigWebApplicationContext();
		context.setServletContext(new MockServletContext());
		context.register(AppConfig.class);
		context.refresh();
		try {
			RequestMappingHandlerMapping mapping = context.getBean(RequestMappingHandlerMapping.class);
			List<Map<String, Object>> rows = new ArrayList<>();
			mapping.getHandlerMethods().forEach((info, method) -> {
				if (method.getBeanType().getName().startsWith("fixtures.")) {
					Map<String, Object> row = new LinkedHashMap<>();
					row.put("controller", method.getBeanType().getSimpleName());
					row.put("handler", method.getMethod().getName());
					row.put("paths", new TreeSet<>(info.getPatternValues()));
					row.put("methods", info.getMethodsCondition().getMethods().stream().map(Enum::name).toList());
					row.put("consumes", info.getConsumesCondition().getConsumableMediaTypes().stream()
							.map(MediaType::toString).toList());
					row.put("produces", info.getProducesCondition().getProducibleMediaTypes().stream()
							.map(MediaType::toString).toList());
					row.put("params", info.getParamsCondition().getExpressions().stream().map(Object::toString).toList());
					row.put("headers", info.getHeadersCondition().getExpressions().stream()
							.filter(expression -> {
								String text = expression.toString().toLowerCase();
								return !text.startsWith("content-type") && !text.startsWith("accept");
							})
							.map(Object::toString).toList());
					rows.add(row);
				}
			});
			rows.sort((a, b) -> {
				int c = String.valueOf(a.get("controller")).compareTo(String.valueOf(b.get("controller")));
				return c != 0 ? c : String.valueOf(a.get("handler")).compareTo(String.valueOf(b.get("handler")));
			});
			return rows;
		}
		finally {
			context.close();
		}
	}

	private static List<String> names(RequestMethod[] methods) {
		return Arrays.stream(methods).map(Enum::name).collect(Collectors.toCollection(ArrayList::new));
	}

	@Configuration
	static class AppConfig {
		@Bean
		RequestMappingHandlerMapping requestMappingHandlerMapping() {
			RequestMappingHandlerMapping mapping = new RequestMappingHandlerMapping();
			mapping.setOrder(0);
			return mapping;
		}

		@Bean
		CombineControllers.InheritedPost inheritedPost() {
			return new CombineControllers.InheritedPost();
		}

		@Bean
		CombineControllers.ClassGetPostMethodPost classGetPostMethodPost() {
			return new CombineControllers.ClassGetPostMethodPost();
		}

		@Bean
		CombineControllers.ClassGetPostMethodPut classGetPostMethodPut() {
			return new CombineControllers.ClassGetPostMethodPut();
		}

		@Bean
		CombineControllers.ClassPostGetOrder classPostGetOrder() {
			return new CombineControllers.ClassPostGetOrder();
		}

		@Bean
		CombineControllers.ClassGetPostMethodGetPostPut classGetPostMethodGetPostPut() {
			return new CombineControllers.ClassGetPostMethodGetPostPut();
		}

		@Bean
		CombineControllers.ClassPathOnly classPathOnly() {
			return new CombineControllers.ClassPathOnly();
		}

		@Bean
		CombineControllers.MethodPathOnly methodPathOnly() {
			return new CombineControllers.MethodPathOnly();
		}

		@Bean
		CombineControllers.MultiClassPaths multiClassPaths() {
			return new CombineControllers.MultiClassPaths();
		}

		@Bean
		CombineControllers.WildcardPrefix wildcardPrefix() {
			return new CombineControllers.WildcardPrefix();
		}

		@Bean
		CombineControllers.CatchAllPrefix catchAllPrefix() {
			return new CombineControllers.CatchAllPrefix();
		}

		@Bean
		CombineControllers.ExtensionPrefix extensionPrefix() {
			return new CombineControllers.ExtensionPrefix();
		}

		@Bean
		CombineControllers.RootClass rootClass() {
			return new CombineControllers.RootClass();
		}

		@Bean
		CombineControllers.ClassMedia classMedia() {
			return new CombineControllers.ClassMedia();
		}

		@Bean
		CombineControllers.ClassConstraints classConstraints() {
			return new CombineControllers.ClassConstraints();
		}

		@Bean
		CombineControllers.ClassGetMethodShortcuts classGetMethodShortcuts() {
			return new CombineControllers.ClassGetMethodShortcuts();
		}

		@Bean
		CombineControllers.DuplicateVerbs duplicateVerbs() {
			return new CombineControllers.DuplicateVerbs();
		}

		@Bean
		CombineControllers.MvcController mvcController() {
			return new CombineControllers.MvcController();
		}

		@Bean
		CombineControllers.PathVarClass pathVarClass() {
			return new CombineControllers.PathVarClass();
		}

		@Bean
		CombineControllers.RegexAndRemainder regexAndRemainder() {
			return new CombineControllers.RegexAndRemainder();
		}

		@Bean
		CombineControllers.EmptyMethodArray emptyMethodArray() {
			return new CombineControllers.EmptyMethodArray();
		}

		@Bean
		CombineControllers.ValueAttribute valueAttribute() {
			return new CombineControllers.ValueAttribute();
		}

		@Bean
		CombineControllers.HeadOptionsClass headOptionsClass() {
			return new CombineControllers.HeadOptionsClass();
		}

		@Bean
		CombineControllers.TrailingSlashClass trailingSlashClass() {
			return new CombineControllers.TrailingSlashClass();
		}

		@Bean
		CombineControllers.ClassGetMethodEmptyRequestMapping classGetMethodEmptyRequestMapping() {
			return new CombineControllers.ClassGetMethodEmptyRequestMapping();
		}

		@Bean
		CombineControllers.MediaTypeConstants mediaTypeConstants() {
			return new CombineControllers.MediaTypeConstants();
		}

		@Bean
		CombineControllers.MultiProduces multiProduces() {
			return new CombineControllers.MultiProduces();
		}

		@Bean
		CombineControllers.NegatedParams negatedParams() {
			return new CombineControllers.NegatedParams();
		}

		@Bean
		CombineControllers.CharsetProduces charsetProduces() {
			return new CombineControllers.CharsetProduces();
		}

		@Bean
		CombineControllers.NestedPathVars nestedPathVars() {
			return new CombineControllers.NestedPathVars();
		}

		@Bean
		CombineControllers.VersionPath versionPath() {
			return new CombineControllers.VersionPath();
		}

		@Bean
		CombineControllers.FormUrlEncoded formUrlEncoded() {
			return new CombineControllers.FormUrlEncoded();
		}

		@Bean
		CombineControllers.HeaderContentType headerContentType() {
			return new CombineControllers.HeaderContentType();
		}

		@Bean
		CombineControllers.HeaderAcceptContentType headerAcceptContentType() {
			return new CombineControllers.HeaderAcceptContentType();
		}

		@Bean
		CombineControllers.HeaderMixed headerMixed() {
			return new CombineControllers.HeaderMixed();
		}

		@Bean
		CombineControllers.MultiConsumes multiConsumes() {
			return new CombineControllers.MultiConsumes();
		}

		@Bean
		CombineControllers.PathVarMismatch pathVarMismatch() {
			return new CombineControllers.PathVarMismatch();
		}

		@Bean
		CombineControllers.StackedMappingMedia stackedMappingMedia() {
			return new CombineControllers.StackedMappingMedia();
		}

		@Bean
		CombineControllers.NegatedConsumes negatedConsumes() {
			return new CombineControllers.NegatedConsumes();
		}

		@Bean
		CombineControllers.AliasForSame aliasForSame() {
			return new CombineControllers.AliasForSame();
		}

		@Bean
		CombineControllers.AliasForUri aliasForUri() {
			return new CombineControllers.AliasForUri();
		}

		@Bean
		CombineControllers.AliasForMedia aliasForMedia() {
			return new CombineControllers.AliasForMedia();
		}

		@Bean
		CombineControllers.ItemsController itemsController() {
			return new CombineControllers.ItemsController();
		}
	}
}
