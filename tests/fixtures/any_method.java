package com.example;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/hooks")
class HookController {
    @RequestMapping("/github")
    void github() {
        /*^*/
    }
}
