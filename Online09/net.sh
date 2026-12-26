set -eu
ip link set lo up
for profile in 'base 0 0 0' 'r20 10 0 0' 'r50 25 0 0' 'r80 40 0 0' 'r120 60 0 0' 'r200 100 0 0' 'jitter 25 12 0' 'loss1 25 0 1' 'loss3 25 0 3' 'loss5 25 0 5' 'resume 25 0 0' 'drop 25 0 0'; do
 read -r name delay jitter loss <<< "$profile"
 if [ "$delay" != 0 ]; then
  tc qdisc add dev lo root netem delay "${delay}ms" "${jitter}ms" loss "${loss}%"
 fi
 echo "PROFILE $name"
 ping -n -q -c 10 -i .1 -W 1 127.0.0.1 |tail -2
 sudo -u "$1" python3 -u Online09/network.py "$name"
 tc -s qdisc show dev lo
 if [ "$delay" != 0 ]; then tc qdisc del dev lo root; fi
done
