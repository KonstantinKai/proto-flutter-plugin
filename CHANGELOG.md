# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1] - 2026-12-02

### Fixed

- Fixed a crash when running `flutter` or `dart` with no arguments ([#7](https://github.com/KonstantinKai/proto-flutter-plugin/pull/7)).
- `flutter channel` and `flutter channel --all` now list channels instead of being blocked; switching is still rejected, including when the channel name comes after other flags or global options come first (`flutter -v channel beta`).

## [0.4.0] - 2026-08-26

### Breaking

- Requires proto >= 0.56.0. Older versions do not send the `working_dir` context field the plugin now expects.

### Fixed

- Fixed the `missing field tool_dir` error on recent proto releases, which removed the deprecated `tool_dir` field from the unresolved plugin context.

### Changed

- Updated to `proto_pdk` 0.35: `ToolContext` -> `PluginContext`, tool config schema moved from `RegisterToolOutput.config_schema` to the `define_tool_config` function, and checksums are now typed via `Checksum`.
- Replaced semver comparisons with proto's own `Version` type.
- Pinned `schematic` to 0.20 to keep a single `schematic_types` version in the dependency tree.

## [0.3.1] - 2026-05-04

### Fixed

- Point `dart` executable directly at `flutter/bin/cache/dart-sdk/bin/dart` instead of the Flutter wrapper script. The wrapper triggers `flutter_tools` snapshot rebuilds, `pub upgrade`, and a git revision check on every invocation, making standalone Dart commands (e.g. `dart compile`) slow or fragile in proto-managed environments ([#4](https://github.com/KonstantinKai/proto-flutter-plugin/pull/4)).

## [0.3.0] - 2026-03-09

### Added

- Detect Flutter version from `.fvmrc` file ([FVM](https://fvm.app/) support).

## [0.2.2] - 2026-02-26

### Fixed

- Fixed typos in error messages ("Plase" → "Please", "manualy" → "manually").

### Changed

- Cached distribution metadata to avoid redundant network requests during install.
- Added comments for version threshold constants.
- Enhanced README with usage examples, version detection, supported platforms table, and proto version requirement.
- Added GitHub Actions release workflow.
- Removed redundant `build-wasm.sh` script.

## [0.2.1] - 2026-01-01

### Fixed

- Fixed Linux download URL: use `.tar.xz` extension instead of `.zip`.

## [0.2.0] - 2025-03-04

### Added

- Filter available versions by platform and architecture compatibility.
- Support legacy versions with `v` prefix (< 1.17.0) on compatible platforms.
- Show descriptive error when installing an unsupported version for the current OS/arch.
- Platform validation tests (macOS ARM64, Linux non-x64, Windows non-x64, unknown OS).
- Version range and alias resolution tests.
- Download URL generation tests for all supported platforms.

## [0.1.0] - 2025-03-03

### Added

- Initial release.

[Unreleased]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.4.1...HEAD
[0.4.1]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/KonstantinKai/proto-flutter-plugin/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/KonstantinKai/proto-flutter-plugin/releases/tag/v0.1.0
