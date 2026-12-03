package fixtures;

import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;

@Controller
@RequestMapping("/mvc")
public class MvcController {
    @RequestMapping(path = "/page", method = RequestMethod.GET)
    public String page() {
        return "page";
    }
}
