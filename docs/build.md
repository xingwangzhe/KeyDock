# Build & test

[Home](../README.md) / [User guide](guide.md) / Build

Install Rust stable (edition 2024), [nsh 0.10.0](https://github.com/longbridge/nsh/releases/tag/v0.10.0) and [Yubico libfido2](https://github.com/Yubico/libfido2). Use the same architecture for the compiler and library.

| Host | Dependencies | Target |
| --- | --- | --- |
| Ubuntu 24.04+ | libgtk-4-dev, libwebkitgtk-6.0-dev, libfido2-dev | linux |
| macOS arm64 | Xcode tools, Homebrew libfido2. Export LIBRARY_PATH=$(brew --prefix)/lib | macos |
| Windows x64 | Visual Studio C++ tools, vcpkg install libfido2:x64-windows. Add the triplet lib directory to LIB and bin to PATH | windows |

Keep the dynamic library and its dependencies available at runtime. Platform packages are unsigned development builds. Check the [workflow](../.github/workflows/ci.yml) for exact runner setup and current build results.

```sh
cargo test --locked --manifest-path ext/keydock-native/Cargo.toml
nsh check
nsh test
nsh run
nsh package --target linux -o dist
```

Replace linux with the host target. The Rust tests enumerate authenticators and reject a nonexistent target. The headless UI test opens the window and presses refresh. Neither requires entering a PIN. Avoid publishing unfiltered test output.

## Design

App.tsx renders device cards and masked prompts. Dock serializes operations on a worker thread. The device module owns libfido2 handles and retains the selected open handle across prompts. Only credential labels and selection indices cross the UI boundary during account selection.

## Release checks

Before tagging, test cancellation, unplug during a prompt, duplicate account names and PIN changes on a **disposable** authenticator. CI cannot establish physical-device compatibility. The desktop workflow builds each native target and uploads archives. A version tag triggers publication after all three jobs succeed. Verify downloads with the published SHA256SUMS.

## Appearance

The TSX controls use nsh/base and a high-contrast adaptation of the [GPUI Kit Default theme](https://github.com/longbridge/gpui-kit/blob/main/crates/component/src/theme/default-theme.json). The palette in theme.ts follows system appearance. Tests check normal text at 7:1 and borders at 3:1. The app uses native desktop hosts, without linking the Rust GPUI Kit widget crate.
