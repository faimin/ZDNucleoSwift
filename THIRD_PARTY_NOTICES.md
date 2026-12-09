# Third-party notices

The handwritten bridge in this repository is MIT licensed (see LICENSE).
The compiled XCFramework also contains upstream Rust libraries under their own licenses.

| Direct dependency | Version | License | Source |
| --- | --- | --- | --- |
| nucleo | 0.5.0 | MPL-2.0 | https://crates.io/crates/nucleo/0.5.0 |
| nucleo-matcher | 0.3.1 | MPL-2.0 | https://crates.io/crates/nucleo-matcher/0.3.1 |
| boltffi | 0.32.1 | MIT | https://github.com/boltffi/boltffi |
| unicode-segmentation | 1.12.0 | MIT OR Apache-2.0 | https://crates.io/crates/unicode-segmentation/1.12.0 |

Nucleo and nucleo-matcher are distributed unmodified as Cargo dependencies.
Their MPL-covered source is available from the exact versioned crate downloads above and
https://github.com/helix-editor/nucleo. The MPL text is included in Licenses/MPL-2.0.txt.
The MIT license on the bridge does not replace the upstream MPL license.
The unicode-segmentation MIT and Apache-2.0 license texts are also included in Licenses/.
`Licenses/BoltFFI-MIT.txt` is copied from BoltFFI revision
`35781dcea9d40ff2d6e3e6de92ac40dbbe5b9c10`, the revision recorded by boltffi 0.32.1.

Cargo.lock records the complete dependency graph, including transitive dependencies.
Their original license files are included in the corresponding crates distributed through
crates.io. When redistributing a binary, retain this notice and the applicable upstream
license notices; Cargo can materialize the exact source graph using:

```sh
cargo vendor --manifest-path rust/Cargo.toml --locked vendor
```

No upstream nucleo source files are copied into or modified by the bridge.
