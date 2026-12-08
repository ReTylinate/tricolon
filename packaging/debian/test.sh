#!/bin/sh
# Run inside a throwaway Debian container with the .debs at /debs.
set -eu
apt-get update -qq
apt-get install -y -qq /debs/tricolon_*.deb /debs/cat-shell_*.deb

:3 --version
cat cat | head -1
cat --version | head -1
[ -L /usr/local/bin/cat ]
grep -qx /usr/bin/catsh /etc/shells

apt-get remove -y -qq cat-shell tricolon
[ ! -e /usr/local/bin/cat ]
! grep -qx /usr/bin/catsh /etc/shells
echo "debian install ok"
