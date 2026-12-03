package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/dup", method = {RequestMethod.GET, RequestMethod.GET, RequestMethod.POST})
public class DuplicateVerbs {
    @RequestMapping(path = "/once", method = {RequestMethod.POST, RequestMethod.GET})
    public String once() {
        return "ok";
    }
}
