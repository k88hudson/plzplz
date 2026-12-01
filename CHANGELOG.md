# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.25](https://github.com/k88hudson/plzplz/compare/v0.0.24...v0.0.25) - 2026-12-01

### Fixed

- harden healthcheck, task ref cycles, hooks, and terminal output

## [0.0.24](https://github.com/k88hudson/plzplz/compare/v0.0.23...v0.0.24) - 2026-11-08

### Fixed

- only self-update installer-managed installs ([#31](https://github.com/k88hudson/plzplz/pull/31))

### Other

- bump rustls to 0.23.46 for RUSTSEC-2026-0346..0349
- *(deps)* bump actions/setup-node from 6.5.0 to 7.0.0 ([#28](https://github.com/k88hudson/plzplz/pull/28))
- upgrade cargo-dist to 0.34.0
- update Cargo.lock for RUSTSEC-2026-0382 and RUSTSEC-2026-0386
- add package.json so pnpm exec test works on pnpm 11
- bump pinned actions and run Python 3.8 compat on ubuntu-24.04

## [0.0.23](https://github.com/k88hudson/plzplz/compare/v0.0.22...v0.0.23) - 2026-10-18

### Other

- fix env field in cheatsheet and reference, add cheatsheet test

## [0.0.22](https://github.com/k88hudson/plzplz/compare/v0.0.21...v0.0.22) - 2026-10-11

### Fixed

- account for wrapped lines when redrawing interactive prompts

### Other

- update dependencies, fix rustls and nanoid advisories ([#38](https://github.com/k88hudson/plzplz/pull/38))
- drop version field from cheatsheet, fix version example ([#20](https://github.com/k88hudson/plzplz/pull/20))

## [0.0.21](https://github.com/k88hudson/plzplz/compare/v0.0.20...v0.0.21) - 2026-08-05

### Fixed

- resolve plz: refs before env wrapping, add --version flag

### Other

- update dependencies
- use --locked for cargo install in CI, docs, and install task
- update docs toolchain (vitepress 2, corepack, frozen lockfile, installer shim)
- pin actions to commit SHAs, add dependabot and cargo-deny audit
- replace release-plz with local git-cliff release flow
- update to pnpm 11
- update cargo-dist to 0.32, enable GitHub artifact attestations

## [0.0.20](https://github.com/k88hudson/plzplz/compare/v0.0.19...v0.0.20) - 2026-05-25

### Added

- *(healthcheck)* configure which checks run + git_hook integration ([#22](https://github.com/k88hudson/plzplz/pull/22))

### Fixed

- run_parallel runs plz: refs concurrently
- blank lines terminate task description comments

## [0.0.19](https://github.com/k88hudson/plzplz/compare/v0.0.18...v0.0.19) - 2026-05-01

### Other

- add linux musl targets ([#18](https://github.com/k88hudson/plzplz/pull/18))

## [0.0.18](https://github.com/k88hudson/plzplz/compare/v0.0.17...v0.0.18) - 2026-04-24

### Added

- add healthcheck exclude config and --staged flag
- warn on unknown keys in plz.toml

### Fixed

- don't wrap suggest_command with tool_env, make it more prominent
- docs not rendering curly braces correctly

### Other

- added github action note to --help
- add setup-plz action info

## [0.0.17](https://github.com/k88hudson/plzplz/compare/v0.0.16...v0.0.17) - 2026-03-22

### Added

- added vars support for custom variables

### Fixed

- minor rendering bug in multiselect

### Other

- remove noisy skipping interactive prompts messages

## [0.0.16](https://github.com/k88hudson/plzplz/compare/v0.0.15...v0.0.16) - 2026-03-21

### Added

- add update check

### Other

- add token checking

## [0.0.15](https://github.com/k88hudson/plzplz/compare/v0.0.14...v0.0.15) - 2026-03-19

### Added

- added hide flag for hiding tasks
- run supports an array of commands
- added depends

### Other

- update cheatsheet with new examples

## [0.0.14](https://github.com/k88hudson/plzplz/compare/v0.0.13...v0.0.14) - 2026-03-10

### Fixed

- fix autocomplete for taskgroups
- add --force for existing hooks

### Other

- added examples of taskgroup references to cheatsheet
- add help text for non-interactive that describes the tool
- better ergonomics for --force on install hooks
- suggest custom installer first
- downgrade python

## [0.0.13](https://github.com/k88hudson/plzplz/compare/v0.0.12...v0.0.13) - 2026-03-01

### Fixed

- hooks were being skipped

## [0.0.12](https://github.com/k88hudson/plzplz/compare/v0.0.11...v0.0.12) - 2026-03-01

### Fixed

- safety hatch for hooks
- slightly more helpful non-interactive message from plz hooks

### Other

- Add uv back to the site

## [0.0.11](https://github.com/k88hudson/plzplz/compare/v0.0.10...v0.0.11) - 2026-02-27

### Added

- added a preamble to init templates

### Other

- maybe fix pypi
- remove uv from site until it's fixed
- fix aarch64-unknown-linux-gnu

## [0.0.10](https://github.com/k88hudson/plzplz/compare/v0.0.9...v0.0.10) - 2026-02-26

### Other

- another attempt to fix pypi

## [0.0.9](https://github.com/k88hudson/plzplz/compare/v0.0.8...v0.0.9) - 2026-02-25

### Other

- fix build for pypi
- minor template updates

## [0.0.8](https://github.com/k88hudson/plzplz/compare/v0.0.7...v0.0.8) - 2026-02-25

### Other

- Publish pypi on tags
- update python min version

## [0.0.7](https://github.com/k88hudson/plzplz/compare/v0.0.6...v0.0.7) - 2026-02-25

### Added

- add plz cheatsheet feature to replace example

### Fixed

- added conflict resolution for all the built-in commands

## [0.0.6](https://github.com/k88hudson/plzplz/compare/v0.0.5...v0.0.6) - 2026-02-25

### Added

- plz hooks add
- uvx environment

### Fixed

- plz [task] behavior in a non plz dir

### Other
- installer should install to ~/.local/bin

## [0.0.5](https://github.com/k88hudson/plzplz/compare/v0.0.4...v0.0.5) - 2026-02-24

### Added

- Task groups for templates
- Extends section for global configuration of environment/working dir
- Support for npm
- cargo-dist publishing of binaries

### Fixed

- Hints and cli behavior for missing things
- add release-plz toml

## [0.0.4](https://github.com/k88hudson/plzplz/compare/v0.0.3...v0.0.4) - 2026-02-19

### Added

- Added support for git hooks
- Publishing via pypi
- Some additional hints


### Fixed

- Issue with environments not being added to failure hooks
