package com.sanjusabu.aws.secure.iac.terraform.controller;

import com.sanjusabu.aws.secure.iac.terraform.service.AdminService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/admin")
public class AdminController {

    private final AdminService adminService;

    public AdminController(AdminService adminService) {
        this.adminService = adminService;
    }


    @DeleteMapping("/users")
    public ResponseEntity<String> deleteAllUsers() {
        return adminService.deleteAllUsers();
    }

}
