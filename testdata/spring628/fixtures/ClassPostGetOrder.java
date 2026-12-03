package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/api", method = {RequestMethod.POST, RequestMethod.GET})
public class ClassPostGetOrder {
    @RequestMapping("/list")
    public String list() {
        return "ok";
    }
}
