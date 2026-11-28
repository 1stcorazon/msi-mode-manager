# Third-party notices

MSI Mode Manager is distributed under the MIT license. It uses the following direct dependencies. Transitive dependencies are resolved by Cargo and can be listed with `cargo tree` or `cargo metadata`.

| Crate | License | Purpose |
|---|---|---|
| `eframe` | MIT OR Apache-2.0 | Native application framework |
| `egui` | MIT OR Apache-2.0 | Immediate-mode UI |
| `egui_extras` | MIT OR Apache-2.0 | Table layout |
| `image` | MIT OR Apache-2.0 | Embedded window icon decoding |
| `arboard` | MIT OR Apache-2.0 | System clipboard integration |
| `clipboard-win` | BSL-1.0 | Windows clipboard backend (transitive) |
| `error-code` | BSL-1.0 | Clipboard error type (transitive) |
| `windows-sys` | MIT OR Apache-2.0 | Win32 API bindings |
| `winreg` | MIT | Registry access |
| `serde` | MIT OR Apache-2.0 | Serialization |
| `serde_json` | MIT OR Apache-2.0 | Backup manifest format |
| `thiserror` | MIT OR Apache-2.0 | Typed errors |
| `winres` | MIT | Windows icon/version resource (build only) |

The application embeds no third-party fonts. It loads Segoe UI/Consolas from the local Windows installation at runtime. The app icon is original artwork created for this project.

The original **MSI Utility v3** is referenced as prior art and inspiration. No source code, binary, or artwork from that application is included.

Full license texts are available from the upstream crates and their repositories. If you redistribute a built binary, include this file and the MIT license.
