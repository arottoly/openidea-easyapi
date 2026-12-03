package shop.dto;

import jakarta.validation.constraints.Email;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.Size;

record OrderForm(
        @NotBlank @Size(min = 1, max = 40) String title,
        @Email String email,
        @Size(min = 1, max = 5) java.util.List<String> tags) {}
