#!/bin/sh
# Capture this runtime's probe outputs under qemu-aarch64.
#
# Builds the oracle_probe test for aarch64-linux-android and
# runs it with qemu-aarch64 (the CI route in
# .github/workflows/verify.yml), extracting the OURS| CASE
# lines into fixtures/ours.txt.
#
# Env: NDK (default ~/workspace/android-toolchain/.../android-ndk-r27c),
#      QEMU (default ~/workspace/qemu-bin/qemu-aarch64, else qemu-aarch64-static)
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$DIR/../.." && pwd)"
NDK="${NDK:-$HOME/workspace/android-toolchain/sdk/ndk/android-ndk-r27c}"
OUT="$DIR/fixtures/ours.txt"
export PATH="$HOME/.cargo/bin:$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export RUSTFLAGS="-C target-feature=+crt-static"
if [ -x "$HOME/workspace/qemu-bin/qemu-aarch64" ]; then
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUNNER="${QEMU:-$HOME/workspace/qemu-bin/qemu-aarch64}"
else
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUNNER="${QEMU:-qemu-aarch64-static}"
fi
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang"
export CC_aarch64_linux_android="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang"
export AR_aarch64_linux_android="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar"

LOG="$(mktemp)"
trap 'rm -f "$LOG"' EXIT
cd "$ROOT"
cargo test --release --target aarch64-linux-android -p android-bridge \
  --test oracle_probe -- --nocapture > "$LOG" 2>&1 || {
  echo "oracle_probe test failed; log tail:" >&2
  tail -60 "$LOG" >&2
  exit 1
}
grep '^OURS|CASE ' "$LOG" | sed 's/^OURS|//' > "$OUT"
if ! grep -q '^CASE done ok$' "$OUT"; then
  echo "probe did not complete under this runtime; output so far:" >&2
  cat "$OUT" >&2
  tail -60 "$LOG" >&2
  exit 1
fi
echo "wrote $OUT ($(wc -l < "$OUT") lines)"
