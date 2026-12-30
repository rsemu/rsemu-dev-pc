# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`rsemu-dev-pc` was split out of [`rsemu`](https://github.com/rsemu/rsemu) after
rsemu 0.0.29. For the history of this code before 0.1.0, see
[rsemu's changelog](https://github.com/rsemu/rsemu/blob/master/CHANGELOG.md).

## [Unreleased]
## [0.2.7](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.6...v0.2.7) - 2026-12-30

### Other

- *(pc)* write video and shadow RAM directly into snapshot chunks
## [0.2.6](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.5...v0.2.6) - 2026-12-13

### Other

- build device dependencies only for the components that need them
- publish releases using crates.io trusted publishing
- import device dependencies directly
- align contributor guidance with the split repositories
- show a runnable catalog example and the local checkout layout
- link PC interrupt and SMP guides to their new homes
- use published dependencies for long runs
## [0.2.5](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.4...v0.2.5) - 2026-12-13

### Added

- *(machine)* register the family version with the catalog
- expose the crate version for snapshot metadata

### Other

- require rsemu-core 0.2.3 for versioned registration
## [0.2.4](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.3...v0.2.4) - 2026-12-13

### Other

- move to rsemu-cpu-arm 0.4 and rsemu-cpu-x86 0.4
## [0.2.3](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.2...v0.2.3) - 2026-12-12

### Other

- move to rsemu-cpu-arm 0.3 and rsemu-cpu-x86 0.3
## [0.2.2](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.1...v0.2.2) - 2026-12-12

### Added

- forward rsemu-cpu-x86's jit-x86

### Other

- run the FreeDOS install-and-boot nightly here
- carry rsemu's later path edits, and fix links that left with the split
- move the x86 counter-resolution and wire-combinator tests from rsemu
- move the ahci-mini, nvme-mini and xhci-pci-mini board tests from rsemu
- restore x86_dispatch's --apic rows as x86_apic_dispatch
- point the usage snippet at the 0.2 series
## [0.2.1](https://github.com/rsemu/rsemu-dev-pc/compare/v0.2.0...v0.2.1) - 2026-12-12

### Other

- move the `pc_apic`, `q35_chipset` fuzz targets here from rsemu
- *(dev-pc)* move the PC, q35 and pc64 tests and the x86 boot benchmark from rsemu
## [0.2.0](https://github.com/rsemu/rsemu-dev-pc/compare/v0.1.0...v0.2.0) - 2026-12-11

### Other

- start the 0.2 series with rsemu-core 0.2
- ask for every rsemu crate at 0.2
## [0.1.0](https://github.com/rsemu/rsemu-dev-pc/releases/tag/v0.1.0) - 2026-12-09

### Added

- First release as a crate of its own, split out of [rsemu](https://github.com/rsemu/rsemu) (`docs/split/design.md`, Phase B). The code's history is rsemu's: see its changelog.
