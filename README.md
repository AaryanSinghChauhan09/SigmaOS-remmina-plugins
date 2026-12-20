# SigmaOS-remmina-plugins

Plugin registry for SigmaOS remote-desktop integrations — name-keyed plugins behind a trait object with fail-fast duplicate/missing handling.

- **Category:** Networking
- **Engine:** remote_desktop
- **Language:** Rust

## Usage

```sh
sigmaos-remmina-plugins <command>
```

Registry core for RDP/VNC/SSH plugin modules used by the SigmaOS remote-access stack.

## Build & Test

```sh
cargo build
cargo test
```

Tests follow AAA pattern (`tests/integration_test.rs`).

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
