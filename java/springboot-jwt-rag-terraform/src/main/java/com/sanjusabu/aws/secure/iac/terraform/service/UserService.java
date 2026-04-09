package com.sanjusabu.aws.secure.iac.terraform.service;

import com.sanjusabu.aws.secure.iac.terraform.dto.UserRequestDTO;
import com.sanjusabu.aws.secure.iac.terraform.entity.AppUser;
import com.sanjusabu.aws.secure.iac.terraform.repository.UserRepository;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Service;

import java.util.List;
import java.util.Optional;

@Service
public class UserService {

    private final UserRepository userRepository;
    private final PasswordEncoder passwordEncoder;

    public UserService(UserRepository userRepository, PasswordEncoder passwordEncoder) {
        this.userRepository = userRepository;
        this.passwordEncoder = passwordEncoder;
    }

    // (GET) Get ALL users
    public ResponseEntity<List<AppUser>> getAllUsers() {
        return ResponseEntity.ok(userRepository.findAll());
    }

    // (GET) Get a specific user by ID
    public ResponseEntity<AppUser> getUserById(Long id) {
        Optional<AppUser> user = userRepository.findById(id);
        return user.map(ResponseEntity::ok).orElseGet(() -> ResponseEntity.notFound().build());

    }

    // (POST) Create a new user IF NOT EXISTS
    public ResponseEntity<AppUser> createUser(UserRequestDTO request) {

        Optional<AppUser> userFromDB = userRepository.findByUsername(request.getUsername());
        if (userFromDB.isEmpty()) {
            AppUser userToBeCreated = new AppUser();
            userToBeCreated.setUsername(request.getUsername());
            userToBeCreated.setPassword(passwordEncoder.encode(request.getPassword()));
            userToBeCreated.setDateOfBirth(request.getDate_of_birth());
            userToBeCreated.setGender(request.getGender());
            userToBeCreated.setEmail(request.getEmail());

            userRepository.save(userToBeCreated);

            return ResponseEntity.ok(userToBeCreated);
        }

        return ResponseEntity.status(HttpStatus.CONFLICT).build();
    }

    // (PUT) Update a user IF EXISTS
    public ResponseEntity<AppUser> updateUser(Long id, UserRequestDTO request) {
        Optional<AppUser> userFromDB = userRepository.findById(id);

        if (userFromDB.isPresent()) {
            AppUser user = userFromDB.get();

            user.setUsername(request.getUsername());
            user.setPassword(passwordEncoder.encode(request.getPassword()));
            user.setDateOfBirth(request.getDate_of_birth());
            user.setGender(request.getGender());
            user.setEmail(request.getEmail());

            userRepository.save(user);

            return ResponseEntity.ok(user);
        }

        return ResponseEntity.notFound().build();
    }

    // (DELETE) Delete a user IF EXISTS
    public ResponseEntity<Void> deleteUser(Long id) {
        Optional<AppUser> userFromDB = userRepository.findById(id);

        if (userFromDB.isPresent()) {
            userRepository.deleteById(id);

            return ResponseEntity.noContent().build();
        }

        return ResponseEntity.notFound().build();
    }
}
