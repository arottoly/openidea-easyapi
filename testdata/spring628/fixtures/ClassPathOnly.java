package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/api")
public class ClassPathOnly {
    @GetMapping("/users")
    public String users() {
        return "ok";
    }

    @PostMapping
    public String rootPost() {
        return "ok";
    }

    @RequestMapping
    public String bare() {
        return "ok";
    }
}
