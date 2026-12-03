package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/api/{tenant}")
public class PathVarClass {
    @GetMapping("/{id}")
    public String one(String tenant, String id) {
        return "ok";
    }
}
