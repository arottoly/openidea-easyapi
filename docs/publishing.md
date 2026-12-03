# Publishing

EasyApi 的后续版本沿用同一个 Publisher `arottoly` 和同一把签名密钥。不要为了发一个版本重新生成密钥。

The publisher id is the GitHub login `arottoly`. The plugin id is `arottoly.easyapi`. Packages are signed with one Ed25519 seed and attached to a GitHub release. The community marketplace is a pull request to [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins).

## Signing key

`openidea-plugin keygen` writes a 32-byte seed as base64. That file is the private key.

- On the machine that created the 0.3.0 key, the file is `~/.config/easyapi/arottoly.key` and its mode is `600`.
- GitHub Actions reads the same text from the repository secret `OPENIDEA_SIGNING_KEY`. The secret is available only to the Release workflow, which runs on a tag push and not on pull requests.
- GitHub will not show the secret again. Copy `~/.config/easyapi/arottoly.key` into a password manager before this machine goes away. Do not commit it, paste it into an issue, or print it in a log.
- The public key is the one registered in `publishers/arottoly.toml` in the marketplace repository. It is not a backup of the seed.
- A later version must be signed with this key. To rotate, add the new public key, keep the old one, and register the endorsement from `openidea-plugin endorse` as the marketplace README describes. Do not replace the key silently.

## A new version

1. Set the same version in `Cargo.toml` and `plugin.toml`.
2. Write the notes in `CHANGELOG.md`.
3. Commit and push `main`. Wait until the CI workflow is green.
4. Tag that commit and push the tag. The tag is `v` plus the version, for example `v0.3.1`.

   ```bash
   git tag v0.3.1
   git push github v0.3.1
   ```

5. The Release workflow runs the tests, builds the wasm component with OpenIDEA 0.1.56 and WASI SDK 34, signs `arottoly.easyapi-<version>.oiplugin`, checks it, and creates the GitHub release with `SHA256SUMS`.
6. Download the release asset and confirm its SHA-256 matches `SHA256SUMS`. Do not reuse a hash from a package built somewhere else.
7. On a fork of `l0ng-ai/openidea-plugins`, add a `[[versions]]` table to `plugins/arottoly.easyapi.toml`. Keep the older versions. Open a pull request. The marketplace CI downloads the asset, checks the hash, runs `openidea-plugin check`, and verifies the signature.

This repository's GitHub token cannot open that marketplace pull request by itself. The Release workflow does not request a token that can push to another repository. Open the marketplace pull request locally with `gh`, from the fork, after the release exists.

## What a marketplace entry looks like

`publishers/arottoly.toml` is created once:

```toml
name = "arotto"
owners = ["arottoly"]
keys = ["<public key>"]
revoked-keys = []
```

Each published package is one table:

```toml
repository = "https://github.com/arottoly/openidea-easyapi"
suggest = ["pom.xml", "build.gradle", "build.gradle.kts"]

[[versions]]
version = "0.3.0"
package = "https://github.com/arottoly/openidea-easyapi/releases/download/v0.3.0/arottoly.easyapi-0.3.0.oiplugin"
sha256 = "<sha256 of that exact asset>"
```

Use the asset URL and the hash of the file GitHub is serving. A placeholder hash will fail the registry check.
