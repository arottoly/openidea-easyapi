package shop.dto;

import com.fasterxml.jackson.annotation.JsonProperty;

class OrderVO extends Audited {
    /** Buyer-facing title. */
    private String title;

    @JsonProperty(access = JsonProperty.Access.READ_ONLY)
    private String id;

    @JsonProperty(access = JsonProperty.Access.WRITE_ONLY)
    private String password;
}
