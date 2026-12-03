package com.example;

import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping(com.example.UserController.ROOT)
public class UserController {
    public static final String ROOT = "/api";
    private static final String CREATE = "/users";

    @PostMapping(value = CREATE)
    public void create() {
        /*^*/
    }
}
