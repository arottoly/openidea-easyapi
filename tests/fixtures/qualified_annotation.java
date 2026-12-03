package com.example;

@org.springframework.web.bind.annotation.RestController
@org.springframework.web.bind.annotation.RequestMapping("/books")
public class BookController {
    @org.springframework.web.bind.annotation.DeleteMapping("/{isbn}")
    public void remove() {
        /*^*/
    }
}
