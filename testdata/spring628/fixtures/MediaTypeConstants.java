import org.springframework.http.MediaType;
import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/mt", consumes = MediaType.APPLICATION_XML_VALUE, produces = MediaType.APPLICATION_XML_VALUE)
class MediaTypeConstants {
	@PostMapping(path = "/xml")
	public String inheritConstants(@RequestBody String body) {
		return body;
	}

	@PostMapping(path = "/json", consumes = MediaType.APPLICATION_JSON_VALUE, produces = MediaType.APPLICATION_JSON_VALUE)
	public String overrideConstants(@RequestBody String body) {
		return body;
	}
}
