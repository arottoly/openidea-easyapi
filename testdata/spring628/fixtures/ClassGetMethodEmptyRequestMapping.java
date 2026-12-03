package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", method = RequestMethod.GET)
public class ClassGetMethodEmptyRequestMapping {
    @RequestMapping
    public String bareGet() {
        return "ok";
    }
}
