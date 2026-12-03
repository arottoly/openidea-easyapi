package fixtures;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = {"/a", "/b"})
public class MultiClassPaths {
    @GetMapping({"/x", "/y"})
    public String cartesian() {
        return "ok";
    }
}
