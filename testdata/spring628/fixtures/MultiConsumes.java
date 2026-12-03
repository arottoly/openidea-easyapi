import org.springframework.http.MediaType;
import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/mc", consumes = {MediaType.APPLICATION_XML_VALUE, MediaType.APPLICATION_JSON_VALUE})
class MultiConsumes {
	@PostMapping("/all")
	public String all(@RequestBody String body) {
		return body;
	}
}
