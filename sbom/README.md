# SBOM

Software bill of materials for the fork `Terminal-Clients/yazi`, generated for `INFOSEC-30776`
(information-security request of 2026-12-04: describe where the software is used and provide manifests that a
scanner can read).

Commit: `22b8e90`.

| File | Contents |
|---|---|
| `sbom/cyclonedx-yazi-22b8e90.json` | 583 components |

`direct-dependencies.md` lists the direct declarations (runtime, dev, build) from `Cargo.toml` / `package.json`
at the same commit - the security report was about **direct** dependencies, and an SBOM alone mixes them with
transitive ones.

## Reproduce

```sh
syft dir:. -o cyclonedx-json@1.6=sbom/cyclonedx-yazi-22b8e90.json \
  --source-name yazi --source-version 22b8e90 \
  --exclude './.git/**' --exclude './target/**' --exclude './node_modules/**' --exclude './sbom/**'
```

Versions: syft 1.57.2, CycloneDX 1.6 JSON. Every file validates against
`bom-1.6.schema.json` with 0 errors (python-jsonschema 4.26.0).

## Why a scanner may fail on this repository

The repository has one `Cargo.lock` in format version 4 (Cargo 1.78+). A scanner that supports only
lockfile versions 1-3 reports a parse error instead of scanning.

Recommendation for the information-security scanner: scan the CycloneDX file (or `direct-dependencies.md` for the
direct set) instead of walking the repository for lockfiles.

## Current findings (OSV database, 2026-12-07)

`osv-scanner` 2.7.1 parses the lockfiles of this repository without errors and reports **3** advisories in the
following packages:

| Package | Version | Advisories | Manifest |
|---|---|---|---|
| `bincode` | `1.3.3` | 1 | `yazi/Cargo.lock` |
| `chrono` | `0.4.45` | 1 | `yazi/Cargo.lock` |
| `curve25519-dalek` | `5.0.0` | 1 | `yazi/Cargo.lock` |

Dev-only and test-fixture manifests are marked by their path; they are not part of the shipped artifact.
