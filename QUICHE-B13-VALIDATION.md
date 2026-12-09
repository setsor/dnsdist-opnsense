# Quiche 0.24.5 — B13 development checkpoint (2026-12-09)

**VALIDATED_CANDIDATE_ONLY** — source consolidation complete; DNSdist 2.1.4 integration pending. The published dnsdist 2.1.3 release and production deployment are unchanged.

This checkpoint records the local B12–B13 development series, including platform/build adaptations, FFI ownership fixes, HTTP/3 and QPACK accounting/stream lifecycle hardening, collected stream range compaction, PTO backoff corrections, dependency updates and warning cleanup. The cumulative source diff is the authoritative record of actual modifications; this summary is not a claim that all vulnerabilities have been eliminated.

## Validation

| Check | Result |
| --- | --- |
| G9 cold Rust test build | 108 packages compiled, 0 fresh, 0 warnings |
| G9-R1 Rust test rerun | 983 passed, 0 failed, 0 ignored, 0 filtered |
| Supplemental dependency probes | 6/6 passed (3 native host + 3 target fat LTO) |
| Release build | 80 compiled + 12 fresh = 92 packages; 0 compiler warnings |
| HTTP/3 loopback smoke tests | 3/3 passed (Quiche client/server, not DNSdist DoH3) |
| C ABI exported symbol set | 168 symbols, unchanged vs G7B |
| Release artifacts | 5/5 byte-identical vs G7B |
| BoringSSL archives | 4/4 SHA-256 matches vs G7B |
| B13-H-R3 complete source replay | 486 changes; 30,734 entries, executable modes identical |

The initial G9 supplemental link failure was caused by combining native host rlibs and LTO target rlibs. G9-R1 resolved this in the probe harness without modifying source files or disabling the selected warning checks. Zero warnings refers to these measured compiler scopes, not all Rust features, targets, Clippy, runtime logs or future compiler versions. The release step reused twelve packages from the cold test build.

## Source consolidation

B13-H-R2 independently prepared the captured FreeBSD port from 344 checksum-verified distfiles. B13-H-R3 authenticated that baseline and reapplied the cumulative patch on a private copy. The final patch changes 486 paths (178 additions, 186 deletions, 122 modifications), including the exact Cargo.lock and vendor tree changes. The large dependency-version replacement accounts for much of the diff. The two `.orig` deletions are exact port-generated backup files. All protected artifacts and source trees remained unchanged.

| SHA-256 | Value |
| --- | --- |
| Prepared baseline ledger | `73e2998ac492af72d9ba43b96321edd5321e9f10f99b40f2f80b1a920ee08617` |
| Validated and replayed candidate ledger | `491dced766266a3e8afa0530104855770461c5d1b318dbde688834fb0f6ee96b` |
| Cumulative patch | `a09cf0e7e8ba55f921e709e23f909fc646504bf8ba3f50f6d1a55edeba91c8da` |
| libquiche.so | `0d0c050014addbf80ea8a731555c50ad709c8c38d80ceda52db04452c8089bd4` |
| G9-R1 validation report (retained privately) | `974bad9706166040c7b3dc7d5f9fbd1412d9f5cb3198e3fc25064b62b65ae461` |
| B13-H-R3 original export (retained privately) | `298e24de4b55c89ee00a7fad53432b480e819589ebb40546beb5c94030a2cb31` |

## Repository contents and provenance

- [Cumulative patch and manifest](patches/quiche/0.24.5/) — exact verified bytes; G9-only historical patch included separately.
- [Machine-readable validation](manifests/quiche-B13G9R1.json) — original record from the replay export.
- [Captured local port recipe, replay tool, and build instructions](build/quiche/0.24.5/BUILD.md).
- [Port and distfile provenance](manifests/quiche/0.24.5/provenance.json) — four captured recipe files match the public FreeBSD port reference byte-for-byte; the local Makefile and two additional patches are identified separately. Original ports framework hashes are retained. The complete original make.conf and a full independent external binary reproduction have not been captured or verified.

Raw logs, machine-specific paths, credentials, test private keys, live DNS configuration and binary packages are not published in this checkpoint. This is a source and validation checkpoint, not a package release or a comprehensive security audit.

## Next: B14

Integrate this exact Quiche candidate with the native dnsdist 2.1.4 build on an isolated development environment. The existing B08 dnsdist 2.1.4 package remains the protected reference; a new integration build, DNS-specific DoQ/DoH3 testing, package QA and deployment acceptance are pending.
