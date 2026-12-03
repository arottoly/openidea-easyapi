# Security

## Reporting

Open a GitHub issue only for a problem that is already safe to describe in public. For a vulnerability, email the maintainer through the address on the GitHub profile of [arottoly](https://github.com/arottoly) and wait for a private reply before filing a public issue.

Do not send tokens, the publisher signing key, or a private codebase in the report. A short description and a synthetic Java fixture are enough.

## What this plugin stores

Apifox and YApi tokens belong in OpenIDEA's secret store, under the names declared in `plugin.toml`. Project YAML may contain `token-ref` only. Generated cURL, `.http` files, logs, and clipboard text use placeholders such as `{{token}}` or `@token`.

The publisher signing key is an Ed25519 seed used to sign `.oiplugin` packages. It is not part of the source tree. GitHub Actions reads it from the `OPENIDEA_SIGNING_KEY` secret, and only on a tag push to this repository, not on pull requests.

## Supported versions

Security fixes target the current release and OpenIDEA 0.1.57 (plugin API 1.20). A package built for a newer plugin API does not load there.
