# Weegschaal

Compares two frontend builds and shows which files got heavier. "Weegschaal" is Dutch for "scales".

```
$ weegschaal old-dist new-dist --budget 60
File                  Old (gzip)    New (gzip)        Change
assets/about.js                -       1.08 kB      +1.08 kB
assets/index.css         3.24 kB       3.13 kB        -113 B
assets/index.js         49.65 kB      52.89 kB      +3.24 kB
assets/old-page.js         442 B             -        -442 B
Within budget: the build is 57.39 kB, the limit is 60.00 kB.
```

Sizes are measured after gzip. Hashes in file names are ignored, so `index-B4x9Kq2a.js` and `index-Xy71LmPq.js` count as the same file.

## Install

You need [Rust](https://rustup.rs).

```bash
cargo install --git https://github.com/nateghi-hamidreza/weegschaal
```

## Use it

```bash
weegschaal <old-folder> <new-folder>
```

Add `--budget <KB>` to fail when the new build is larger than the limit. The exit code is then 1, which stops most CI pipelines.

## Good to know

- It is made for Vite, which names files `name-hash.js`. Next.js uses only a hash as the name for most files, so those can't be matched. The budget still works.
- The budget counts every file in the folder, including images and source maps.
- Files that get the same name without their hash are added together.

## Work on the code

```bash
cargo test
cargo clippy --all-targets
cargo fmt
```
