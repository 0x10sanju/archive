package com.sanjusabu.springbootdemo.controller;

import com.sanjusabu.springbootdemo.service.SystemService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/system")
public class SystemController {

    private final SystemService systemService;

    public SystemController(SystemService systemService) {
        this.systemService = systemService;
    }

    @GetMapping
    public ResponseEntity<String> index() {
        return systemService.index();
    }

    @GetMapping("/ping")
    public ResponseEntity<String> ping() {
        return systemService.ping();
    }

    @GetMapping("/health")
    public ResponseEntity<String> health() {
        return systemService.health();
    }
}
