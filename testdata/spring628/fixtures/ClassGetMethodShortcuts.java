package fixtures;

import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PatchMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(path = "/orders", method = RequestMethod.GET)
public class ClassGetMethodShortcuts {
    @GetMapping("/one")
    public String one() {
        return "ok";
    }

    @PostMapping("/two")
    public String two() {
        return "ok";
    }

    @PutMapping("/three")
    public String three() {
        return "ok";
    }

    @DeleteMapping("/four")
    public String four() {
        return "ok";
    }

    @PatchMapping("/five")
    public String five() {
        return "ok";
    }
}
