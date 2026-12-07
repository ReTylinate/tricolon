# :3

The con-cat-enated diagnostics suite: code health, tree badges, network
latency, drama and chaos.

This is the source of `:3`. It also ships bundled in
[cat](https://github.com/ReTylinate/cat), which consumes `kitty-core` from
here.

## Install

Download the package from Releases:

```sh
sudo pacman -U tricolon-git-*-x86_64.pkg.tar.zst
:3
```

Debian: `sudo dpkg -i tricolon_*.deb`.

## Build

```sh
cargo build --release
bash packaging/arch/tricolon/build.sh   # makepkg in that directory
bash packaging/debian/build.sh 0.1.0    # on Debian, needs dpkg-dev
```

Usage, exit codes and the L→W filter are below.

| | |
|---|---|
| `:3` / `:3 file` | scan directory or file |
| `:3 --tree -L 2` | tree with `✓ ! ✗ ?` badges |
| `:3 -c [url]` | latency, restricted to `url` when given |
| `:3 -c -ul [url]` | signal-scaled face |
| `:3 -u` / `-ul [file]` | chaos / drama |
| `:3 -c -u [-p]` | arm / persist the L→W filter |

Exit codes: `0` fine, `1` findings, `2` usage, `3` nothing to scan.
