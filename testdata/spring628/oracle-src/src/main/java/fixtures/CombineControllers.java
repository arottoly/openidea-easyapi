package fixtures;

import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

import org.springframework.core.annotation.AliasFor;
import org.springframework.http.MediaType;
import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PatchMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RestController;

/**
 * Controllers whose RequestMappingInfo Spring 6.2.8 actually registers.
 * EasyApi parses the same annotation shapes and must export matching verbs/paths.
 */
public final class CombineControllers {
	private CombineControllers() {
	}

	@RestController
	@RequestMapping(path = "/hooks", method = RequestMethod.POST)
	public static class InheritedPost {
		@RequestMapping("/ping")
		public String ping() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = {RequestMethod.GET, RequestMethod.POST})
	public static class ClassGetPostMethodPost {
		@PostMapping("/create")
		public String create() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = {RequestMethod.GET, RequestMethod.POST})
	public static class ClassGetPostMethodPut {
		@PutMapping("/update")
		public String update() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = {RequestMethod.POST, RequestMethod.GET})
	public static class ClassPostGetOrder {
		@RequestMapping("/list")
		public String list() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = {RequestMethod.GET, RequestMethod.POST})
	public static class ClassGetPostMethodGetPostPut {
		@RequestMapping(path = "/mixed", method = {RequestMethod.POST, RequestMethod.PUT, RequestMethod.GET})
		public String mixed() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/api")
	public static class ClassPathOnly {
		@GetMapping("/users")
		public String users() {
			return "ok";
		}

		@PostMapping
		public String rootPost() {
			return "ok";
		}

		@RequestMapping
		public String bare() {
			return "ok";
		}
	}

	@RestController
	public static class MethodPathOnly {
		@GetMapping("/alone")
		public String alone() {
			return "ok";
		}

