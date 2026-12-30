"""Install an opt-in, no-resource runtime probe for the exact release executable."""
from pathlib import Path
import hashlib
p=Path('build-editor/src/src/main.rs')
raw=p.read_bytes()
assert hashlib.sha256(raw).hexdigest()=='1c209c0c12bde2ae1483e5f5aea5cc09ed951327cdd08246f04c49c14cef9b2d', 'Wrong public main.rs'
s=raw.decode('utf-8')
anchor='    if args.iter().any(|a| a == "--ot-check-assets") {'
probe='''    if let Some(expected) = args.iter().find_map(|arg| match arg.as_str() {
        "--ot-check-ai-profiles-on" => Some(true),
        "--ot-check-ai-profiles-off" => Some(false),
        _ => None,
    }) {
        use retzar::gameplay::ai::profiles::{menu_enabled, Focus, Profile, Strategy};
        let strategies = [Strategy::Defensive, Strategy::Aggressive, Strategy::Balanced, Strategy::Random];
        let focuses = [Focus::Economy, Focus::Technology, Focus::Magic, Focus::Religion, Focus::Siege, Focus::Naval, Focus::Random];
        let strategy_labels = ["Defensywna", "Agresywna", "Zrównoważona", "Losowa"];
        let focus_labels = ["Gospodarcza", "Technologiczna", "Magiczna", "Religijna", "Oblężnicza", "Morska", "Losowa"];
        let mut count = 0;
        let mut ok = menu_enabled() == expected;
        for (i, &s) in strategies.iter().enumerate() {
            ok &= s.cycle(1) == strategies[(i+1)%strategies.len()] && s.cycle(-1) == strategies[(i+strategies.len()-1)%strategies.len()] && s.label() == strategy_labels[i];
            for (j, &f) in focuses.iter().enumerate() {
                ok &= f.cycle(1) == focuses[(j+1)%focuses.len()] && f.cycle(-1) == focuses[(j+focuses.len()-1)%focuses.len()] && f.label() == focus_labels[j];
                let p = Profile { strategy: s, focus: f };
                if s != Strategy::Random && f != Focus::Random {
                    ok &= p.resolve(42, 2) == p;
                    count += 1;
                }
            }
        }
        let random = Profile { strategy: Strategy::Random, focus: Focus::Random };
        for seed in 0..96 {
            let resolved = random.resolve(seed, 2);
            ok &= resolved == random.resolve(seed, 2) && resolved.strategy != Strategy::Random && resolved.focus != Focus::Random;
        }
        ok &= count == 18 && (Profile { strategy: Strategy::Defensive, focus: Focus::Economy }).ring_timing().1 < (Profile { strategy: Strategy::Aggressive, focus: Focus::Economy }).ring_timing().1;
        if !ok { std::process::exit(2); }
        return;
    }
'''
assert s.count(anchor)==1
s=s.replace(anchor,probe+anchor)
p.write_bytes(s.encode('utf-8'))
print('Installed opt-in release executable AI verification; normal startup unchanged.')
