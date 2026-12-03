import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(
		path = "/both",
		headers = {"Content-Type=application/xml", "Accept=text/plain"})
class HeaderAcceptContentType {
	@PostMapping("/x")
	public String x(@RequestBody String body) {
		return body;
	}
}
