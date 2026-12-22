#!/bin/bash
# Additive setup of the witness service (BD-048.01) on the mirror host. Run as root from a folder that holds
# fquarry_witness.py and requirements.txt. Creates what is missing and replaces nothing that exists.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib=/usr/local/lib/fquarry-witness
root=/var/lib/fquarry-witness
drop=/var/spool/fquarry-witness

getent group fqwitness >/dev/null || groupadd --system fqwitness
for user in fqprod fqauditor; do
  id -nG "$user" | tr ' ' '\n' | grep -qx fqwitness || usermod -aG fqwitness "$user"
done
[ -d "$lib" ] || install -d -o root -g root -m 0755 "$lib"
[ -d /etc/fquarry-witness ] || install -d -o root -g root -m 0755 /etc/fquarry-witness
[ -d "$root" ] || install -d -o fqauditor -g fqauditor -m 0700 "$root"
for dir in key state state/manifests; do
  [ -d "$root/$dir" ] || install -d -o fqauditor -g fqauditor -m 0700 "$root/$dir"
done
# setgid: a file dropped by the author gets the shared group and can be read by the service.
[ -d "$drop" ] || install -d -o root -g fqwitness -m 2770 "$drop"

[ -e "$lib/fquarry_witness.py" ] || install -o root -g root -m 0644 "$here/fquarry_witness.py" "$lib/"
[ -e "$lib/requirements.txt" ] || install -o root -g root -m 0644 "$here/requirements.txt" "$lib/"
if [ ! -d "$lib/venv" ]; then
  /root/.local/bin/uv venv --quiet --python /usr/bin/python3 "$lib/venv"
  /root/.local/bin/uv pip install --quiet --python "$lib/venv/bin/python3" --require-hashes -r "$lib/requirements.txt"
fi
ls -ld "$lib" "$lib"/* /etc/fquarry-witness "$root" "$root"/* "$drop"
runuser -u fqauditor -- "$lib/venv/bin/python3" -I "$lib/venv/bin/ots" --version
