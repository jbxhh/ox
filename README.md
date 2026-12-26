# ci-images

Container images used by Monfluo CI.

## Images

- `rust` — Debian 13 Rust build environment: build-essential, cmake, musl-tools,
  Rust toolchain with rustfmt, clippy and the `x86_64-unknown-linux-musl`
  target, just, nushell, ripgrep, Node.js.
- `android` — based on the `rust` image, adds JDK 21, Android SDK
  (cmdline-tools, platform-tools, platform 36, build-tools 36.0.0,
  NDK 28.2.13676358) and the Android Rust targets.

Published as:

    forgejo.monfluo.org/monfluo/ci-images/<image>:<tag>

Tags use `trixie-<rust>-<YYYYMMDD>`, e.g. `trixie-1.100.1-20261226`.

## Build and push

From the repository root, build and push `rust` first, then `android`:

    export RUST_TOOLCHAIN=1.100.1
    export DATE=$(date +%Y%m%d)
    export TAG="trixie-${RUST_TOOLCHAIN}-${DATE}"
    podman build -f rust/Containerfile --build-arg "RUST_TOOLCHAIN=${RUST_TOOLCHAIN}" -t "forgejo.monfluo.org/monfluo/ci-images/rust:${TAG}" rust/
    podman build -f android/Containerfile --build-arg "RUST_IMAGE=forgejo.monfluo.org/monfluo/ci-images/rust:${TAG}" -t "forgejo.monfluo.org/monfluo/ci-images/android:${TAG}" android/
    podman login forgejo.monfluo.org
    podman push "forgejo.monfluo.org/monfluo/ci-images/rust:${TAG}"
    podman push "forgejo.monfluo.org/monfluo/ci-images/android:${TAG}"

## Updating

- Bump versions via the `ARG`s at the top of the Containerfiles.
- `build-tools;36.0.0` matches the default for AGP 9.0.1; update it if AGP changes.
- `RUST_TOOLCHAIN` must match the `rust-toolchain.toml` in the consuming repos
  (`monfluo-oxide-jni`, `monfluo-oxide`, `monfluo-cli`); otherwise rustup
  downloads that toolchain at CI time and the targets are missing for it.
- After pushing new tags, update `container.image` in the consuming workflows.
