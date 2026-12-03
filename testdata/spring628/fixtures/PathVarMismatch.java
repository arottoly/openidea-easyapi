import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping("/users")
class PathVarMismatch {
	@GetMapping("/{id}")
	public String one(@PathVariable("userId") String userId) {
		return userId;
	}
}
