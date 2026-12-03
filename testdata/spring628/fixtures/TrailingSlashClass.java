package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = {"/one/", "/two"})
public class TrailingSlashClass {
    @GetMapping(path = {"three/", "/four"})
    public String slashy() {
        return "ok";
    }
}
