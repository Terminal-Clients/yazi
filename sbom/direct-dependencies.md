# Direct dependencies

Generated for issue `INFOSEC-30776` (information-security request of 2026-12-04: usage description and
manifests for the fork). Transitive dependencies are not listed here - see the CycloneDX SBOM next to this
file.

- Commit: `22b8e90`
- Direct runtime dependencies: **584**
- All direct declarations (runtime, dev, build): **588**

- Counts are declarations: one package can be declared by several workspace crates and is counted once per declaration.

## Rust

| Package | Requirement | Kind | Declared in | Workspace |
|---|---|---|---|---|
| `anyhow` | `1.0.104` | runtime | `yazi-actor` | yes |
| `either` | `1.19.0` | runtime | `yazi-actor` | yes |
| `foldhash` | `0.2.0` | runtime | `yazi-actor` | yes |
| `futures` | `0.3.34` | runtime | `yazi-actor` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-actor` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-actor` | yes |
| `libc` | `0.2.191` | runtime | `yazi-actor` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-actor` | yes |
| `pastey` | `0.2.3` | runtime | `yazi-actor` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-actor` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-actor` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-actor` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-actor` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-core` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-parser` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-plugin` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-proxy` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-tui` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-watcher` | `26.9.1` | runtime | `yazi-actor` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-actor` |  |
| `ansi-to-tui` | `8.0.1` | runtime | `yazi-adapter` | yes |
| `anyhow` | `1.0.104` | runtime | `yazi-adapter` | yes |
| `base64` | `0.23.1` | runtime | `yazi-adapter` | yes |
| `image` | `0.25.10` | runtime | `yazi-adapter` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-adapter` | yes |
| `moxcms` | `0.9.2` | runtime | `yazi-adapter` |  |
| `palette` | `0.7.7` | runtime | `yazi-adapter` |  |
| `quantette` | `0.6.0` | runtime | `yazi-adapter` |  |
| `ratatui-core` | `0.1.2` | runtime | `yazi-adapter` | yes |
| `strum` | `0.28.0` | runtime | `yazi-adapter` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-adapter` | yes |
| `yazi-config` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-ffi` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-adapter` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-adapter` |  |
| `ansi-to-tui` | `8.0.1` | runtime | `yazi-binding` | yes |
| `anyhow` | `1.0.104` | runtime | `yazi-binding` | yes |
| `arc-swap` | `1.9.5` | runtime | `yazi-binding` | yes |
| `chrono` | `0.4.45` | runtime | `yazi-binding` | yes |
| `form_urlencoded` | `1.2.3` | runtime | `yazi-binding` | yes |
| `futures` | `0.3.34` | runtime | `yazi-binding` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-binding` | yes |
| `http-body-util` | `0.1.5` | runtime | `yazi-binding` |  |
| `hyper` | `1.12.0` | runtime | `yazi-binding` |  |
| `hyper-util` | `0.1.21` | runtime | `yazi-binding` |  |
| `image` | `0.25.10` | runtime | `yazi-binding` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-binding` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-binding` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-binding` | yes |
| `percent-encoding` | `2.3.2` | runtime | `yazi-binding` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-binding` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-binding` | yes |
| `reqwest` | `0.13.5` | runtime | `yazi-binding` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-binding` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-binding` | yes |
| `serde` | `1.0.229` | runtime | `yazi-binding` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-binding` | yes |
| `strum` | `0.28.0` | runtime | `yazi-binding` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-binding` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-binding` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-binding` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-binding` | yes |
| `unicode-width` | `0.2.3` | runtime | `yazi-binding` | yes |
| `windows-sys` | `0.61.2` | runtime | `yazi-binding` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-binding` |  |
| `yazi-ffi` | `26.9.1` | runtime | `yazi-binding` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-binding` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-binding` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-binding` |  |
| `clap` | `4.6.9` | runtime | `yazi-boot` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-boot` | yes |
| `yazi-fs` | `26.9.1` | runtime | `yazi-boot` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-boot` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-boot` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-boot` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-build` | yes |
| `yazi-macro` | `26.9.1` | runtime | `yazi-build` |  |
| `anyhow` | `1.0.104` | build | `yazi-build` | yes |
| `yazi-tty` | `26.9.1` | build | `yazi-build` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-cli` | yes |
| `clap` | `4.6.9` | runtime | `yazi-cli` | yes |
| `clap_complete` | `4.6.12` | runtime | `yazi-cli` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-cli` | yes |
| `regex` | `1.13.2` | runtime | `yazi-cli` | yes |
| `serde` | `1.0.229` | runtime | `yazi-cli` | yes |
| `serde_json` | `1.0.154` | runtime | `yazi-cli` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-cli` | yes |
| `toml` | `1.2.2` | runtime | `yazi-cli` | yes |
| `twox-hash` | `2.1.5` | runtime | `yazi-cli` | yes |
| `yazi-adapter` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-headless` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-cli` |  |
| `yazi-version` | `26.9.1` | runtime | `yazi-cli` |  |
| `proc-macro2` | `1` | runtime | `yazi-codegen` |  |
| `quote` | `1.0.47` | runtime | `yazi-codegen` |  |
| `syn` | `3.0.10` | runtime | `yazi-codegen` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-config` | yes |
| `arc-swap` | `1.9.5` | runtime | `yazi-config` | yes |
| `bitflags` | `2.13.2` | runtime | `yazi-config` | yes |
| `globset` | `0.4.21` | runtime | `yazi-config` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-config` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-config` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-config` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-config` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-config` | yes |
| `regex` | `1.13.2` | runtime | `yazi-config` | yes |
| `serde` | `1.0.229` | runtime | `yazi-config` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-config` | yes |
| `strum` | `0.28.0` | runtime | `yazi-config` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-config` | yes |
| `toml` | `1.2.2` | runtime | `yazi-config` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-config` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-config` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-core` | yes |
| `dyn-clone` | `1.0.20` | runtime | `yazi-core` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-core` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-core` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-core` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-core` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-core` | yes |
| `serde` | `1.0.229` | runtime | `yazi-core` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-core` | yes |
| `strum` | `0.28.0` | runtime | `yazi-core` | yes |
| `syntect` | `5.3.0` | runtime | `yazi-core` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-core` | yes |
| `unicode-width` | `0.2.3` | runtime | `yazi-core` | yes |
| `yazi-adapter` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-binding` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-prebuilt` | `0.1.0` | runtime | `yazi-core` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-tui` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-watcher` | `26.9.1` | runtime | `yazi-core` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-core` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-dds` | yes |
| `foldhash` | `0.2.0` | runtime | `yazi-dds` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-dds` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-dds` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-dds` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-dds` | yes |
| `pastey` | `0.2.3` | runtime | `yazi-dds` | yes |
| `serde` | `1.0.229` | runtime | `yazi-dds` | yes |
| `serde_json` | `1.0.154` | runtime | `yazi-dds` | yes |
| `strum` | `0.28.0` | runtime | `yazi-dds` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-dds` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-dds` | yes |
| `uds_windows` | `1.2.1` | runtime | `yazi-dds` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-dds` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-dds` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-dds` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-dds` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-dds` |  |
| `yazi-version` | `26.9.1` | runtime | `yazi-dds` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-emulator` | yes |
| `arc-swap` | `1.9.5` | runtime | `yazi-emulator` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-emulator` | yes |
| `yazi-macro` | `26.9.1` | runtime | `yazi-emulator` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-emulator` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-emulator` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-emulator` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-emulator` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-ffi` | yes |
| `chrono` | `0.4.45` | runtime | `yazi-ffi` | yes |
| `data-encoding` | `2.11.1` | runtime | `yazi-ffi` | yes |
| `libc` | `0.2.191` | runtime | `yazi-ffi` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-ffi` | yes |
| `objc2` | `0.6.5` | runtime | `yazi-ffi` | yes |
| `objc2-core-foundation` | `0.3.2` | runtime | `yazi-ffi` | yes |
| `objc2-foundation` | `0.3.2` | runtime | `yazi-ffi` | yes |
| `rand` | `0.10.4` | runtime | `yazi-ffi` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-ffi` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-ffi` | yes |
| `serde` | `1.0.229` | runtime | `yazi-ffi` | yes |
| `strum` | `0.28.0` | runtime | `yazi-ffi` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-ffi` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-ffi` | yes |
| `windows` | `0.62.2` | runtime | `yazi-ffi` |  |
| `windows-sys` | `0.61.2` | runtime | `yazi-ffi` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-ffi` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-ffi` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-fm` | yes |
| `clap` | `4.6.9` | runtime | `yazi-fm` | yes |
| `clap_complete` | `4.6.12` | runtime | `yazi-fm` | yes |
| `log` | `0.4.35` | runtime | `yazi-fm` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-fm` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-fm` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-fm` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-fm` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-fm` | yes |
| `signal-hook-tokio` | `0.4.0` | runtime | `yazi-fm` |  |
| `tikv-jemallocator` | `0.7.0` | runtime | `yazi-fm` |  |
| `tokio` | `1.54.1` | runtime | `yazi-fm` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-fm` | yes |
| `tracing` | `0.1.44` | runtime | `yazi-fm` | yes |
| `tracing-appender` | `0.2.5` | runtime | `yazi-fm` |  |
| `tracing-subscriber` | `0.3.23` | runtime | `yazi-fm` |  |
| `yazi-actor` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-adapter` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-binding` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-core` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-ffi` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-headless` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-plugin` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-proxy` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-tui` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-version` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-watcher` | `26.9.1` | runtime | `yazi-fm` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-fm` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-fs` | yes |
| `arc-swap` | `1.9.5` | runtime | `yazi-fs` | yes |
| `bitflags` | `2.13.2` | runtime | `yazi-fs` | yes |
| `chrono` | `0.4.45` | runtime | `yazi-fs` | yes |
| `data-encoding` | `2.11.1` | runtime | `yazi-fs` | yes |
| `dirs` | `7.0.0` | runtime | `yazi-fs` | yes |
| `dispatch2` | `0.3.1` | runtime | `yazi-fs` | yes |
| `ds_parser` | `0.4.0` | runtime | `yazi-fs` |  |
| `either` | `1.19.0` | runtime | `yazi-fs` | yes |
| `foldhash` | `0.2.0` | runtime | `yazi-fs` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-fs` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-fs` | yes |
| `libc` | `0.2.191` | runtime | `yazi-fs` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-fs` | yes |
| `objc2-core-foundation` | `0.3.2` | runtime | `yazi-fs` | yes |
| `objc2-disk-arbitration` | `0.3.2` | runtime | `yazi-fs` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-fs` | yes |
| `percent-encoding` | `2.3.2` | runtime | `yazi-fs` | yes |
| `rand` | `0.10.4` | runtime | `yazi-fs` | yes |
| `regex` | `1.13.2` | runtime | `yazi-fs` | yes |
| `regex-syntax` | `0.8.12` | runtime | `yazi-fs` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-fs` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-fs` | yes |
| `serde` | `1.0.229` | runtime | `yazi-fs` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-fs` | yes |
| `strum` | `0.28.0` | runtime | `yazi-fs` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-fs` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-fs` | yes |
| `trash` | `5.4.0` | runtime | `yazi-fs` |  |
| `unicode-normalization` | `0.1.26` | runtime | `yazi-fs` | yes |
| `windows` | `0.62.2` | runtime | `yazi-fs` |  |
| `windows-core` | `0.62.2` | runtime | `yazi-fs` |  |
| `windows-sys` | `0.61.2` | runtime | `yazi-fs` |  |
| `yazi-binding` | `26.9.1` | runtime | `yazi-fs` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-fs` |  |
| `yazi-ffi` | `26.9.1` | runtime | `yazi-fs` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-fs` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-fs` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-fs` |  |
| `cfg_aliases` | `0.2.2` | build | `yazi-fs` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-headless` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-headless` | yes |
| `yazi-boot` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-plugin` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-headless` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-headless` |  |
| `inventory` | `0.3.25` | runtime | `yazi-macro` | yes |
| `anyhow` | `1.0.104` | runtime | `yazi-parser` | yes |
| `bitflags` | `2.13.2` | runtime | `yazi-parser` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-parser` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-parser` | yes |
| `pastey` | `0.2.3` | runtime | `yazi-parser` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-parser` | yes |
| `serde` | `1.0.229` | runtime | `yazi-parser` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-parser` | yes |
| `strum` | `0.28.0` | runtime | `yazi-parser` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-parser` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-core` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-parser` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-parser` |  |
| `ansi-to-tui` | `8.0.1` | runtime | `yazi-plugin` | yes |
| `anyhow` | `1.0.104` | runtime | `yazi-plugin` | yes |
| `base64` | `0.23.1` | runtime | `yazi-plugin` | yes |
| `futures` | `0.3.34` | runtime | `yazi-plugin` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-plugin` | yes |
| `libc` | `0.2.191` | runtime | `yazi-plugin` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-plugin` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-plugin` | yes |
| `percent-encoding` | `2.3.2` | runtime | `yazi-plugin` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-plugin` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-plugin` | yes |
| `reqwest` | `0.13.5` | runtime | `yazi-plugin` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-plugin` | yes |
| `serde_json` | `1.0.154` | runtime | `yazi-plugin` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-plugin` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-plugin` | yes |
| `twox-hash` | `2.1.5` | runtime | `yazi-plugin` | yes |
| `unicode-width` | `0.2.3` | runtime | `yazi-plugin` | yes |
| `yazi-adapter` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-binding` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-boot` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-core` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-proxy` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-plugin` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-plugin` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-proxy` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-proxy` | yes |
| `yazi-config` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-core` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-scheduler` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-proxy` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-proxy` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-runner` | yes |
| `futures` | `0.3.34` | runtime | `yazi-runner` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-runner` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-runner` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-runner` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-runner` | yes |
| `scopeguard` | `1.2.0` | runtime | `yazi-runner` | yes |
| `strum` | `0.28.0` | runtime | `yazi-runner` | yes |
| `syntect` | `5.3.0` | runtime | `yazi-runner` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-runner` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-runner` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-runner` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-runner` |  |
| `yazi-version` | `26.9.1` | runtime | `yazi-runner` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-scheduler` | yes |
| `async-priority-channel` | `0.2.0` | runtime | `yazi-scheduler` |  |
| `foldhash` | `0.2.0` | runtime | `yazi-scheduler` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-scheduler` | yes |
| `lru` | `0.19.1` | runtime | `yazi-scheduler` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-scheduler` | yes |
| `ordered-float` | `5.5.1` | runtime | `yazi-scheduler` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-scheduler` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-scheduler` | yes |
| `serde` | `1.0.229` | runtime | `yazi-scheduler` | yes |
| `strum` | `0.28.0` | runtime | `yazi-scheduler` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-scheduler` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-scheduler` |  |
| `bitflags` | `2.13.2` | runtime | `yazi-sftp` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-sftp` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-sftp` | yes |
| `pin-project` | `1.2.0` | runtime | `yazi-sftp` | yes |
| `russh` | `0.65.4` | runtime | `yazi-sftp` | yes |
| `serde` | `1.0.229` | runtime | `yazi-sftp` | yes |
| `strum` | `0.28.0` | runtime | `yazi-sftp` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-sftp` | yes |
| `typed-path` | `0.13.0` | runtime | `yazi-sftp` | yes |
| `anyhow` | `1.0.104` | runtime | `yazi-shared` | yes |
| `clap` | `4.6.9` | runtime | `yazi-shared` | yes |
| `dyn-clone` | `1.0.20` | runtime | `yazi-shared` | yes |
| `foldhash` | `0.2.0` | runtime | `yazi-shared` | yes |
| `futures` | `0.3.34` | runtime | `yazi-shared` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-shared` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-shared` | yes |
| `memchr` | `2.8.3` | runtime | `yazi-shared` |  |
| `mlua` | `0.12.2` | runtime | `yazi-shared` | yes |
| `ordered-float` | `5.5.1` | runtime | `yazi-shared` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-shared` | yes |
| `pastey` | `0.2.3` | runtime | `yazi-shared` | yes |
| `percent-encoding` | `2.3.2` | runtime | `yazi-shared` | yes |
| `pin-project` | `1.2.0` | runtime | `yazi-shared` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-shared` | yes |
| `serde` | `1.0.229` | runtime | `yazi-shared` | yes |
| `serde_with` | `3.25.0` | runtime | `yazi-shared` | yes |
| `strum` | `0.28.0` | runtime | `yazi-shared` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-shared` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-shared` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-shared` | yes |
| `typed-path` | `0.13.0` | runtime | `yazi-shared` | yes |
| `windows-sys` | `0.61.2` | runtime | `yazi-shared` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-shared` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-shared` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-shared` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-shared` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-shim` | yes |
| `arc-swap` | `1.9.5` | runtime | `yazi-shim` | yes |
| `clap` | `4.6.9` | runtime | `yazi-shim` | yes |
| `clap_complete` | `4.6.12` | runtime | `yazi-shim` | yes |
| `compact_str` | `0.10.0` | runtime | `yazi-shim` | yes |
| `fdlimit` | `0.3.0` | runtime | `yazi-shim` |  |
| `hashbrown` | `0.17.2` | runtime | `yazi-shim` | yes |
| `indexmap` | `2.14.2` | runtime | `yazi-shim` | yes |
| `memchr` | `2.8.3` | runtime | `yazi-shim` |  |
| `mlua` | `0.12.2` | runtime | `yazi-shim` | yes |
| `percent-encoding` | `2.3.2` | runtime | `yazi-shim` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-shim` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-shim` | yes |
| `rustls` | `0.23.46` | runtime | `yazi-shim` | yes |
| `serde` | `1.0.229` | runtime | `yazi-shim` | yes |
| `strum` | `0.28.0` | runtime | `yazi-shim` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-shim` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-shim` | yes |
| `toml` | `1.2.2` | runtime | `yazi-shim` | yes |
| `tracing-core` | `0.1.36` | runtime | `yazi-shim` | yes |
| `twox-hash` | `2.1.5` | runtime | `yazi-shim` | yes |
| `typed-path` | `0.13.0` | runtime | `yazi-shim` | yes |
| `uds_windows` | `1.2.1` | runtime | `yazi-shim` |  |
| `unicode-segmentation` | `1.13.3` | runtime | `yazi-shim` |  |
| `unicode-width` | `0.2.3` | runtime | `yazi-shim` | yes |
| `uzers` | `0.12.2` | runtime | `yazi-shim` | yes |
| `windows-sys` | `0.61.2` | runtime | `yazi-shim` |  |
| `yazi-codegen` | `26.9.1` | runtime | `yazi-shim` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-shim` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-term` | yes |
| `base64` | `0.23.1` | runtime | `yazi-term` | yes |
| `bitflags` | `2.13.2` | runtime | `yazi-term` | yes |
| `futures` | `0.3.34` | runtime | `yazi-term` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-term` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-term` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-term` | yes |
| `serde` | `1.0.229` | runtime | `yazi-term` | yes |
| `signal-hook` | `0.4.6` | runtime | `yazi-term` |  |
| `strum` | `0.28.0` | runtime | `yazi-term` | yes |
| `thiserror` | `2.0.21` | runtime | `yazi-term` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-term` | yes |
| `windows-sys` | `0.61.2` | runtime | `yazi-term` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-term` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-term` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-term` |  |
| `base64` | `0.23.1` | runtime | `yazi-tty` | yes |
| `bitflags` | `2.13.2` | runtime | `yazi-tty` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-tty` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-tty` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-tty` | yes |
| `rustix` | `1.1.6` | runtime | `yazi-tty` | yes |
| `windows-sys` | `0.61.2` | runtime | `yazi-tty` |  |
| `yazi-ffi` | `26.9.1` | runtime | `yazi-tty` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-tty` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-tty` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-tui` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-tui` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-tui` | yes |
| `yazi-config` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-emulator` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-tui` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-tui` |  |
| `vergen-gitcl` | `10.0.4` | build | `yazi-version` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-vfs` | yes |
| `chrono` | `0.4.45` | runtime | `yazi-vfs` | yes |
| `deadpool` | `0.13.1` | runtime | `yazi-vfs` |  |
| `either` | `1.19.0` | runtime | `yazi-vfs` | yes |
| `foldhash` | `0.2.0` | runtime | `yazi-vfs` | yes |
| `futures` | `0.3.34` | runtime | `yazi-vfs` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-vfs` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-vfs` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-vfs` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-vfs` | yes |
| `pin-project` | `1.2.0` | runtime | `yazi-vfs` | yes |
| `russh` | `0.65.4` | runtime | `yazi-vfs` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-vfs` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-vfs` | yes |
| `typed-path` | `0.13.0` | runtime | `yazi-vfs` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-config` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-runner` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-sftp` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-vfs` |  |
| `yazi-widgets` | `26.9.1` | runtime | `yazi-vfs` |  |
| `foldhash` | `0.2.0` | runtime | `yazi-watcher` | yes |
| `futures` | `0.3.34` | runtime | `yazi-watcher` | yes |
| `hashbrown` | `0.17.2` | runtime | `yazi-watcher` | yes |
| `notify` | `9.0.0` | runtime | `yazi-watcher` |  |
| `parking_lot` | `0.13.0` | runtime | `yazi-watcher` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-watcher` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-watcher` | yes |
| `tokio-util` | `0.7.20` | runtime | `yazi-watcher` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-dds` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-fs` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-watcher` |  |
| `yazi-vfs` | `26.9.1` | runtime | `yazi-watcher` |  |
| `anyhow` | `1.0.104` | runtime | `yazi-widgets` | yes |
| `clipboard-win` | `5.4.3` | runtime | `yazi-widgets` |  |
| `dyn-clone` | `1.0.20` | runtime | `yazi-widgets` | yes |
| `futures` | `0.3.34` | runtime | `yazi-widgets` | yes |
| `inventory` | `0.3.25` | runtime | `yazi-widgets` | yes |
| `mlua` | `0.12.2` | runtime | `yazi-widgets` | yes |
| `parking_lot` | `0.13.0` | runtime | `yazi-widgets` | yes |
| `ratatui-core` | `0.1.2` | runtime | `yazi-widgets` | yes |
| `ratatui-widgets` | `0.3.2` | runtime | `yazi-widgets` | yes |
| `serde` | `1.0.229` | runtime | `yazi-widgets` | yes |
| `strum` | `0.28.0` | runtime | `yazi-widgets` | yes |
| `tokio` | `1.54.1` | runtime | `yazi-widgets` | yes |
| `tokio-stream` | `0.1.19` | runtime | `yazi-widgets` | yes |
| `unicode-width` | `0.2.3` | runtime | `yazi-widgets` | yes |
| `yazi-binding` | `26.9.1` | runtime | `yazi-widgets` |  |
| `yazi-macro` | `26.9.1` | runtime | `yazi-widgets` |  |
| `yazi-shared` | `26.9.1` | runtime | `yazi-widgets` |  |
| `yazi-shim` | `26.9.1` | runtime | `yazi-widgets` |  |
| `yazi-term` | `26.9.1` | runtime | `yazi-widgets` |  |
| `yazi-tty` | `26.9.1` | runtime | `yazi-widgets` |  |

## npm

_none_
