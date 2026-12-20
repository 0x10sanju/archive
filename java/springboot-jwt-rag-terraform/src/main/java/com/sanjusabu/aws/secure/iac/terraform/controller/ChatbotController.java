package com.sanjusabu.aws.secure.iac.terraform.controller;

import com.sanjusabu.aws.secure.iac.terraform.dto.ChatbotRequestDTO;
import com.sanjusabu.aws.secure.iac.terraform.service.ChatbotService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class ChatbotController {

    private final ChatbotService chatbotService;

    public ChatbotController(ChatbotService chatbotService) {
        this.chatbotService = chatbotService;
    }

    @PostMapping("/api/chatbot")
    public ResponseEntity<String> chatbot(@RequestBody ChatbotRequestDTO request) {

        return chatbotService.chatbot(request);
    }
}
