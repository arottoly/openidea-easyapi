import org.springframework.web.bind.annotation.*;

@RequestMapping("/iface")
interface ItemApi {
	@GetMapping("/items")
	String items();
}

@RestController
class ItemsController implements ItemApi {
	@Override
	public String items() {
		return "ok";
	}
}
