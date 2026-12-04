import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

import org.springframework.core.annotation.AliasFor;
import org.springframework.web.bind.annotation.*;

@Target(ElementType.METHOD)
@Retention(RetentionPolicy.RUNTIME)
@RequestMapping(method = RequestMethod.POST)
@interface JsonPost {
	@AliasFor(annotation = RequestMapping.class, attribute = "path")
	String uri() default "";

	@AliasFor(annotation = RequestMapping.class, attribute = "consumes")
	String[] contentType() default {};

	@AliasFor(annotation = RequestMapping.class, attribute = "produces")
	String[] accept() default {};
}

@RestController
class AliasForMedia {
	@JsonPost(uri = "/echo", contentType = "application/xml", accept = "text/plain")
	public String echo(@RequestBody String body) {
		return body;
	}
}
