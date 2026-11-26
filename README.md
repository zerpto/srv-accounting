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
