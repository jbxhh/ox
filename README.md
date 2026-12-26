# ci-images

Container images used by Monfluo CI.

## Images

- `android` — Debian 13 Android build environment: JDK 21, Android SDK
  (cmdline-tools, platform-tools, platform 36, build-tools 36.0.0,
  NDK 28.2.13676358), Rust 1.100.1 toolchain with rustfmt, clippy and
  Android targets, just, nushell, ripgrep, Node.js.

Published as:

    forgejo.monfluo.org/monfluo/ci-images/android:<tag>

Tags use `trixie-<YYYYMMDD>`, e.g. `trixie-20261226`.

## Build and push

From the repository root:

    export DATE=$(date +%Y%m%d)
    podman build -f android/Containerfile -t "forgejo.monfluo.org/monfluo/ci-images/android:trixie-${DATE}" android/
    podman login forgejo.monfluo.org
    podman push "forgejo.monfluo.org/monfluo/ci-images/android:trixie-${DATE}"

## Updating

- Bump versions via the `ARG`s at the top of `android/Containerfile`.
- `build-tools;36.0.0` matches the default for AGP 9.0.1; update it if AGP changes.
- `RUST_TOOLCHAIN` must match `monfluo-oxide-jni/rust-toolchain.toml` in the
  consuming repo; otherwise rustup downloads that toolchain at CI time and the
  Android targets are missing for it.
- After pushing a new tag, update `container.image` in the consuming workflow.
