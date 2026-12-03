package com.example.user;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

/**
 * User APIs.
 */
@RestController
@RequestMapping("/api/users")
public class UserController {
    @GetMapping("/{id}")
    public String detail(/*^*/Long id) {
        return null;
    }
}
