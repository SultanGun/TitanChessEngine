# M10.R1 environment audit

- Windows: rustc/cargo 1.100.1 gnu (D:\titan-dev), Node v26.13.0,
  pnpm 9.15.0, Chrome 159.0.8154.113 (headless + headed both tried;
  side-panel programmatic open remains impossible — see checklist doc).
- WSL: only `docker-desktop` distro exists (musl-linked binaries fail
  with relocation errors against its libc; rootfs 54 MB free; no curl;
  no cargo/rustup). Installing a usable Rust toolchain there was
  attempted (rustup via wget into /mnt/host/d) and fails at runtime
  (`_Unwind_*` relocation errors), so a Linux RustSec audit is
  **BLOCKED in this environment** — recorded honestly, not faked.
  The committed Cargo.lock remains the audit input for CI Linux.
