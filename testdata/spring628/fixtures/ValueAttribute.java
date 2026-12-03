package fixtures;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(value = "/value-api", method = RequestMethod.GET)
public class ValueAttribute {
    @RequestMapping(value = "/item")
    public String item() {
        return "ok";
    }
}
