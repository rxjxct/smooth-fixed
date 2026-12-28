# Smooth, with bug fixes (unofficial)

### [⬇ Download smooth-fixed.exe](https://github.com/rxjxct/smooth-fixed/raw/main/download/smooth-fixed.exe)

A modified copy of [Smooth](https://github.com/fursonek/smooth) 0.6.1, a replacement for the Windows 11 taskbar. It is not made or
checked by Smooth's author. The build is unsigned, so Windows may warn about it, and its updater replaces it with newer official versions.

- Try it without changing anything: `.\smooth-fixed.exe --try`
- It was tested under Wine only, not on a real Windows 11 PC.
- SHA-256: `1557ff9ee1ca98ff8ab2c713b9fe01286dea45c2ab1cc132f8af9d625072c021`

## What was changed (28 December 2026)

See "Next" in [CHANGELOG.md](CHANGELOG.md). [smooth-fixes.patch](smooth-fixes.patch) holds the changes to the code. They are made on
top of version 0.6.1 (commit `7a1f2c9`) of the original, whose automatic GitHub workflows are left out here.

## Source and licence

All the source is in this repository, under the GPL-3.0 like the original: see [LICENSE](LICENSE). The original description is in
[README-original.md](README-original.md). To build:

    cargo build --release --locked -p smooth-shell --target x86_64-pc-windows-gnu
