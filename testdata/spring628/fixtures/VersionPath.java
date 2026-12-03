import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping("/api/v{version:\\d+}")
class VersionPath {
	@GetMapping("/users")
	public String users(String version) {
		return "ok";
	}
}
