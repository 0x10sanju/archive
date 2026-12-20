package com.sanjusabu.springbootdemo.service;

import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;

@Service
public class SystemService {
    public ResponseEntity<String> index() {
        return ResponseEntity.ok("Hello World");
    }

    public ResponseEntity<String> ping() {
        return ResponseEntity.ok("pong");
    }

    public ResponseEntity<String> health() {
        return  ResponseEntity.ok("active");
    }
}
