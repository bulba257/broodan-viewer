# Security

Broodan Viewer is designed to open local files without a network connection. Model parsers process untrusted binary data; the existence of size limits and path restrictions is not a guarantee that every file is safe.

## Reporting a vulnerability

If the repository maintainer has enabled GitHub private vulnerability reporting, use the repository's Security page to submit a private report. Otherwise, use a private contact channel established with the maintainer. No maintainer email address is specified here.

Please include:
- Application version, Windows version, and steps to reproduce.
- A minimal synthetic input where possible.
- Expected impact without disclosing credentials, private files or private identifying information.

Do not publish a working exploit or upload personal models in a public issue. There is no promised response SLA. Prefer the newest available release and check third-party parser updates. The existing portable application is not code-signed; obtain release files from a trusted source and compare published SHA-256 hashes when available.
