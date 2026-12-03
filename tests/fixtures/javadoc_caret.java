package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
class BookController {
    /**
     * Lists books.
     * /*^*/
     */
    @GetMapping("/books")
    public void list() {}
}
