# Security Policy

## Reporting a vulnerability

Please **do not** disclose security issues in public issues. Contact the repository maintainers privately through GitHub's security advisory / private contact channel, and include reproduction steps and affected versions.

## Secrets and deployment hygiene

- Never commit `.env`, API keys, OAuth client secrets, admin password hashes, session cookies, tokens, or database files.
- Use `.env.example` as the template and keep real values in your deployment environment/secret manager.
- The gateway stores only Argon2id password hashes and SHA-256 token hashes in its local state file.
- Rotate credentials immediately if a secret is ever exposed.