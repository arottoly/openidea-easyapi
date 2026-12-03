package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
class A {
    public static final String P = "/from-a";

    @GetMapping(P)
    void m() {
        /*^*/
    }
}

class B {
    public static final String P = "/from-b";
}
