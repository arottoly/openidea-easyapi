import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/hdr", headers = "Content-Type=application/xml")
class HeaderContentType {
	@PostMapping("/x")
	public String x(@RequestBody String body) {
		return body;
	}
}
