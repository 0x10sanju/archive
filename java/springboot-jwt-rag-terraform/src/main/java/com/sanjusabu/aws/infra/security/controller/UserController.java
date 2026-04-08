package com.sanjusabu.aws.infra.security.controller;

import com.sanjusabu.aws.infra.security.dto.UserRequestDTO;
import com.sanjusabu.aws.infra.security.entity.AppUser;
import com.sanjusabu.aws.infra.security.service.UserService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("/users")
public class UserController {

    private final UserService userService;

    public UserController(UserService userService) {
        this.userService = userService;
    }

    @GetMapping
    public ResponseEntity<List<AppUser>> getAllUsers() {
        return userService.getAllUsers();
    }

    @GetMapping("/{id}")
    public ResponseEntity<AppUser> getUserById(@PathVariable("id") Long id) {
        return userService.getUserById(id);
    }

    @PostMapping
    public ResponseEntity<AppUser> createUser(@RequestBody UserRequestDTO request) {
        return userService.createUser(request);
    }

    @PutMapping("{id}")
    public ResponseEntity<AppUser> updateUser(@PathVariable("id") Long id, @RequestBody UserRequestDTO request) {
        return userService.updateUser(id, request);
    }

    @DeleteMapping("{id}")
    public ResponseEntity<Void> deleteUser(@PathVariable("id") Long id) {
        return userService.deleteUser(id);
    }
}
