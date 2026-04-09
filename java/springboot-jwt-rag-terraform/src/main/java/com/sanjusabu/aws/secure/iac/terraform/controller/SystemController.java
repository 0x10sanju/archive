package com.sanjusabu.aws.secure.iac.terraform.controller;

import com.sanjusabu.aws.secure.iac.terraform.service.SystemService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.client.RestTemplate;

@RestController
@RequestMapping("/system")
public class SystemController {

    private final SystemService systemService;

    public SystemController(RestTemplate restTemplate, SystemService systemService) {
        this.systemService = systemService;
    }

    @GetMapping("/ping")
    public ResponseEntity<String> ping() {
        return systemService.ping();
    }

    @GetMapping("/status")
    public ResponseEntity<String> health() {
        return systemService.health();
    }

    @GetMapping("/fastapi")
    public ResponseEntity<String> fastapi() {
        return systemService.fastapi();
    }

}
