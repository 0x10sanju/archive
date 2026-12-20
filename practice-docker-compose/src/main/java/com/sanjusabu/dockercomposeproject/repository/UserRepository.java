package com.sanjusabu.dockercomposeproject.repository;

import com.sanjusabu.dockercomposeproject.model.User;
import org.springframework.data.jpa.repository.JpaRepository;

public interface UserRepository extends JpaRepository<User, Long> {}
