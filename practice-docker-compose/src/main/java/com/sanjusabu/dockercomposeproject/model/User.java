package com.sanjusabu.dockercomposeproject.model;


import jakarta.persistence.*;
import lombok.*;

@Entity
@Table(name = "user_table")
@Getter
@ToString
@AllArgsConstructor
@NoArgsConstructor
public class User {

    @Id
    @SequenceGenerator(
            name = "user_table_sequence",
            sequenceName = "user_table_sequence",
            allocationSize = 1
    )
    @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "user_table_sequence")
    @Setter(AccessLevel.NONE)
    private Long userId;

    @Setter
    private String userName;

    @Setter
    private Integer userAge;
}
