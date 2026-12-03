package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", method = {RequestMethod.GET, RequestMethod.POST})
public class ClassGetPostMethodGetPostPut {
    @RequestMapping(path = "/mixed", method = {RequestMethod.POST, RequestMethod.PUT, RequestMethod.GET})
    public String mixed() {
        return "ok";
    }
}
