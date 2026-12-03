package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/files")
public class RegexAndRemainder {
    @GetMapping("/{id:[0-9]+}")
    public String digits(String id) {
        return "ok";
    }

    @GetMapping("/{*path}")
    public String rest(String path) {
        return "ok";
    }
}
