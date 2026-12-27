set -euo pipefail
ip link set lo up
tc qdisc add dev lo root netem delay 10ms 2ms
cd "$2"
core=$(python3 -c 'import os;print(min(os.sched_getaffinity(0)))')
mkdir -p tmp19
chown "$1" tmp19
scope=opentzar19
trap 'systemctl stop opentzar19.scope || true' EXIT
(
 cd tmp19
 exec systemd-run --scope --unit="$scope" -p MemoryMax=2G -p MemorySwapMax=0 -p CPUQuota=100% -- sudo -u "$1" taskset -c "$core" ../server -local10
) >tmp19/server.log 2>&1 &
for i in {1..100}; do test -f tmp19/cert.pem && break; sleep .1; done
test -f tmp19/cert.pem || { tail tmp19/server.log; exit 1; }
cg=/sys/fs/cgroup$(systemctl show -p ControlGroup --value "$scope.scope")
cat "$cg/cpu.max" "$cg/memory.max" "$cg/memory.swap.max"
test "$(cat "$cg/memory.max")" = 2147483648
grep -E 'model name' /proc/cpuinfo | head -1 || true
sudo -u "$1" python3 -u Online19/load.py "$cg" "$core" || { tail -12 tmp19/server.log; exit 1; }
tc -s qdisc show dev lo
