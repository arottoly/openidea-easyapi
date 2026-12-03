import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(
		path = "/mix",
		headers = {"Content-Type=application/json", "X-Tenant"})
class HeaderMixed {
	@PostMapping("/x")
	public String x(@RequestBody String body) {
		return body;
	}
}
