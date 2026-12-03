package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

class A {
    public static final String P = "/a";
}

class B {
    public static final String P = "/b";
}

@RestController
class C {
    @GetMapping(P)
    void m() {
        /*^*/
    }
}
