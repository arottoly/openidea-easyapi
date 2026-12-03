import org.springframework.web.bind.annotation.*;

@RestController
class NegatedConsumes {
	@PostMapping(path = "/x", consumes = "!application/json")
	public String x(@RequestBody String body) {
		return body;
	}
}
