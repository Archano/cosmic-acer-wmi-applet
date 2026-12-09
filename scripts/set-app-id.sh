#!/usr/bin/env bash
# Usage: scripts/set-app-id.sh <new.reverse.dns.AppId> [github-user]
# Renames the app ID everywhere (sources, desktop file, icon, metainfo, justfile)
# and optionally fills in your GitHub username.
set -euo pipefail

new="${1:?usage: $0 <new.app.id> [github-user]}"
user="${2:-}"

if ! [[ $new =~ ^[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z0-9_-]+){2,}$ ]]; then
    echo "error: '$new' is not a valid reverse-DNS app ID (e.g. io.github.alice.CosmicExtAppletAcerBatteryHealth)" >&2
    exit 1
fi

cd "$(dirname "$0")/.."
old=$(sed -n "s/^appid := '\(.*\)'\$/\1/p" justfile)
[[ -n $old ]] || { echo "error: could not read current appid from justfile" >&2; exit 1; }
[[ $old != "$new" ]] || { echo "app ID is already $new"; exit 0; }

for f in resources/"$old".*; do
    ext="${f#resources/"$old"}"
    git mv "$f" "resources/$new$ext" 2>/dev/null || mv "$f" "resources/$new$ext"
done

esc_old=${old//./\\.}
sed -i "s/$esc_old/$new/g" justfile src/app.rs resources/*.desktop resources/*.metainfo.xml

if [[ -n $user ]]; then
    sed -i "s/YOUR_USER/$user/g" Cargo.toml README.md resources/*.metainfo.xml
fi

echo "App ID: $old -> $new"
[[ -n $user ]] && echo "GitHub user set to: $user"
echo "Remember to remove the old install first: sudo just uninstall (run with the OLD checkout/ID)."
