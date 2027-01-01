# Contributing to PerfectLingua

Thanks for helping improve PerfectLingua! Bug reports, precision improvements, and focused PRs are welcome.

## Local setup

```sh
git clone https://github.com/<your-user>/PerfectLingua.git
cd PerfectLingua
cp .env.example .env
set -a; . ./.env; set +a
cargo build --release -p lt-cli
```

## Before opening a PR

1. Keep changes focused on `es-ES`, `ca-ES`, or `en-AU` unless fixing shared engine code.
2. Do not commit `.env`, credentials, tokens, database files, or generated build output.
3. Run the relevant checks:
   ```sh
   cargo fmt --all
   cargo test -p lt --test audit_rules --test spanish --test catalan
   cargo test -p lt-http --lib
   ```
4. For rule changes, include positive and negative examples and mention whether the rule is default or `picky`.
5. For data sync changes, update `upstream.json` and `data/manifest.json` with provenance, and do not renumber rule IDs.

## Commit and PR style

- Use clear commit messages, e.g. `fix(es): anchor question mark after vocative`.
- Explain what changed, how it was tested, and any known overlap with upstream rules.
- Keep generated/vendor data changes separate from engine logic where practical.

## Reporting bugs / requesting features

Open a GitHub issue using the bug report or feature request template. Include:
- language variant (`es-ES`, `ca-ES`, `en-AU`)
- input sentence and expected correction
- actual output and whether `level=picky` was used
- environment (OS, Rust version, deployment mode if relevant)