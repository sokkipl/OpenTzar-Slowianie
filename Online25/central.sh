set -euo pipefail
ip link set lo up
tc qdisc add dev lo root netem delay 10ms 2ms
iptables -A OUTPUT -p tcp --sport 18762 -j ACCEPT
iptables -A OUTPUT -p tcp --dport 18762 -j ACCEPT
cd "$2"
cores=$(python3 -c 'import os,sys;print(",".join(map(str,sorted(os.sched_getaffinity(0))[:int(sys.argv[1])])))' "$5")
echo "CORES25 $5 $cores"
mkdir -p tmp20
chown "$1" tmp20
scope=opentzar20
trap 'systemctl stop opentzar20.scope || true' EXIT
(
 cd tmp20
 exec systemd-run --scope --unit="$scope" -p MemoryMax=2G -p MemorySwapMax=0 -p CPUQuota="${5}00%" -- sudo -u "$1" taskset -c "$cores" env OT_MAX_PLAYERS="$3" ../server -local10
) >tmp20/server.log 2>&1 &
for i in {1..100}; do test -f tmp20/cert.pem && break; sleep .1; done
test -f tmp20/cert.pem || { tail tmp20/server.log; exit 1; }
cg=/sys/fs/cgroup$(systemctl show -p ControlGroup --value "$scope.scope")
cat "$cg/cpu.max" "$cg/memory.max" "$cg/memory.swap.max"
test "$(cat "$cg/memory.max")" = 2147483648
grep -E 'model name' /proc/cpuinfo | head -1 || true
sudo -u "$1" python3 -u Online25/protocol.py "$cg" "$cores" "$4" || { grep -E 'DESYNC|CONFLICT|failed|EXPIRY|REVIEW|accepted=' tmp20/server.log | tail -20 || true; tail -12 tmp20/server.log; exit 1; }
tc -s qdisc show dev lo

iptables -nvxL OUTPUT
