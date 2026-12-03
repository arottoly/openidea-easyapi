import org.springframework.http.MediaType;
import org.springframework.web.bind.annotation.*;

@RestController
@RequestMapping(path = "/form", consumes = MediaType.APPLICATION_FORM_URLENCODED_VALUE)
class FormUrlEncoded {
	@PostMapping("/submit")
	public String submit() {
		return "ok";
	}
}
