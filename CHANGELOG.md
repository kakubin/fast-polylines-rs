
# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](http://keepachangelog.com/).
This project adheres to [Semantic Versioning](http://semver.org/).

## [unreleased] —

### Added

### Changed

### Fixed

## [3.0.0] — 2026-12-28

### Changed

- **BREAKING:** the extension is now written in Rust, installing from source requires Rust >= 1.85.
- **BREAKING:** requires Ruby >= 3.2.
- `FastPolylines.encode` returns an UTF-8 string instead of a binary one.
- Some error messages are slightly different.

### Fixed

- Buffer overflow when encoding points that are far away from each other.
- Memory leak when encoding invalid points (#30).

## [2.2.2] — 2022-01-11

### Added

- C API documentation.

## [2.2.0] — 2020-11-24

### Added

- support for windows (#19 #23) by [@mohits]

### Changed

- Speedup calculation by avoiding calling pow(10,x) (#22) by [@mohits]

### Fixed

- move from travis to github actions

[@mohits]: https://github.com/mohits

## [2.1.0] — 2020-04-30

### Added

- A Require ptah that match the gem name (#18)

## [2.0.1] — 2020-04-02

### Fixed

- Broken behavior when approaching the chunk size limit (#16)


[unreleased]: https://github.com/klaxit/fast-polylines/compare/v3.0.0...HEAD
[3.0.0]: https://github.com/klaxit/fast-polylines/compare/v2.2.2...v3.0.0
[2.2.2]: https://github.com/klaxit/fast-polylines/compare/v2.2.0...v2.2.2
[2.2.0]: https://github.com/klaxit/fast-polylines/compare/v2.1.0...v2.2.0
[2.1.0]: https://github.com/klaxit/fast-polylines/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/klaxit/fast-polylines/compare/v2.0.0...v2.0.1
