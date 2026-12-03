package com.example;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestMethod;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping({"/v1", "/v2/"})
class OrderController {
    @RequestMapping(path = {"/orders", "orders/{id}"}, method = {RequestMethod.PUT, RequestMethod.PATCH})
    void save() {
        /*^*/
    }
}
