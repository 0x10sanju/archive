package com.sanjusabu.aws.infra.security;

import lombok.extern.slf4j.Slf4j;
import org.springframework.boot.CommandLineRunner;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@Slf4j
@SpringBootApplication
public class ChatbotProjectApplication implements CommandLineRunner {

    public static void main(String[] args) {
        SpringApplication.run(ChatbotProjectApplication.class, args);
    }


    @Override
    public void run(String... args) {
        log.info("Application started");
    }
}
