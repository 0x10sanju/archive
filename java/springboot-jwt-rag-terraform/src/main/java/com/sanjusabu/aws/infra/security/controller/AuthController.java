package com.sanjusabu.aws.infra.security.controller;

import com.sanjusabu.aws.infra.security.dto.LoginRequestDTO;
import com.sanjusabu.aws.infra.security.service.AuthService;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/auth/login")
public class AuthController {

    private final AuthService authService;

    public AuthController(AuthService authService) {
        this.authService = authService;
    }

    @PostMapping("/jwt")
    public String getJWTLoginId(@RequestBody LoginRequestDTO request) {
        return authService.getJWTLoginId(request);
    }
}
