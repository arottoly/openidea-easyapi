# Spring Framework 6.2.8 oracle

`oracle.json` is produced by real Spring Framework **6.2.8** classes:

- `PathPattern.combine`
- `RequestMethodsRequestCondition.combine`
- `ConsumesRequestCondition` / `ProducesRequestCondition.combine`
- `RequestMappingInfo.combine`
- `RequestMappingHandlerMapping` registrations for the controllers under `oracle-src`

EasyApi compares against that dump in `src/spring_oracle.rs`.

## Regenerate

Requires JDK 21 and Maven.

```bash
mvn -f testdata/spring628/oracle-src/pom.xml -q package exec:java \
  -Dexec.args="$PWD/testdata/spring628/oracle.json"
cargo test --lib spring_oracle
```

The Java fixtures under `fixtures/` mirror the nested controllers in
`oracle-src/.../CombineControllers.java` so EasyApi can parse the same
annotations the Spring handler mapping registered.
