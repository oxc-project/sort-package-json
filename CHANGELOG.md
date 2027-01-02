# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.0](https://github.com/oxc-project/sort-package-json/compare/v1.0.0...v1.1.0) - 2027-01-02

### Added

- support custom indentation in SortOptions ([#206](https://github.com/oxc-project/sort-package-json/pull/206))

### Other

- note that npm's dependency order is not planned ([#207](https://github.com/oxc-project/sort-package-json/pull/207))
- *(benchmark)* replace CodSpeed with Seabed's Valgrind cycle estimates ([#200](https://github.com/oxc-project/sort-package-json/pull/200))
- *(benchmark)* count instructions with Seabed ([#199](https://github.com/oxc-project/sort-package-json/pull/199))
- *(deps)* update rust crate serde to v1.0.230 ([#198](https://github.com/oxc-project/sort-package-json/pull/198))
- *(deps)* update rust crates and security-action ([#197](https://github.com/oxc-project/sort-package-json/pull/197))
- *(deps)* update rust crate serde_json to v1.0.155 ([#196](https://github.com/oxc-project/sort-package-json/pull/196))
- *(deps)* update rust crate ignore to v0.4.35 ([#192](https://github.com/oxc-project/sort-package-json/pull/192))
- *(deps)* update rust crates ([#189](https://github.com/oxc-project/sort-package-json/pull/189))
- *(deps)* update rust crate serde_json to v1.0.154 ([#185](https://github.com/oxc-project/sort-package-json/pull/185))
- *(deps)* update rust crate insta to v1.49.0 ([#181](https://github.com/oxc-project/sort-package-json/pull/181))
- *(deps)* update dependency dprint-json to v0.24.0 ([#176](https://github.com/oxc-project/sort-package-json/pull/176))
- *(deps)* update codspeedhq/action action to v5.2.1 ([#164](https://github.com/oxc-project/sort-package-json/pull/164))

## [1.0.0](https://github.com/oxc-project/sort-package-json/compare/v0.0.15...v1.0.0) - 2026-08-16

### Changed

- **Breaking:** Stabilize the public `SortOptions` API and refresh crate metadata and documentation ([#158](https://github.com/oxc-project/sort-package-json/pull/158))

## [0.0.15](https://github.com/oxc-project/sort-package-json/compare/v0.0.14...v0.0.15) - 2026-08-16

### Fixed

- sort devEngines descriptor fields ([#155](https://github.com/oxc-project/sort-package-json/pull/155))

### Other

- _(deps)_ update Rust dependencies ([#157](https://github.com/oxc-project/sort-package-json/pull/157))
- borrow JSON strings during sorting ([#156](https://github.com/oxc-project/sort-package-json/pull/156))
- reduce Rust dev debug info ([#153](https://github.com/oxc-project/sort-package-json/pull/153))
- _(deps)_ update rust crate ignore to v0.4.33 ([#151](https://github.com/oxc-project/sort-package-json/pull/151))
- _(deps)_ update rust crates ([#144](https://github.com/oxc-project/sort-package-json/pull/144))
- _(deps)_ update rust crate ignore to v0.4.30 ([#142](https://github.com/oxc-project/sort-package-json/pull/142))
- update sponsor section

## [0.0.14](https://github.com/oxc-project/sort-package-json/compare/v0.0.13...v0.0.14) - 2026-07-13

### Added

- add wireit under betterScripts ([#132](https://github.com/oxc-project/sort-package-json/pull/132))

### Fixed

- top-level sort for jest, tshy, remarkConfig, and auto-changelog ([#138](https://github.com/oxc-project/sort-package-json/pull/138))

### Other

- _(deps)_ update rust crate ignore to v0.4.28 ([#135](https://github.com/oxc-project/sort-package-json/pull/135))
- _(deps)_ update rust crate ignore to v0.4.27 ([#130](https://github.com/oxc-project/sort-package-json/pull/130))
- normalize README sponsor section
- add autofix workflow ([#120](https://github.com/oxc-project/sort-package-json/pull/120))

## [0.0.13](https://github.com/oxc-project/sort-package-json/compare/v0.0.12...v0.0.13) - 2026-05-08

### Fixed

- deep-sort publishConfig with the same field order as package.json ([#94](https://github.com/oxc-project/sort-package-json/pull/94))

### Other

- trim output allocations and unify unknown-field sort ([#96](https://github.com/oxc-project/sort-package-json/pull/96))

## [0.0.12](https://github.com/oxc-project/sort-package-json/compare/v0.0.11...v0.0.12) - 2026-03-09

### Fixed

- preserve `exports` and `imports` key order ([#69](https://github.com/oxc-project/sort-package-json/pull/69))

## [0.0.11](https://github.com/oxc-project/sort-package-json/compare/v0.0.10...v0.0.11) - 2026-03-04

### Added

- support vite-staged and stage-tool key ordering ([#63](https://github.com/oxc-project/sort-package-json/pull/63))

### Other

- reduce allocations in sorting pipeline ([#65](https://github.com/oxc-project/sort-package-json/pull/65))

## [0.0.10](https://github.com/oxc-project/sort-package-json/compare/v0.0.9...v0.0.10) - 2026-01-23

### Fixed

- preserve `files` array order for negation patterns ([#43](https://github.com/oxc-project/sort-package-json/pull/43))

## [0.0.9](https://github.com/oxc-project/sort-package-json/compare/v0.0.8...v0.0.9) - 2026-01-20

### Other

- Add UTF-8 BOM support for package.json files ([#39](https://github.com/oxc-project/sort-package-json/pull/39))

## [0.0.8](https://github.com/oxc-project/sort-package-json/compare/v0.0.7...v0.0.8) - 2026-01-07

### Other

- Fix size-limit field being emptied during package.json sorting ([#29](https://github.com/oxc-project/sort-package-json/pull/29))

### Fixed

- Fix `size-limit` field being emptied when sorting - the field now preserves its array of configuration objects instead of filtering them out

## [0.0.7](https://github.com/oxc-project/sort-package-json/compare/v0.0.6...v0.0.7) - 2025-12-29

### Added

- add `sort_scripts` option to sort scripts field alphabetically ([#22](https://github.com/oxc-project/sort-package-json/pull/22))

## [0.0.6](https://github.com/oxc-project/sort-package-json/compare/v0.0.5...v0.0.6) - 2025-12-26

### Fixed

- do not sort contributors nor maintainers because they can prioritized

### Other

- rewrite integration tests with comprehensive fixture
- Replace field ordering list with annotated JSONC example
- Update README with library API usage and example runner
- Add explicit compatibility note to README ([#17](https://github.com/oxc-project/sort-package-json/pull/17))
- Condense 'Why Not simd-json?' section to bullet points

## [0.0.5](https://github.com/oxc-project/sort-package-json/compare/v0.0.4...v0.0.5) - 2025-12-17

### Other

- Optimize more functions with in-place mutations
- Optimize array sorting with in-place operations ([#14](https://github.com/oxc-project/sort-package-json/pull/14))
- Use unstable sort for better performance ([#13](https://github.com/oxc-project/sort-package-json/pull/13))
- Sort files field with natural path sorting ([#10](https://github.com/oxc-project/sort-package-json/pull/10))

## [0.0.4](https://github.com/oxc-project/sort-package-json/compare/v0.0.3...v0.0.4) - 2025-12-17

### Fixed

- Keep `exports` paths order ([#5](https://github.com/oxc-project/sort-package-json/pull/5))

### Other

- Add 12 commonly-used fields from npm ecosystem analysis ([#8](https://github.com/oxc-project/sort-package-json/pull/8))
- Improve field grouping with clearer logical organization ([#7](https://github.com/oxc-project/sort-package-json/pull/7))

## [0.0.3](https://github.com/oxc-project/sort-package-json/compare/v0.0.2...v0.0.3) - 2025-12-10

### Other

- Move main.rs to examples and make ignore a dev dependency
- Replace cloning with ownership and mutation
- fmt

## [0.0.2](https://github.com/oxc-project/sort-package-json/compare/v0.0.1...v0.0.2) - 2025-12-08

### Other

- Update README field count to 126
- Use unstable sort for better performance
- Move main field below type field
- Add declare_field_order! macro to simplify field ordering
- Add napi field after bundleDependencies
- Refactor value transformation with helper functions
