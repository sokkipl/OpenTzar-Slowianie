set -euo pipefail
cd "$2"
ip link set lo up
tc qdisc add dev lo root tbf rate 100mbit burst 128kb latency 1500ms
core=$(python3 -c 'import os;print(min(os.sched_getaffinity(0)))')
mkdir tmp20 clients
chown "$1" clients
scope=opentzar29
# Only relay, DB, replays and verification run in this resource group.
# Bound the server filesystem separately from CI tools and client traces.
truncate -s 10000000000 volume29.img
mkfs.ext4 -q -m 0 -F volume29.img
mount -o loop,nodev,nosuid volume29.img tmp20
trap 'systemctl stop opentzar29.scope || true; umount tmp20' EXIT
chown "$1" tmp20
df -B1 tmp20
(
 cd tmp20
 exec systemd-run --scope --unit="$scope" -p MemoryMax=2000000000 -p MemorySwapMax=0 -p CPUQuota=100% -- sudo -u "$1" taskset -c "$core" env OT_MAX_PLAYERS=80 ../server -local10
) >tmp20/server.log 2>&1 &
for i in {1..150}; do test -f tmp20/cert.pem && break; sleep .1; done
test -f tmp20/cert.pem || { tail tmp20/server.log; exit 1; }
cg=/sys/fs/cgroup$(systemctl show -p ControlGroup --value "$scope.scope")
cat "$cg/cpu.max" "$cg/memory.max" "$cg/memory.swap.max"
ram=$(cat "$cg/memory.max")
(( ram >= 1999995904 && ram <= 2000004096 ))
test "$(cat "$cg/memory.swap.max")" = 0
read -r quota period < "$cg/cpu.max"
test "$quota" = "$period"
grep -E 'model name' /proc/cpuinfo | head -1 || true
sudo -u "$1" python3 -u Online29/traffic.py "$cg" "$core" tv || {
 grep -E 'DESYNC|CONFLICT|failed|EXPIRY|REVIEW|accepted=|FINAL25' tmp20/server.log | tail -20 || true
 exit 1
}
df -B1 tmp20



tc -s qdisc show dev lo
