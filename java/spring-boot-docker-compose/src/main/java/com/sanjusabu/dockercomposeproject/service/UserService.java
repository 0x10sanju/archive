package com.sanjusabu.dockercomposeproject.service;

import com.sanjusabu.dockercomposeproject.model.User;
import com.sanjusabu.dockercomposeproject.repository.UserRepository;
import lombok.extern.slf4j.Slf4j;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;

import java.util.List;

@Slf4j
@Service
public class UserService {

    private final UserRepository userRepository;

    public UserService(UserRepository userRepository) {
        this.userRepository = userRepository;
    }

    public List<User> getAllUsers() {
        log.info("Requesting all users data");
        return userRepository.findAll();
    }

    public ResponseEntity<String> addUser(User user) {

        log.info("Attempting to add user");
        userRepository.save(user);
        log.info("User added");
        return ResponseEntity.ok("User added");
    }
}
