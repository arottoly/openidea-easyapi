package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", method = {})
public class EmptyMethodArray {
    @RequestMapping(path = "/any", method = {})
    public String any() {
        return "ok";
    }
}
