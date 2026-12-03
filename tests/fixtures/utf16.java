package com.example;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
class EmojiController {
    @GetMapping("/emoji")
    public void list() { /* 😀 */ /*^*/ }
}
