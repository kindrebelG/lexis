#!/bin/sh
# Copies the lexis beside this script into ~/.local/bin, or into $LEXIS_BIN. Changes nothing else.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
to=${LEXIS_BIN:-$HOME/.local/bin}
if [ "$(uname -s)" != Darwin ] || [ "$(/usr/sbin/sysctl -n hw.optional.arm64 2>/dev/null)" != 1 ]; then
  echo "This lexis is for Macs with Apple silicon." >&2
  exit 1
fi
mkdir -p "$to"
# Beside the old one first: macOS may stop a program that is overwritten where it lies.
cp "$here/lexis" "$to/lexis.new"
chmod 755 "$to/lexis.new"
# macOS marks what arrives by AirDrop, message, mail or browser, and will not start a marked program that
# Apple has not notarised. This takes the mark off this one copy. Gatekeeper stays on for everything else.
if xattr -p com.apple.quarantine "$to/lexis.new" >/dev/null 2>&1; then
  xattr -d com.apple.quarantine "$to/lexis.new"
  echo "Removed macOS's quarantine mark from this copy of lexis."
fi
mv -f "$to/lexis.new" "$to/lexis"
echo "Installed $("$to/lexis" --version) as $to/lexis"
case ":$PATH:" in
  *":$to:"*) ;;
  *)
    echo
    echo "Your shell does not look there yet. Run this once:"
    echo "  echo 'export PATH=\"$to:\$PATH\"' >> ~/.zshrc && export PATH=\"$to:\$PATH\""
    ;;
esac
echo
echo "Then, in a project:  lexis"
