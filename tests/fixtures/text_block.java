package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class ItemController {
    private static final String PREFIX = "/items";
    private static final String SUFFIX = """
            /{id}
            """;

    @GetMapping(PREFIX + SUFFIX)
    public void one() {
        /*^*/
    }
}
