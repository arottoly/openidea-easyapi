package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
class C {
    private static final String ID = "/item\u002Did";

    @GetMapping(ID)
    void one() {
        /*^*/
    }
}
