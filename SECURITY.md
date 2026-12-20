# Security Policy

This document describes how security issues in **composition** are reported,
triaged, and fixed.

## Supported versions

| Version | Supported |
| --- | --- |
| 3.x | ✅ Actively supported |
| 2.x | ❌ No longer supported |

Only the latest minor release receives security fixes. If you are on an
unsupported version, upgrade to a supported release before reporting.

## Reporting a vulnerability

**Do not open a public issue** for a security vulnerability.

Instead, report it privately through **GitHub Security Advisories**:

1. Go to the **Security** tab of the repository.
2. Choose **Report a vulnerability**.
3. Describe the issue with enough detail to reproduce it (affected version,
   steps, and impact).

Alternatively, contact the maintainer at `lalitm1004@gmail.com`.

### What to expect

- You will receive an acknowledgement within **5 business days**.
- We will triage the report and confirm or decline it, with reasoning.
- For confirmed issues we aim to publish a fix and a coordinated advisory
  (GHSA) before or alongside public disclosure. We request you do not disclose
  the issue publicly until a fix is available.

## Security model

`composition` is a **local, non-networked** analysis tool. It makes no network
requests and does not execute the code it inspects. Its primary input is a
filesystem tree and, optionally, a `config.toml`.

### Considered in scope

- **Untrusted trees** — the tool walks and reads arbitrary directory trees.
  Pathologically deep trees, symlink loops, or very large files may cause
  excessive resource use (see below).
- **Symlink following** — `follow_symlinks` is off by default. Enabling it can
  cause the walk to escape the target directory; treat it as a trusted-input
  feature.
- **Configuration parsing** — `config.toml` is parsed as untrusted input.
- **Denial of service** — unbounded parallelism or an enormous tree can exhaust
  CPU/memory. `--threads` bounds the worker pool.

### Out of scope

- Network-based attacks (the tool does not listen on or connect to the network).
- Execution of the analyzed code (the tool only reads and classifies text).
- Anything that requires an already-compromised machine or process.

## Supply chain

Dependencies are pinned by `Cargo.lock` and continuously scanned for known
vulnerabilities and license-policy violations with
[`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (see `deny.toml`).
