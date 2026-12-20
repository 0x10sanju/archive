package com.sanjusabu.aws.secure.iac.terraform.controller;

import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;

@Controller
public class HTMLPongController {

    @GetMapping("/system/website")
    public String pong() {
        return "pong";
    }
}
