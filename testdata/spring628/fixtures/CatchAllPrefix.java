package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/hotels/**")
public class CatchAllPrefix {
    @GetMapping("/booking/rooms")
    public String rooms() {
        return "ok";
    }
}
