package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/hotels/*")
public class WildcardPrefix {
    @GetMapping("/booking")
    public String booking() {
        return "ok";
    }
}
