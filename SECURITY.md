# Security Policy

usaBOXING handles sensitive athlete performance evidence. Security issues should be treated as product defects even when the repository is pre-release.

## Reporting

Do not open public issues for vulnerabilities, exposed credentials, athlete data leaks, or bypasses of validation, consent, or tenant isolation. Report privately to the repository owner.

## Scope

Security-sensitive areas include:

- session bundles and asset integrity;
- C ABI and Swift boundary handling;
- athlete identifiers and physiological data;
- video and annotation data;
- local and hosted storage;
- consent, export, audit, and deletion workflows;
- CI secrets and release artifacts.

## Current Status

The project is pre-release. Hosted multi-tenant security, encryption, audit logging, and formal incident response are roadmap items under M10.

## Medical Boundary

usaBOXING is sport-performance software. It must not make diagnosis, treatment, or medical-device claims unless a regulated pathway is intentionally opened and documented.
