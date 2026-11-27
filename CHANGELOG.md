# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Portable Rust/egui rewrite of the MSI mode utility
- Read-only device listing without elevation
- Explicit restart-as-administrator flow
- PCI device enumeration through SetupAPI and IRQ parsing through Cfgmgr32
- MSI mode, message limit, and interrupt priority editing
- Timestamped JSON backups and `.reg` undo files
- Backup restore and reset-to-default flows
- Search, filtering, sorting, and a modified-only view
- Fluent-inspired dark/light theme, Segoe UI, high-DPI layout
- Single-executable static-CRT release with no installer or services
- Documentation, CI, and release workflow

## [0.1.0] - TBD

First public preview.
