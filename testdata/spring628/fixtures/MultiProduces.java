import org.springframework.http.MediaType;
import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/multi", produces = {MediaType.APPLICATION_XML_VALUE, MediaType.TEXT_XML_VALUE})
class MultiProduces {
	@GetMapping(path = "/all")
	public String all() {
		return "ok";
	}

	@GetMapping(path = "/plain", produces = MediaType.TEXT_PLAIN_VALUE)
	public String plain() {
		return "ok";
	}
}
