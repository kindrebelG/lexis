#!/bin/sh
# Puts the latest lexis into ~/.local/bin, or into $LEXIS_BIN. Needs `gh`, signed in to an account that may read the repository.
set -eu
repo=kindrebelG/lexis
to=${LEXIS_BIN:-$HOME/.local/bin}
case "$(uname -s)" in Darwin) os=macos ;; Linux) os=linux ;; *) echo "No build for $(uname -s) here; see the releases of $repo" >&2; exit 1 ;; esac
case "$(uname -m)" in arm64 | aarch64) cpu=arm64 ;; x86_64) cpu=x64 ;; *) echo "No build for $(uname -m)" >&2; exit 1 ;; esac
file=lexis-$os-$cpu.tar.gz
tmp=$(mktemp -d)
gh release download ${LEXIS_VERSION:-} --repo "$repo" --pattern "$file*" --dir "$tmp"
cd "$tmp"
if command -v sha256sum >/dev/null; then sha256sum -c "$file.sha256"; else shasum -a 256 -c "$file.sha256"; fi >&2
tar -xzf "$file"
mkdir -p "$to"
mv lexis "$to/lexis"
"$to/lexis" --version
case ":$PATH:" in *":$to:"*) ;; *) echo "$to is not in your PATH yet" ;; esac
