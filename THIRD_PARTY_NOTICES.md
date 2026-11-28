# Third-party notices

MSI Mode Manager is distributed under the MIT license.

## Direct dependencies

| Crate | License | Purpose |
|---|---|---|
| `eframe` | MIT OR Apache-2.0 | Native application framework |
| `egui` | MIT OR Apache-2.0 | Immediate-mode UI |
| `egui_extras` | MIT OR Apache-2.0 | Table layout |
| `image` | MIT OR Apache-2.0 | Embedded window icon decoding |
| `windows-sys` | MIT OR Apache-2.0 | Win32 API bindings |
| `winreg` | MIT | Registry access |
| `serde` | MIT OR Apache-2.0 | Serialization |
| `serde_json` | MIT OR Apache-2.0 | Backup manifest format |
| `thiserror` | MIT OR Apache-2.0 | Typed errors |
| `winres` | MIT | Windows icon/version resource (build only) |

## Notable transitive dependencies

`eframe`'s clipboard integration pulls in `arboard` (MIT OR Apache-2.0),
`clipboard-win` (BSL-1.0), and `error-code` (BSL-1.0). Accessibility uses
`accesskit_windows` (MIT OR Apache-2.0). The complete dependency graph and
licenses are available with `cargo tree` and `cargo metadata`; the repository's
`cargo deny` configuration enforces an allowlist.

The application embeds no third-party fonts. It loads Segoe UI, Consolas, and
Segoe Fluent Icons from the local Windows installation at runtime and uses
Windows' system font fallback for other scripts. The app icon is original
artwork created for this project.

The original **MSI Utility v3** is referenced as prior art and inspiration. No source code, binary, or artwork from that application is included.

Full license texts are available from the upstream crates and their repositories. If you redistribute a built binary, include this file and the MIT license.
