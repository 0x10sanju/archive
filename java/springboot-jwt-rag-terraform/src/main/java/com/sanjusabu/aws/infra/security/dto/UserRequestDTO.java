package com.sanjusabu.aws.infra.security.dto;

import com.sanjusabu.aws.infra.security.enums.Gender;
import lombok.AllArgsConstructor;
import lombok.Getter;
import lombok.NoArgsConstructor;
import lombok.Setter;

import java.time.LocalDate;

@Getter
@Setter
@AllArgsConstructor
@NoArgsConstructor
public class UserRequestDTO {
    private String username;
    private String password;
    private LocalDate date_of_birth;
    private Gender gender;
    private String email;
}
