package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/records")
record ItemController() {
    @GetMapping("/{id}")
    void one() {
        /*^*/
    }
}
