package com.sanjusabu.aws.secure.iac.terraform.controller;

import com.sanjusabu.aws.secure.iac.terraform.dto.LoginRequestDTO;
import com.sanjusabu.aws.secure.iac.terraform.service.AuthService;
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
