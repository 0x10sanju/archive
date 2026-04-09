package com.sanjusabu.aws.secure.iac.terraform.service;

import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;
import org.springframework.web.client.RestTemplate;

@Service
public class SystemService {

    private final RestTemplate restTemplate;

    // GET
    public SystemService(RestTemplate restTemplate) {
        this.restTemplate = restTemplate;
    }

    // GET
    public ResponseEntity<String> ping() {
        return ResponseEntity.ok("pong");
    }

    // GET
    public ResponseEntity<String> health() {
        return ResponseEntity.ok("active");
    }

    // GET
    public ResponseEntity<String> fastapi() {
        return ResponseEntity.ok(
                restTemplate.getForObject(
                        "http://localhost:8000/system/fastapi",
                        String.class
                )
        );
    }
}
