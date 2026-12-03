import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/text", produces = "text/plain;charset=UTF-8")
class CharsetProduces {
	@GetMapping("/note")
	public String note() {
		return "ok";
	}
}
