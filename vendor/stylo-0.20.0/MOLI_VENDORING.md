# stylo 0.20.0

This directory is the `style` crate of https://github.com/lexmount/stylo at
`0c7e8baf63b6714e7614834fadbc09710f3c3d27`. The other crates of that repository
(`selectors`, `stylo_traits`, ...) are still used from git at the same revision
and must be upgraded together with this directory.

Local changes:

- `Cargo.toml`: workspace dependencies are spelled out as git dependencies, and
  warnings are silenced as Cargo does for external crates.
- `device/servo.rs`: system colors use the values measured in Chrome 154 for
  the light and dark color schemes (`chrome_system_color`). The table is
  hard-coded upstream and has no configuration hook.

The upstream source is licensed under MPL-2.0; each file carries its notice.
