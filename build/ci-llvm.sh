#!/usr/bin/env bash
# Puts LLVM's Windows-compatible tools on PATH for cargo-xwin. GitHub's
# Ubuntu images ship LLVM already (versioned, e.g. clang-cl-18); this links
# the unversioned names and only installs packages if a tool is missing.
set -euo pipefail
version=$(ls /usr/bin/clang-[0-9]* 2>/dev/null | sed 's/.*clang-//' | sort -n | tail -1 || true)
mkdir -p "$HOME/.local/llvm-bin"
for tool in clang-cl lld-link llvm-lib llvm-rc llvm-ar; do
  if command -v "$tool" >/dev/null; then continue; fi
  if [ -n "$version" ] && [ -x "/usr/bin/$tool-$version" ]; then
    ln -sf "/usr/bin/$tool-$version" "$HOME/.local/llvm-bin/$tool"
  fi
done
echo "$HOME/.local/llvm-bin" >> "$GITHUB_PATH"
export PATH="$HOME/.local/llvm-bin:$PATH"
missing=()
for tool in clang-cl lld-link llvm-lib llvm-rc; do
  command -v "$tool" >/dev/null || missing+=("$tool")
done
if [ ${#missing[@]} -gt 0 ]; then
  echo "Installing LLVM for: ${missing[*]}"
  sudo apt-get update -qq
  sudo apt-get install -y -qq clang lld llvm
fi
for tool in clang-cl lld-link llvm-lib llvm-rc; do
  printf '%-9s %s\n' "$tool" "$(command -v "$tool" || echo MISSING)"
done
