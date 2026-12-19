# Build, Tags, and Release Process

Version policy: [versioning.md](versioning.md). Locus uses namespaced component release lines.

## Local verification

```bash
cargo check --workspace
cargo test --workspace
cargo check --examples -p locus-sdk
```

## Tag prefixes

1. `locus-core-rs/v...`
2. `locus-sdk/v...`
3. `locus-surreal-adapter/v...`
4. `locus-sqlite-adapter/v...`
5. `locus-wasm/v...`
6. `locus-mcp/v...`
7. `locus-gateway/v...`
8. `locus-cli/v...`
9. `locus-durable-object/v...`

## Artifact matrix

| Component | Artifact Type | Build Command | Publish Action |
| --- | --- | --- | --- |
| `locus-core-rs` | crates.io package | `./locus-core-rs/publish-crates.sh` | add `--publish` for actual crates.io publish |
| `locus-sdk` | crates.io package | `./locus-sdk/publish-crates.sh` | add `--publish` for actual crates.io publish |
| `locus-surreal-adapter` | crates.io package | `./locus-surreal-adapter/publish-crates.sh` | publish after core, before sdk |
| `locus-sqlite-adapter` | crates.io package | `./locus-sqlite-adapter/publish-crates.sh` | publish after core, before sdk |
| `locus-durable-object` | Worker sources | `npm test` in `locus-durable-object` | git tag only; not published to npm |
| `locus-wasm` | browser WASM bundle | `cd locus-web && npm run build:wasm` | git tag only; not published to crates.io |
| `locus-mcp` | multi-platform archives | `./locus-mcp/build.sh` | `./locus-mcp/build.sh --publish` |
| `locus-gateway` | multi-platform archives | `./locus-gateway/build.sh` | `./locus-gateway/build.sh --publish` |
| `locus-cli` | multi-platform archives | `./locus-cli/build.sh` | `./locus-cli/build.sh --publish` uploads assets to `locus-cli/vX.Y.Z` |
| `locus-mcp` | Docker image | `./locus-mcp/build-image.sh ghcr.io/entasislabs/locus-mcp:X.Y.Z` | `docker push ghcr.io/entasislabs/locus-mcp:X.Y.Z` |
| `locus-gateway` | Docker image | `./locus-gateway/build-image.sh ghcr.io/entasislabs/locus-gateway:X.Y.Z` | `docker push ghcr.io/entasislabs/locus-gateway:X.Y.Z` |

## Master orchestration script

Use the root-level wrapper to orchestrate component release and image scripts in one place:

```bash
./scripts/release.sh              # preflight (check + test)
./scripts/release.sh --build      # preflight + release artifact builds
./scripts/release.sh --build --publish
```

Or invoke `./build.sh` directly with explicit versions:

```bash
./build.sh --mode release \
  --targets core,mcp,gateway,cli \
  --mcp-version 0.6.0 \
  --gateway-version 0.7.0 \
  --cli-version 0.6.0
```

Common patterns:

```bash
# Release artifacts/checks only
./build.sh --mode release --mcp-version 0.6.0 --gateway-version 0.7.0 --cli-version 0.6.0

# Release artifacts/checks and publish outputs to GitHub/crates.io targets
./build.sh --mode release --mcp-version 0.6.0 --gateway-version 0.7.0 --cli-version 0.6.0 --publish

# Build and tag only service images (mcp + gateway)
./build.sh --mode images --stack services --mcp-version 0.6.0 --gateway-version 0.7.0
```

## Release readiness checks

1. Workspace compile and tests pass.
2. SDK examples compile and run in the CI smoke path.
3. Host compatibility checks pass for MCP and Gateway contracts.
4. Crate changelogs and migration notes are updated.
5. Version policy review is complete for the target release line.

## Technical docs site

Build the mdBook guide and workspace rustdoc from the repo root (requires `mdbook` and `mdbook-mermaid`):

```bash
./docs/build-technical-docs.sh
```

Generated output lands under `docs/technical/` (`book/index.html`, `api/index.html`, and combined `index.html`).

## Crate changelogs

- [locus-core-rs/CHANGELOG.md](../locus-core-rs/CHANGELOG.md)
- [locus-sdk/CHANGELOG.md](../locus-sdk/CHANGELOG.md)
- [locus-surreal-adapter/CHANGELOG.md](../locus-surreal-adapter/CHANGELOG.md)
- [locus-sqlite-adapter/CHANGELOG.md](../locus-sqlite-adapter/CHANGELOG.md)
- [locus-durable-object/CHANGELOG.md](../locus-durable-object/CHANGELOG.md)
- [locus-mcp/CHANGELOG.md](../locus-mcp/CHANGELOG.md)
- [locus-gateway/CHANGELOG.md](../locus-gateway/CHANGELOG.md)
- [locus-cli/CHANGELOG.md](../locus-cli/CHANGELOG.md)
