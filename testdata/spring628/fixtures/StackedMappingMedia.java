import org.springframework.web.bind.annotation.*;

@RestController
class StackedMappingMedia {
	@GetMapping("/x")
	@RequestMapping(path = "/y", consumes = "application/xml", produces = "text/plain")
	public String both(@RequestBody String body) {
		return body;
	}
}
