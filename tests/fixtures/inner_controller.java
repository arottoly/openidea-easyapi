package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/outer")
class Outer {
    @RestController
    @RequestMapping("/inner")
    static class Inner {
        @GetMapping("/go")
        void go() {
            /*^*/
        }
    }
}
