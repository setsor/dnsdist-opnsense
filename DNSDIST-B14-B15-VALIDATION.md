# dnsdist 2.1.4 — OPNsense 26.7.11 development checkpoint

Historical status as of 2026-12-10: **DEV installation validated; production upgrade not yet performed at that checkpoint.** This is an unofficial build, not a PowerDNS or OPNsense release. The published 2.1.3 release remains unchanged.

## Build and package identity

| Component | Validated version |
| --- | --- |
| Target | OPNsense 26.7.11 amd64 / FreeBSD 15.1-RELEASE-p8 |
| dnsdist | 2.1.4 (`dns/dnsdist`) |
| quiche | 0.24.5_11 (`net/quiche`, project-built companion) |
| OpenSSL | official OPNsense `openssl-3.5.10,1`, ABI 17 |
| Toolchain | FreeBSD clang 19.1.7; Rust 1.99.1_4 (rustc 1.99.1, LLVM 23.1.1); Meson 1.12.1 |

See [package checksums](manifests/dnsdist/2.1.4/SHA256SUMS), [dnsdist manifest](manifests/dnsdist/2.1.4/dnsdist-manifest.json), [quiche manifest](manifests/dnsdist/2.1.4/quiche-manifest.json), and [build provenance](build/dnsdist/2.1.4/BUILD.md). The DNSdist package contains the exact tested executable (SHA256 `81c5a60001892c186b1038dbd65660b3ea801335733a672c75b0231a196fc0ec`). The installed and observed shared Quiche library SHA256 is `06537ed5ebae87424bd422b141d5ddcb16b7f2d2488d9edcd179face7ddaaaa5`. Both packages use the ordinary `/usr/local` layout.

## Validation

- B14-R3C-R4: 45 official package identities aligned to the OPNsense/OPNsense-aux catalog, plus project Quiche. B14-R4A-R1: observed dependency closure 46 including Quiche; 130 native DNSdist units, 28 Rust crates, zero compiler/configure/stage QA warnings. Five exact-source warning corrections, no change to the libssl implementation. Provider profile: ENGINE off, Providers on, zero ENGINE imports. No private RUNPATH.
- Quiche R4: authenticated B13 source ledger (30,734 entries), 983/983 Rust tests, six supplemental probes, three HTTP/3 tests, 168 exported C symbol/type pairs unchanged. R4 contains 36 compiler-family probe diagnostic lines caused by build observation; **not raw zero-warning logs**. Standard port strip and package integrity checked. Native evidence: 399/399 BoringSSL object records, 30 Quiche and three DNSdist Rust-native records, no missing observed objects. This is not a full filesystem trace.
- B15R2: install the two exact packages on the development appliance; Quiche was reused, DNSdist added, no other installed package changes. 23/23 package payload checks, 17/17 official runtime package identities, 98/98 BASE/official library hashes, 99/99 complete DNSdist runtime closure. UDP, TCP, DoT, DoQ, DoH2 GET/POST and DoH3 GET/POST all passed with the temporary test backend answering `192.0.2.42`. TLS verification was logged for all six encrypted cases. The temporary test instance was stopped and permanent service was not enabled.
- Production read-only preflight: same OS version and all 98 BASE/official runtime file hashes match. Three installed package repository labels differ (lmdb0, re2, tinycdb); all three local package integrity checks passed and versions/origins match. This does not independently authenticate the original package archives. No production package or configuration changes. Static configuration review found DNSTAP only in comments/examples and no ENGINE hints. Actual configuration execution and live production migration were pending at this checkpoint.

## Important compatibility differences from 2.1.3

This profile uses official OPNsense OpenSSL packages (ABI 17), not the historical FreeBSD BASE OpenSSL ABI 35 build. OpenSSL ENGINE support is disabled, Providers enabled. DNSTAP/FrameStream is disabled in this profile, whereas the previous 2.1.3 build included it. DNSCrypt and the eight tested protocol cases remain enabled. Do not assume compatibility with an arbitrary configuration, another release/architecture, or use of DNSTAP or ENGINE. Review effective config including includes, verify target runtime library identities, and back up package archives and configuration before deployment. Load, endurance, full feature and independently reproducible binary tests are not claimed.

The repository checkpoint provides source deltas and provenance. The source and notice inspection performed for RC1 is recorded below. Raw private logs, configuration files, keys and certificates are not included.

## B15-R5 — public RC1 publication (2026-12-11 EET)

The [RC1 pre-release](https://github.com/setsor/dnsdist-opnsense/releases/tag/v2.1.4-opnsense-26.7.11-amd64-rc1) was published at 2026-12-10T23:00:50Z from the immutable source checkpoint `6124f0a6da7d06b1ec16b2d591c0c34ab7b2b034`. GitHub release ID 477372371; seven uploaded assets with matching recorded sizes and SHA-256 digests. The original six assets are unchanged. The additional `source-notices.zip` has SHA-256 `d4fecdfa62e3933d82972e0d34c9517977b6ccda442ea3627268932bb6d34b89`.

B15-R2 inspected 381/381 upstream archives, verified 394/394 source/build-control members and located 228/228 Cargo graph entries. B15-R5 authenticated the `relative-path 1.9.3` crate's original VCS revision, verified the two intended B13 patch postimages, and added the original MIT and Apache-2.0 workspace license texts. The mechanical notice inventory has zero remaining flagged exceptions. The notice closure is an identity/inventory check, not a legal certification or a claim that the binaries have been independently reproduced.

See the [machine-readable publication record](manifests/dnsdist/2.1.4/rc1-publication.json). Production remained unchanged at RC1 publication; effective configuration validation and migration approval were pending. The 2.1.3 stable release remains unchanged.

## Subsequent production validation — 2026-12-11

B16-R2 passed the exact persistent startup configuration check on isolated DEV. B17-R3 verified rollback artifacts; the subsequent DEV reinstall rehearsal was not completed. The explicitly authorized B17 production migration succeeded without rollback. B18 core plain-DNS operational checks passed, with limitations for WAN REFUSED responses, incomplete IPv6 parsing and untested encrypted frontends. See [the production validation record](PRODUCTION-VALIDATION-2026-12.md) for the precise scope and next-version plan. RC1 assets and the stable release remain unchanged.
