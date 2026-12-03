package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/secure", params = "token", headers = "X-Tenant")
public class ClassConstraints {
    @GetMapping(path = "/item", params = "id", headers = "X-Trace")
    public String item() {
        return "ok";
    }
}
