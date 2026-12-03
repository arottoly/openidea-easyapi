package fixtures;

import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", consumes = "application/xml", produces = "application/xml")
public class ClassMedia {
    @PostMapping(path = "/xml")
    public String inheritMedia() {
        return "ok";
    }

    @PostMapping(path = "/json", consumes = "application/json", produces = "application/json")
    public String overrideMedia() {
        return "ok";
    }
}
