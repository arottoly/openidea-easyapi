package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class MethodPathOnly {
    @GetMapping("/alone")
    public String alone() {
        return "ok";
    }

    @RequestMapping(path = "/open", method = {RequestMethod.GET, RequestMethod.DELETE})
    public String open() {
        return "ok";
    }
}
