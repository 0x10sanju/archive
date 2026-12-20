package com.sanjusabu.aws.secure.iac.terraform.service;

import com.sanjusabu.aws.secure.iac.terraform.dto.ChatbotRequestDTO;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;
import org.springframework.web.client.RestTemplate;

@Service
public class ChatbotService {

    @Value("${fastapi.chatbot.endpoint}")
    private String fastapiEndpoint;

    private final RestTemplate restTemplate;

    public ChatbotService(RestTemplate restTemplate) {
        this.restTemplate = restTemplate;
    }

    // POST
    public ResponseEntity<String> chatbot(ChatbotRequestDTO request) {

        return ResponseEntity.ok(
                restTemplate
                        .postForObject(
                                fastapiEndpoint,
                                request,
                                String.class
                        )
        );
    }
}
