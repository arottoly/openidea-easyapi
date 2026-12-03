package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/*.html")
public class ExtensionPrefix {
    @GetMapping("/hotel")
    public String hotel() {
        return "ok";
    }
}
