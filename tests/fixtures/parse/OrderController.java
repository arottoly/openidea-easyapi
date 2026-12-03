package shop.web;

import org.springframework.web.bind.annotation.CookieValue;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestHeader;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.multipart.MultipartFile;
import shop.dto.OrderForm;
import shop.dto.OrderQuery;
import shop.dto.OrderVO;

@RestController
public class OrderController extends BaseController {
    /** Create an order. */
    @PostMapping("/orders")
    public ApiRes<PageResult<OrderVO>> create(
            @RequestBody OrderForm form,
            @RequestHeader("X-Shop") String shop) {
        return null;
    }

    @GetMapping("/orders")
    public org.springframework.data.domain.Page<OrderVO> search(
            OrderQuery query,
            @org.springframework.security.core.annotation.AuthenticationPrincipal OrderVO user) {
        return null;
    }

    @PutMapping("/orders/{id}")
    public OrderVO update(@RequestBody OrderVO body) {
        return null;
    }

    @PostMapping(value = "/orders/file", consumes = "multipart/form-data")
    public void upload(MultipartFile file) {}

    @GetMapping(value = "/orders/export", produces = "application/octet-stream")
    public org.springframework.core.io.Resource download() {
        return null;
    }

    @GetMapping("/orders/events")
    public org.springframework.web.servlet.mvc.method.annotation.SseEmitter events() {
        return null;
    }

    @GetMapping("/orders/raw")
    public byte[] raw() {
        return null;
    }

    @GetMapping("/orders/current")
    public OrderVO current(@CookieValue("sid") String sid) {
        return null;
    }
}
