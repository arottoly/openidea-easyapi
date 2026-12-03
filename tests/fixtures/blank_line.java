package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
class C {
    @GetMapping("/one")
    void one() {}

    /*^*/

    @GetMapping("/two")
    void two() {}
}
