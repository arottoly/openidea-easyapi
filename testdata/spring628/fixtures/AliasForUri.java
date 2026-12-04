import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

import org.springframework.core.annotation.AliasFor;
import org.springframework.web.bind.annotation.*;

@Target(ElementType.METHOD)
@Retention(RetentionPolicy.RUNTIME)
@RequestMapping(method = RequestMethod.GET)
@interface GetJson {
	@AliasFor(annotation = RequestMapping.class, attribute = "path")
	String uri() default "";
}

@RestController
class AliasForUri {
	@GetJson(uri = "/books")
	public String list() {
		return "ok";
	}
}
