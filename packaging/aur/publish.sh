#!/bin/sh
set -e
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
git clone ssh://aur@aur.archlinux.org/hyphen.git "$work/hyphen"
cp "$here/PKGBUILD" "$here/.SRCINFO" "$work/hyphen/"
cd "$work/hyphen"
git add PKGBUILD .SRCINFO
git -c user.name=whoevenisxeno -c user.email=whoevenisxeno@users.noreply.github.com commit -m "hyphen $(sed -n 's/^pkgver=//p' PKGBUILD)-1"
git push origin HEAD:master
echo "published: https://aur.archlinux.org/packages/hyphen"
