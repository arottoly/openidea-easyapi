package fixtures;

import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", method = {RequestMethod.GET, RequestMethod.POST})
public class ClassGetPostMethodPost {
    @PostMapping("/create")
    public String create() {
        return "ok";
    }
}
