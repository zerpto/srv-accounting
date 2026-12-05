# Agent guide: Zerpto accounting

Two projects in one repository. Open the one the task belongs to and read its `AGENTS.md` before
working; its rules win over this file.

- `service/`: the Rust service. Run its commands from there. Do not run `cargo` there; list the
  commands for the user.
- `federation/`: the federated frontend (accounting screens). The extension's `manifest.yaml` is at the repository root, served by the service.
  pnpm only.

Never run remote git operations. Never read or print `.env`.
