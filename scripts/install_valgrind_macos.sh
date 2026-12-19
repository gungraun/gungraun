#!/bin/bash -eux

# This script is intended to be run on a macos runner in the github ci. It installs the macOS
# valgrind build from the latest gungraun/valgrind-builder release into /usr/local, matching
# VALGRIND_VERSION when set, else the newest valgrind version of the release. `gh` needs a token in
# `GH_TOKEN` or `GITHUB_TOKEN`.

set -o pipefail

case "$(uname -m)" in
arm64) arch=aarch64 ;;
*) arch="$(uname -m)" ;;
esac
macos_version="macos-$(sw_vers -productVersion | cut -d. -f1)"

# The archive name carries the valgrind-macos fork commit (like `3.28.1_3d5d572e`), so match it with
# a pattern instead of building it from a version.
pattern="valgrind-*-${arch}-${macos_version}.tar.gz"
download_dir="$(mktemp -d)"
cd "$download_dir"

# `gh` doesn't retry failed downloads by itself
for attempt in {1..5}; do
  gh release download --repo gungraun/valgrind-builder --clobber \
    --pattern "$pattern" --pattern "${pattern}.sha256" && break
  [[ $attempt -lt 5 ]] || exit 1
  sleep 10
done

shopt -s nullglob
archives=()
for archive in valgrind-*"-${arch}-${macos_version}.tar.gz"; do
  if [[ -z "${VALGRIND_VERSION:-}" || "$archive" == "valgrind-${VALGRIND_VERSION}"[-_]* ]]; then
    archives+=("$archive")
  fi
done

if [[ -z "${VALGRIND_VERSION:-}" && ${#archives[@]} -gt 1 ]]; then
  # Without VALGRIND_VERSION, use the newest valgrind version of the release
  archives=("$(printf '%s\n' "${archives[@]}" | sed -E 's/^valgrind-([0-9.]+)[-_].*$/\1 &/' |
    sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1 | cut -d' ' -f2)")
fi

if [[ ${#archives[@]} -ne 1 ]]; then
  echo "Expected exactly one valgrind archive for ${arch}-${macos_version} in the latest release (VALGRIND_VERSION=${VALGRIND_VERSION:-unset}), matched: ${archives[*]:-none}" >&2
  exit 1
fi

shasum -a 256 -c "${archives[0]}.sha256"

# The archive contains only `usr/local/`, so this doesn't touch the SIP protected `/usr`
sudo tar xzf "${archives[0]}" -C /
cd /
rm -rf "$download_dir"

valgrind --version
