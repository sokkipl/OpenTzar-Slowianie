# Public beta transport and installer review (no release)

Baseline: public 0.27 / WMP-1.7.28, d47c5d2036c5632fa83750c4fdb2ff42703c0855.
The shipped Windows server executable includes local test server, process
launch, lobby bridge and verifier functions although the public client should
need only outbound authenticated TLS. It has been reported as serious
Behavior:Win32/DefenseEvasion.A!ml on a player's Windows PC. The prior exact-byte
audit with current definitions and realtime protection did not reproduce it.
This does not establish safety. No distribution or execution of the reported
executable is part of this review.

Review scope: test an outbound-only TLS 1.3 library with a fixed endpoint
and an exact certificate pin, standard WebPKI verification, bounded framing,
no listener or subprocess and no credentials sent during the certificate probe.
Separately test a standard per-user MSI using inert synthetic files only.
No changes to Windows security configuration, public releases, VPS, game saves
or stable launcher. For actual integration require independent code review,
verified pinned certificate, full protocol tests, game/GUI regressions,
trusted signing of actual binaries and installer, and real Windows client
validation with Defender active. A genuine Windows policy warning may still
require user confirmation. Do not remove or bypass those prompts.
