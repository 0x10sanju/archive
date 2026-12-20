package com.sanjusabu.dockercomposeproject;

import lombok.extern.slf4j.Slf4j;
import org.springframework.boot.CommandLineRunner;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@Slf4j
@SpringBootApplication
public class DockerComposeProjectApplication implements CommandLineRunner {

    public static void main(String[] args) {
        SpringApplication.run(DockerComposeProjectApplication.class, args);
    }

    public void run(String... args) {
        log.info("Application started");
    }

}
