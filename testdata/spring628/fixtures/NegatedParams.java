import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/flags", params = "!debug")
class NegatedParams {
	@PostMapping(path = "/run", params = "env")
	public String run() {
		return "ok";
	}
}
