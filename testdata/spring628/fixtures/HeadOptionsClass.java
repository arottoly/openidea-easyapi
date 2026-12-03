package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/verbs", method = {RequestMethod.HEAD, RequestMethod.OPTIONS})
public class HeadOptionsClass {
    @RequestMapping(path = "/meta", method = RequestMethod.TRACE)
    public String meta() {
        return "ok";
    }
}
