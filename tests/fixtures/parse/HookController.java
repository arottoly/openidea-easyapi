package shop.web;

import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RequestMapping("/hooks")
interface HookApi {
    @PostMapping("/ping")
    void ping();
}

@RestController
class HookController implements HookApi {}
