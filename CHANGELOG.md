## 0.4.1

#### Fixes

- Fixed a crash when running `flutter` or `dart` with no arguments. ([#7](https://github.com/KonstantinKai/proto-flutter-plugin/pull/7))
- `flutter channel` and `flutter channel --all` now list channels instead of being blocked; switching is still rejected, including when the channel name comes after other flags or global options come first (`flutter -v channel beta`).

#### Thanks

- [@amxfonseca](https://github.com/amxfonseca) for reporting the crash ([#6](https://github.com/KonstantinKai/proto-flutter-plugin/issues/6)) and fixing it ([#7](https://github.com/KonstantinKai/proto-flutter-plugin/pull/7)).

## 0.4.0

#### Breaking

- Requires proto >= 0.56.0. Older versions do not send the `working_dir` context field the plugin now expects.

#### Fixes

- Fixed the `missing field tool_dir` error on recent proto releases, which removed the deprecated `tool_dir` field from the unresolved plugin context.

#### Improvements

- Updated to `proto_pdk` 0.35: `ToolContext` -> `PluginContext`, tool config schema moved from `RegisterToolOutput.config_schema` to the `define_tool_config` function, and checksums are now typed via `Checksum`.
- Replaced semver comparisons with proto's own `Version` type.
- Pinned `schematic` to 0.20 to keep a single `schematic_types` version in the dependency tree.

## 0.3.1

#### Fixes

- Point `dart` executable directly at `flutter/bin/cache/dart-sdk/bin/dart` instead of the Flutter wrapper script. The wrapper triggers `flutter_tools` snapshot rebuilds, `pub upgrade`, and a git revision check on every invocation, making standalone Dart commands (e.g. `dart compile`) slow or fragile in proto-managed environments. ([#4](https://github.com/KonstantinKai/proto-flutter-plugin/pull/4))

## 0.3.0

#### Features

- Detect Flutter version from `.fvmrc` file ([FVM](https://fvm.app/) support)

## 0.2.2

#### Fixes

- Fixed typos in error messages ("Plase" → "Please", "manualy" → "manually")

#### Improvements

- Cached distribution metadata to avoid redundant network requests during install
- Added comments for version threshold constants
- Enhanced README with usage examples, version detection, supported platforms table, and proto version requirement
- Added GitHub Actions release workflow
- Removed redundant `build-wasm.sh` script

## 0.2.1

#### Fixes

- Fixed Linux download URL: use `.tar.xz` extension instead of `.zip`

## 0.2.0

#### Features

- Filter available versions by platform and architecture compatibility
- Support legacy versions with `v` prefix (< 1.17.0) on compatible platforms
- Show descriptive error when installing an unsupported version for the current OS/arch

#### Tests

- Added platform validation tests (macOS ARM64, Linux non-x64, Windows non-x64, unknown OS)
- Added version range and alias resolution tests
- Added download URL generation tests for all supported platforms

## 0.1.0

- Initial release
