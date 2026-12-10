# dnsdist for OPNsense / FreeBSD 15

Unofficial dnsdist builds and compatibility packages for OPNsense / FreeBSD 15 amd64.

> **Not an official PowerDNS or OPNsense distribution.** Validate the target ABI, installed shared libraries and configuration before changing a production DNS service. Back up the previous package and configuration.

## Latest release — dnsdist 2.1.3

**[Download dnsdist 2.1.3 for OPNsense / FreeBSD 15 amd64](https://github.com/setsor/dnsdist-opnsense/releases/tag/v2.1.3-opnsense-freebsd15-amd64)**

The 2.1.3 package was compiled from upstream source on OPNsense / FreeBSD **15.1-RELEASE-p4 amd64** and installed and operationally validated on **2026-10-26**. Unlike the earlier 2.1.2 release, it is a **local source build**, not a repack of an existing FreeBSD executable.

| Item | dnsdist 2.1.3 |
| --- | --- |
| Package asset | `dnsdist-2.1.3-opnsense-freebsd15-amd64.pkg` |
| SHA256 | `44ff2addaa44dfbe094628e7a3c16eb75991b88f136b34834c29e4902dae11c2` |
| Platform tested | OPNsense / FreeBSD 15.1 amd64 |
| OpenSSL dynamic libraries | Base-system `libssl.so.35` and `libcrypto.so.35` |
| Enabled features | Lua 5.4, YAML, DNSCrypt, DoT, DoH, DoQ, DoH3, fstrm/DNSTAP, LMDB, RE2, GnuTLS, OpenSSL and others |
| Verified | Service startup, configuration check, UDP/TCP listeners, basic DNS resolution, dependency checks and unchanged configuration |

The release includes the package, `manifest.json` and `SHA256SUMS`. Verify the downloaded files before installation. The build includes encrypted-DNS protocol support, but comprehensive live testing of all encrypted frontends and sustained load **has not been performed**.

**Current documentation:**

- [Install, verify and roll back dnsdist 2.1.3](INSTALL.md)
- [Build and package provenance, OpenSSL fix and validation](BUILD-2.1.3.md)
- [Release notes](RELEASE-NOTES-2.1.3.md)

## November 2026 Poudriere rebuild and production migration

On **2026-11-18**, dnsdist **2.1.3** was rebuilt in an isolated FreeBSD 15.1 Poudriere environment and deployed on OPNsense, replacing the October local build without changing the upstream dnsdist version. The new package uses **LMDB0 0.9.36_1**, **Quiche 0.24.5_10**, **libnghttp2 1.71.0**, and FreeBSD base **OpenSSL ABI 35**.

The new local dnsdist package SHA256 is `76ae940d3cdb14c4fa135346bdd7b1753b3ce2df8281c5d8d2ecb6dbe7350249`. The package and related dependencies were installed through a temporary local pkg repository. Post-install checks confirmed configuration validity, library resolution, DNS over UDP/TCP and successful LAN/VLAN resolution. Management-console authentication and comprehensive encrypted protocol testing remain separate matters.

**[Read the Poudriere build, dependency migration, validation, and rollback record](POUDRIERE-MIGRATION-2026-11.md).**

**Important:** the existing GitHub release linked above still contains the **October** package (SHA256 `44ff2addaa44dfbe094628e7a3c16eb75991b88f136b34834c29e4902dae11c2`). The **November package is documented but has not been published as a new GitHub release asset**; do not substitute the November checksum for the October asset.

## December 2026 development checkpoint — Quiche 0.24.5 B13

On **2026-12-09**, the Quiche 0.24.5 development candidate completed the selected Rust test and release builds with **zero compiler warnings**, 983/983 Rust tests, six supplemental dependency probes and three HTTP/3 smoke tests. The release artifacts matched the prior G7B baseline byte-for-byte, and the cumulative patch was replayed against an independently prepared FreeBSD port with matching source and executable-mode ledgers.

**[Read the B13 validation record, cumulative source patch and build provenance](QUICHE-B13-VALIDATION.md).** This is a development checkpoint, not a new binary release. Integration with dnsdist 2.1.4 has since been validated on OPNsense 26.7.11 DEV (see the next checkpoint); the published dnsdist 2.1.3 release and production deployment are unchanged.

## December 2026 development checkpoint — dnsdist 2.1.4 / Quiche 0.24.5_11

On **2026-12-10**, dnsdist 2.1.4 and project Quiche 0.24.5_11 were validated and installed on OPNsense **26.7.11 / FreeBSD 15.1-RELEASE-p8 amd64** DEV. All eight DNS protocol cases passed (UDP, TCP, DoT, DoQ, DoH2 GET/POST and DoH3 GET/POST); all 99 runtime library hashes matched. DNSdist uses the official OPNsense OpenSSL ABI 17, with Providers enabled and ENGINE disabled. DNSTAP is disabled in this profile. DNSdist compiler/configure/stage QA warnings: zero. Quiche R4 includes compiler-family probe diagnostics; raw logs are not warning-free.

**[Read the B14/B15 validation, compatibility limits and build provenance](DNSDIST-B14-B15-VALIDATION.md).** See [build instructions](build/dnsdist/2.1.4/BUILD.md) and [package SHA-256 values](manifests/dnsdist/2.1.4/SHA256SUMS). This is a source/provenance checkpoint for a DEV-validated candidate; binary release assets are not yet published, and the production upgrade has not been performed. The prior 2.1.3 release remains available.

## Previous release — dnsdist 2.1.2

**[dnsdist 2.1.2 OPNsense compatibility repack](https://github.com/setsor/dnsdist-opnsense/releases/tag/v2.1.2-opnsense-freebsd15-amd64)**

The previous release retains the **original FreeBSD 2.1.2 binary** and changes only package metadata and lifecycle handling for the tested OPNsense environment, including its LMDB dependency mapping and disabled YAML-sample auto-copy/removal.

Package SHA256: `09955ca8409146b1f440365ec43c6434b4802a02d321ec9ec37f65172b6d20a2`.

Historical documentation:

- [Installation and rollback for 2.1.2](INSTALL-2.1.2.md)
- [2.1.2 repack modifications](REPACK.md)
- [2.1.2 source, port and build provenance](SOURCE-PROVENANCE.md)

## Release source and maintenance

- Upstream project: [PowerDNS/pdns](https://github.com/PowerDNS/pdns)
- dnsdist documentation: [dnsdist.org](https://dnsdist.org/)
- FreeBSD package origin: `dns/dnsdist`

The latest release assets are published, and the package SHA256 was verified against GitHub's asset digest.

Keep live `dnsdist.conf`, private network details, secrets and certificates out of GitHub.
