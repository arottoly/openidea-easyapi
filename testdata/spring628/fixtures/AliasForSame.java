import org.springframework.web.bind.annotation.*;

@RestController
class AliasForSame {
	@RequestMapping(value = "/same", path = "/same", method = RequestMethod.GET)
	public String same() {
		return "ok";
	}
}
