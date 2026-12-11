# dnsdist 2.1.4 — production migration and operational validation

Date: **2026-12-11**. Target: OPNsense 26.7.11 / FreeBSD 15.1-RELEASE-p8 amd64.

**Result: production core PASS.** The exact published RC1 packages, dnsdist 2.1.4 and project Quiche 0.24.5_11, replaced the November 2.1.3 / Quiche 0.24.5_10 installation. The existing active configuration was preserved. No other package inventory changes were reported. The previous stable GitHub release remains available; RC1 remains a public pre-release.

- [RC1 packages and source assets](https://github.com/setsor/dnsdist-opnsense/releases/tag/v2.1.4-opnsense-26.7.11-amd64-rc1)
- [Machine-readable production validation and evidence digests](manifests/dnsdist/2.1.4/production-validation.json)
- [Current project state](manifests/dnsdist/2.1.4/release-state.json)

## B16 — persistent configuration validation

B16-R2 authenticated the exact persistent startup configuration and checked it with dnsdist 2.1.4 inside a temporary network-disabled DEV jail. Production matched all 98 base/official runtime file hashes and 17 package version/origin identities. DEV matched all 99 runtime files and 17 official package identities. The configuration check returned zero, with no flagged diagnostics. The jail was removed, and the DEV permanent installation and production process/configuration/package inventory remained unchanged. This check was not live TLS loading, binding, backend traffic or runtime-console-state validation.

## B17 — recovery preparation and production migration

B17-R3 verified rollback archives reconstructed from the installed November build, not the distinct October GitHub package: 11 dnsdist and 13 Quiche payload entries, 100 old runtime files, configuration archive, independent SQLite integrity check and matching inventory of 228 packages. Both rollback package copies were exported and verified. Backups and private configuration remain private.

The subsequent DEV rollback rehearsal (R4–R6) did not reach a successful package transaction. It encountered isolation and package-catalog/dependency prerequisites. The operator chose to discontinue additional rehearsals and proceed with the explicitly authorized production installation, retaining the validated rollback artifacts. **A completed rollback reinstall or database restore is not claimed.** Do not blindly restore the pkg database.

The production installer authenticated the two RC1 archives and two rollback archives, confirmed the old runtime dependencies, and passed pre-install DNS UDP/TCP probes. It stopped dnsdist, installed Quiche followed by dnsdist, verified package payloads, dependencies, the dynamic loader, package identities, unchanged other-package inventory and active configuration, and then started the service. Listener and UDP/TCP probes passed. Rollback was not needed. DEV was not accessed.

## B18 — operational validation

| Check | Result |
| --- | --- |
| Installed versions, binary/library identities | PASS |
| Persistent configuration and process postcheck | PASS |
| Listener-set comparison with migration checkpoint | PASS |
| Plain DNS probes | 8 PASS, 2 REFUSED (RCODE 5) |
| Router-local LAN/VLAN and loopback IPv4/IPv6 probes | PASS |
| Windows client default-transport and TCP probes | PASS |
| Additional IPv6 listener records | 6 unclassified due to truncated output; not validated |
| Encrypted DNS listeners on selected standard ports | Not listening; live tests not performed |
| Full LAN/VLAN regression, external WAN access, load/endurance | Not validated |

The two REFUSED responses occurred in router-local probes of a WAN listener. They are DNS responses, not evidence of an unavailable process. They do not prove the intended ACL behavior or external exposure policy.

B18 was read-only operational diagnostics: no package transaction, restart or configuration change. The core result passed; its scope must not be extended to all protocols or all network segments.

## Current operating decision and next-version plan

Keep the existing production plain-DNS configuration and the full 2.1.4 binary. Do not activate DoT, DoQ, DoH2 or DoH3 merely to exercise compiled features. The six encrypted protocol cases already passed on DEV in B15. The existing HTTPS service and recursion policy remain unchanged.

For the next upstream version, prefer evaluating a smaller **Quiche-free profile** if DoQ/DoH3 are still unnecessary. DNSdist 2.1.4's Meson options support explicitly disabling `dns-over-quic`, `dns-over-http3` and `quiche`. The current FreeBSD port also declares `libquiche.so:net/quiche` unconditionally, so the selected build profile must remove that dependency and verify both package metadata and ELF/runtime linkage. DoT and DoH2 may remain available; their transport does not require Quiche. Retain the existing full build as the validated reference rather than rebuilding it now. Do not maintain a second active build profile unless there is a concrete requirement. Any future removal of the installed Quiche package requires a reverse-dependency check and a validated replacement dnsdist binary.

- [Upstream Meson options for dnsdist 2.1.4](https://github.com/PowerDNS/pdns/blob/dnsdist-2.1.4/pdns/dnsdistdist/meson_options.txt)
- [Recorded FreeBSD port Makefile](https://github.com/freebsd/freebsd-ports/blob/85430c0b270b7246bc1e37020c64cac5a8273614/dns/dnsdist/Makefile)

The future profile is a design decision, not a compiled or tested artifact. No stable release promotion was performed by this documentation update.

## Evidence boundary

The local validation reviewed the supplied B16-R2, B17-R3, B17 migration and B18 evidence archives, their CRCs, matching separate reports, and available structured results. The migration and B18 evidence archives contain only the runner reports. The recorded outcomes are not independent re-execution on the appliance. Raw network details, configuration, keys, private backup files and native logs are deliberately not published.
