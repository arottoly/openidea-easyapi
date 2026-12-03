import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping("/shops/{shopId}")
class NestedPathVars {
	@GetMapping("/items/{itemId}")
	public String item(String shopId, String itemId) {
		return "ok";
	}
}
