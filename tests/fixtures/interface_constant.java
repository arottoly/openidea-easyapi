package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

interface Paths {
    String USERS = "/users";
}

@RestController
class C {
    @GetMapping(Paths.USERS)
    void list() {
        /*^*/
    }
}
