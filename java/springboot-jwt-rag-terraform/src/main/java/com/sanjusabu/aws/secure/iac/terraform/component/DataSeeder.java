package com.sanjusabu.aws.secure.iac.terraform.component;

import com.sanjusabu.aws.secure.iac.terraform.entity.AppUser;
import com.sanjusabu.aws.secure.iac.terraform.enums.Gender;
import com.sanjusabu.aws.secure.iac.terraform.repository.UserRepository;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.boot.CommandLineRunner;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Component;

import java.time.LocalDate;

@Component
public class DataSeeder implements CommandLineRunner {

    private final UserRepository userRepository;
    private final PasswordEncoder passwordEncoder;

    public DataSeeder(UserRepository userRepository, PasswordEncoder passwordEncoder) {
        this.userRepository = userRepository;
        this.passwordEncoder = passwordEncoder;
    }


    // ADMIN INFO
    @Value("${admin.username}")
    private String username;

    @Value("${admin.password}")
    private String password;

    @Value("${admin.email}")
    private String email;


    public void run(String... args) {
        if (userRepository.findByUsername(username).isEmpty()) {

            AppUser user = new AppUser(
                    username,
                    passwordEncoder.encode(password),
                    LocalDate.of(2006, 9, 16),
                    Gender.MALE,
                    email
            );

            userRepository.save(user);
        }
    }
}