		@RequestMapping(path = "/open", method = {RequestMethod.GET, RequestMethod.DELETE})
		public String open() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = {"/a", "/b"})
	public static class MultiClassPaths {
		@GetMapping({"/x", "/y"})
		public String cartesian() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/hotels/*")
	public static class WildcardPrefix {
		@GetMapping("/booking")
		public String booking() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/hotels/**")
	public static class CatchAllPrefix {
		@GetMapping("/booking/rooms")
		public String rooms() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/*.html")
	public static class ExtensionPrefix {
		@GetMapping("/hotel")
		public String hotel() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/")
	public static class RootClass {
		@GetMapping("/hotel")
		public String hotel() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", consumes = "application/xml", produces = "application/xml")
	public static class ClassMedia {
		@PostMapping(path = "/xml")
		public String inheritMedia() {
			return "ok";
		}

		@PostMapping(path = "/json", consumes = "application/json", produces = "application/json")
		public String overrideMedia() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/secure", params = "token", headers = "X-Tenant")
	public static class ClassConstraints {
		@GetMapping(path = "/item", params = "id", headers = "X-Trace")
		public String item() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/orders", method = RequestMethod.GET)
	public static class ClassGetMethodShortcuts {
		@GetMapping("/one")
		public String one() {
			return "ok";
		}

		@PostMapping("/two")
		public String two() {
			return "ok";
		}

		@PutMapping("/three")
		public String three() {
			return "ok";
		}

		@DeleteMapping("/four")
		public String four() {
			return "ok";
		}

		@PatchMapping("/five")
		public String five() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/dup", method = {RequestMethod.GET, RequestMethod.GET, RequestMethod.POST})
	public static class DuplicateVerbs {
		@RequestMapping(path = "/once", method = {RequestMethod.POST, RequestMethod.GET})
		public String once() {
			return "ok";
		}
	}

	@Controller
	@RequestMapping("/mvc")
	public static class MvcController {
		@RequestMapping(path = "/page", method = RequestMethod.GET)
		public String page() {
			return "page";
		}
	}

	@RestController
	@RequestMapping("/api/{tenant}")
	public static class PathVarClass {
		@GetMapping("/{id}")
		public String one(String tenant, String id) {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/files")
	public static class RegexAndRemainder {
		@GetMapping("/{id:[0-9]+}")
		public String digits(String id) {
			return "ok";
		}

		@GetMapping("/{*path}")
		public String rest(String path) {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = {})
	public static class EmptyMethodArray {
		@RequestMapping(path = "/any", method = {})
		public String any() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(value = "/value-api", method = RequestMethod.GET)
	public static class ValueAttribute {
		@RequestMapping(value = "/item")
		public String item() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/verbs", method = {RequestMethod.HEAD, RequestMethod.OPTIONS})
	public static class HeadOptionsClass {
		@RequestMapping(path = "/meta", method = RequestMethod.TRACE)
		public String meta() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = {"/one/", "/two"})
	public static class TrailingSlashClass {
		@GetMapping(path = {"three/", "/four"})
		public String slashy() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/api", method = RequestMethod.GET)
	public static class ClassGetMethodEmptyRequestMapping {
		@RequestMapping
		public String bareGet() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/mt", consumes = MediaType.APPLICATION_XML_VALUE, produces = MediaType.APPLICATION_XML_VALUE)
	public static class MediaTypeConstants {
		@PostMapping(path = "/xml")
		public String inheritConstants(@RequestBody String body) {
			return body;
		}

		@PostMapping(path = "/json", consumes = MediaType.APPLICATION_JSON_VALUE, produces = MediaType.APPLICATION_JSON_VALUE)
		public String overrideConstants(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	@RequestMapping(path = "/multi", produces = {MediaType.APPLICATION_XML_VALUE, MediaType.TEXT_XML_VALUE})
	public static class MultiProduces {
		@GetMapping(path = "/all")
		public String all() {
			return "ok";
		}

		@GetMapping(path = "/plain", produces = MediaType.TEXT_PLAIN_VALUE)
		public String plain() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/flags", params = "!debug")
	public static class NegatedParams {
		@PostMapping(path = "/run", params = "env")
		public String run() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/text", produces = "text/plain;charset=UTF-8")
	public static class CharsetProduces {
		@GetMapping("/note")
		public String note() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/shops/{shopId}")
	public static class NestedPathVars {
		@GetMapping("/items/{itemId}")
		public String item(String shopId, String itemId) {
			return "ok";
		}
	}

	@RestController
	@RequestMapping("/api/v{version:\\d+}")
	public static class VersionPath {
		@GetMapping("/users")
		public String users(String version) {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/form", consumes = MediaType.APPLICATION_FORM_URLENCODED_VALUE)
	public static class FormUrlEncoded {
		@PostMapping("/submit")
		public String submit() {
			return "ok";
		}
	}

	@RestController
	@RequestMapping(path = "/hdr", headers = "Content-Type=application/xml")
	public static class HeaderContentType {
		@PostMapping("/x")
		public String x(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	@RequestMapping(
			path = "/both",
			headers = {"Content-Type=application/xml", "Accept=text/plain"})
	public static class HeaderAcceptContentType {
		@PostMapping("/x")
		public String x(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	@RequestMapping(
			path = "/mix",
			headers = {"Content-Type=application/json", "X-Tenant"})
	public static class HeaderMixed {
		@PostMapping("/x")
		public String x(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	@RequestMapping(path = "/mc", consumes = {MediaType.APPLICATION_XML_VALUE, MediaType.APPLICATION_JSON_VALUE})
	public static class MultiConsumes {
		@PostMapping("/all")
		public String all(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	@RequestMapping("/users")
	public static class PathVarMismatch {
		@GetMapping("/{id}")
		public String one(@PathVariable("userId") String userId) {
			return userId;
		}
	}

	@RestController
	public static class StackedMappingMedia {
		@GetMapping("/x")
		@RequestMapping(path = "/y", consumes = "application/xml", produces = "text/plain")
		public String both(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	public static class NegatedConsumes {
		@PostMapping(path = "/x", consumes = "!application/json")
		public String x(@RequestBody String body) {
			return body;
		}
	}

	@RestController
	public static class AliasForSame {
		@RequestMapping(value = "/same", path = "/same", method = RequestMethod.GET)
		public String same() {
			return "ok";
		}
	}

	@Target(ElementType.METHOD)
	@Retention(RetentionPolicy.RUNTIME)
	@RequestMapping(method = RequestMethod.GET)
	public @interface GetJson {
		@AliasFor(annotation = RequestMapping.class, attribute = "path")
		String uri() default "";
	}

	@RestController
	public static class AliasForUri {
		@GetJson(uri = "/books")
		public String list() {
			return "ok";
		}
	}

	@Target(ElementType.METHOD)
	@Retention(RetentionPolicy.RUNTIME)
	@RequestMapping(method = RequestMethod.POST)
	public @interface JsonPost {
		@AliasFor(annotation = RequestMapping.class, attribute = "path")
		String uri() default "";

		@AliasFor(annotation = RequestMapping.class, attribute = "consumes")
		String[] contentType() default {};

		@AliasFor(annotation = RequestMapping.class, attribute = "produces")
		String[] accept() default {};
	}

	@RestController
	public static class AliasForMedia {
		@JsonPost(uri = "/echo", contentType = "application/xml", accept = "text/plain")
		public String echo(@RequestBody String body) {
			return body;
		}
	}

	@RequestMapping("/iface")
	public interface ItemApi {
		@GetMapping("/items")
		String items();
	}

	@RestController
	public static class ItemsController implements ItemApi {
		@Override
		public String items() {
			return "ok";
		}
	}
}
