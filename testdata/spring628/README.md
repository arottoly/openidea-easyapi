# Spring Framework 6.2.8 oracle

`oracle.json` is produced by real Spring Framework **6.2.8** classes:

- `PathPattern.combine`
- `RequestMethodsRequestCondition.combine`
- `ConsumesRequestCondition` / `ProducesRequestCondition.combine`
- `ParamsRequestCondition` / `HeadersRequestCondition.combine`
- `RequestMappingInfo.combine`
- `RequestMappingHandlerMapping` registrations for the controllers under `oracle-src`

EasyApi compares against that dump in `src/spring_oracle.rs`.

Current dump sizes (regenerate to refresh): about **98** path combines, **56** method combines,
**18** media combines, **4** constraint combines, **16** `RequestMappingInfo` combines,
**53** handler mappings.

Coverage includes MediaType constants, multi-produces/consumes, negated media and params,
charset produces, Content-Type/Accept header folding, stacked `@RequestMapping` preference,
`@AliasFor` composed path/media attributes, interface inheritance overrides, nested path
variables, versioned regex paths, form-urlencoded consumes, and `@PathVariable` name mismatches.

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
