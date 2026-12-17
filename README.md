# Zerpto accounting

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `accounting`: the chart of accounts, general ledger (journal entries, periods), expenses, income, cash, credit cards, bank reconciliation, fixed assets and the financial reports (only accounts, journal entries, periods and cash accounts are built so far). HTTP `4006`, gRPC `5006`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3015`), which `web.app` shows once the extension is registered in IAM and enabled. See its README |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend, built from the root of this repository exactly like the other
services (see `srv.inventory/README.md` for the full description of the build arguments, base images, secrets and
the release workflow). Use the [Makefile](Makefile) (`make help`):

```sh
make build-dev     # fast build, tag zerpto/accounting:dev; zerpto-proto and @zerpto/ui from the local checkouts
make build-prod    # release build, tag zerpto/accounting:<version>; both from their GitHub tags
```

Temporary, while the contracts are unstable: `service/Cargo.toml` has `zerpto-proto` as a local path, so `build-dev`
passes `../contract.proto` as the named build context `contract.proto`, and `build-prod` rewrites the dependency to
the GitHub tag (`PROTO_TAG`, default read from the commented git line of `service/Cargo.toml`, else `v0.1.2`) with
[scripts/proto-git.sh](scripts/proto-git.sh). The tag must exist on GitHub and contain `accounting.proto`.
`service/Cargo.lock` must be current (`cargo update -p zerpto-proto` in `service/`). The GitHub token comes from
`GIT_AUTH_TOKEN` or the file `GIT_AUTH_TOKEN_FILE`. See the Dockerfile header for when to drop all this.

Temporary too, while `web.ui` is unstable: `federation/package.json` has `@zerpto/ui` as `link:../../web.ui`, so
`build-dev` also passes `../web.ui` as the named build context `web.ui` (only its `package.json` and `src/` are used;
run `pnpm install` in `federation/` first, the image builds with `--frozen-lockfile`), and `build-prod` rewrites the
dependency to the GitHub tag `UI_TAG` (default `v0.1.1`) with [scripts/ui-git.sh](scripts/ui-git.sh). That tag must be
pushed to the `web-ui` repository and contain the document kit (`DocumentPage`, `HeroNameField`, `RichPicker`), or the
build fails: tag `web.ui` first. Working on the frontend needs `web.ui` checked out beside this repository.

Default ports in the image: `80` (HTTP), `50051` (gRPC), `3030` (frontend); change them at run time with `PORT`, `GRPC_PORT`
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

## Releasing

The repository has one version, in `federation/package.json`, `service/Cargo.toml`, `service/migration/Cargo.toml` and
`service/Cargo.lock` and `manifest.yaml`. `python3 scripts/version.py set 0.2.0` writes all of
them and `python3 scripts/version.py check` fails if they differ.

On GitHub, run the workflow [Set Version](.github/workflows/version.yaml) with the new version: it opens a pull
request on `main` from `release/v<version>`. Merging it makes [Tag Version](.github/workflows/tag.yaml) push the tag
`v<version>`. The tag builds no image; publish a GitHub release for it, which starts
[release-build.yaml](.github/workflows/release-build.yaml): it builds the optimised image and publishes it as `ghcr.io/<owner>/accounting`, tagged with the version, its `major.minor` and `latest`. Running Build Docker Image on a tag, builds it too. The image layers are cached in the registry
(`ghcr.io/<owner>/accounting-buildcache` (one tag per architecture)).

It needs the repository secret `REPO_READ_TOKEN` (a token that can read `srv-core`, `contract-proto`, `web-ui` and
`web-sdk`), read access to the packages `baseimg-builder` and `baseimg-runtime` (published by `infra.container`), and
optionally the repository variable `BASE_IMAGE_TAG`. The repository setting "Allow GitHub Actions to create and approve
pull requests" must be on, and CI does not start on that pull request by itself (close and reopen it).
