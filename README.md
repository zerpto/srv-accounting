# Zerpto accounting

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `accounting`: the chart of accounts, general ledger (journal entries, periods), expenses, income, cash, credit cards, bank reconciliation, fixed assets and the financial reports (only accounts, journal entries and periods are built so far). HTTP `4006`, gRPC `5006`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3015`), which `web.app` shows once the extension is registered in IAM and enabled. See its README |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend, built from the root of this repository exactly like the other
services (see `srv.inventory/README.md` for the full description of the build arguments, base images, secrets and
the release workflow):

```sh
docker build --secret id=GIT_AUTH_TOKEN -t zerpto/accounting:dev .                                   # fast
docker build --secret id=GIT_AUTH_TOKEN --build-arg PRODUCTION=true -t zerpto/accounting:<version> .  # release
```

Default ports: `4006` (HTTP), `5006` (gRPC), `3015` (frontend); change them at run time with `PORT`, `GRPC_PORT`
and `FRONTEND_PORT`. The [Dockerfile](Dockerfile), [docker/](docker) and
[Dockerfile.dockerignore](Dockerfile.dockerignore) are the same in every service except the values under "The
service" at the top of the Dockerfile.

Note: `service/Cargo.toml` still points `zerpto-core` at the sibling `../../srv.core` by path, which the Docker
build cannot see. Switch it to the git tag (as `srv.inventory/service/Cargo.toml` does) before building the image.

## Commits and versions

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), checked by
[`.githooks/commit-msg`](.githooks/commit-msg) with Commitizen. Enable the hook once per clone:

```sh
git config core.hooksPath .githooks
```

`cz bump` raises the version in [`.cz.toml`](.cz.toml), `service/Cargo.toml` and `federation/package.json`.
Refresh `service/Cargo.lock` with Cargo afterwards.

## Releasing

The repository has one version, in `federation/package.json`, `service/Cargo.toml`, `service/migration/Cargo.toml` and
`service/Cargo.lock` and `manifest.yaml`. `python3 scripts/version.py set 0.2.0` writes all of
them and `python3 scripts/version.py check` fails if they differ.

On GitHub, run the workflow [Set Version](.github/workflows/version.yaml) with the new version: it opens a pull
request on `main` from `release/v<version>`. Merging it makes [Tag Version](.github/workflows/tag.yaml) push the tag
`v<version>`, create a draft GitHub release (generated notes; a version such as `0.2.0-rc.1` is marked as a pre-release).
Publishing the draft starts [release-build.yaml](.github/workflows/release-build.yaml), which builds the optimised image and publishes
it as `ghcr.io/<owner>/accounting`, tagged with the version, its `major.minor` and `latest`. Running Build Docker Image on a tag, builds it too. The image layers are cached in the registry
(`ghcr.io/<owner>/accounting-buildcache:cache`).

It needs the repository secret `REPO_READ_TOKEN` (a token that can read `srv-core`, `contract-proto`, `web-ui` and
`web-sdk`), read access to the packages `baseimg-builder` and `baseimg-runtime` (published by `infra.container`), and
optionally the repository variable `BASE_IMAGE_TAG`. The repository setting "Allow GitHub Actions to create and approve
pull requests" must be on, and CI does not start on that pull request by itself (close and reopen it).
