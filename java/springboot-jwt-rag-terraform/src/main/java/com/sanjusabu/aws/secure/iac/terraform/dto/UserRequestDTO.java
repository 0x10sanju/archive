package com.sanjusabu.aws.secure.iac.terraform.dto;

import com.sanjusabu.aws.secure.iac.terraform.enums.Gender;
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
