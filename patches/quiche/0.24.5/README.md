# Cumulative source patch — Quiche 0.24.5 B13

Apply **only** `quiche-0.24.5-B13-cumulative.patch`, with its matching manifest, to the exact prepared baseline. The `G9-patch.diff` and its manifest are retained as historical evidence of the final warning cleanup; do not apply them again after the cumulative patch.

- Source baseline: the captured, patched FreeBSD port, based on upstream [Cloudflare/quiche 0.24.5](https://github.com/cloudflare/quiche/tree/0.24.5) and [BoringSSL e1d6cd95a](https://github.com/google/boringssl/tree/e1d6cd95a).
- Port reference: [FreeBSD ports net/quiche, 9c878207](https://github.com/freebsd/freebsd-ports/tree/9c878207a17b625280c64e85350e563e9a18cf48/net/quiche). The local recipe has additional adaptations.
- Original upstream licensing applies to the respective source portions. The Quiche copyright and license are reproduced in [COPYING-quiche](COPYING-quiche); Cargo crate license notices reside in the original checksum-pinned archives, with the added/replaced crate license files preserved by the cumulative patch. The patch is not a relicensing of third-party code.
- [Reproduction instructions](../../../build/quiche/0.24.5/BUILD.md) · [Validation record](../../../QUICHE-B13-VALIDATION.md).
