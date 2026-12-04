use super::tests::{request, setup};
use super::*;

fn run(case: &str) {
    let (c, lib, mut m, mut g, mut sim) = setup(1);
    for (i, y) in [19, 20, 21].into_iter().enumerate() {
        m.objects[i + 1].x = 18;
        m.objects[i + 1].y = y;
    }
    for y in 0..g.side {
        for x in 0..g.side {
            let blocked = match case {
                "forest" => (24..=27).contains(&x) && (17..=23).contains(&y),
                "passage" | "stationary" => (23..=28).contains(&x) && y != 20,
                "sealed" => {
                    (31..=37).contains(&x)
                        && (17..=23).contains(&y)
                        && (x == 31 || x == 37 || y == 17 || y == 23)
                }
                _ => false,
            };
            if blocked {
                g.cells[y * g.side + x] |= (lib.trunks as u16 + 2) << 11;
            }
        }
    }
    if case == "stationary" {
        for x in 24..=26 {
            new_unit(&mut sim, &mut m, &lib, class::PEON, 1, 1, [x, 20]).unwrap();
        }
    }
    movement::refresh(&mut sim, &m, &g, &lib);
    let order = |name, p| request(name, vec![1, 2, 3], p, None);
    let destination = match case {
        "southeast" => [34, 34],
        "southwest" => [4, 34],
        _ => [34, 20],
    };
    issue(&mut sim, &mut m, &g, &lib, &c, &order("context", destination)).unwrap();
    let mut stood = Vec::new();
    let mut seen = [false; 3];
    let mut bad = Vec::new();
    let mut spread = 0;
    for tick in 0..1600 {
        if tick == 30 && matches!(case, "stop" | "replace") {
            issue(
                &mut sim,
                &mut m,
                &g,
                &lib,
                &c,
                &order(if case == "stop" { "stop" } else { "context" }, [12, 28]),
            )
            .unwrap();
            stood = m.objects[1..4].iter().map(|o| [o.x, o.y]).collect();
            assert!(
                sim.gameplay.actors[1..4]
                    .iter()
                    .all(|a| a.path.is_empty() && a.movement.is_none())
            );
        }
        advance(
            &mut sim,
            &mut m,
            &mut g,
            &lib,
            &c,
            Duration::from_millis(TICK_MS),
            10,
            false,
        );
        for i in 1..=3 {
            let a = &sim.gameplay.actors[i];
            if !seen[i - 1] && !a.path.is_empty() {
                seen[i - 1] = true;
                let mut p = [18, 18 + i as u16];
                for &q in &a.path {
                    if tree_at(&g, &lib, q)
                        || (p[0] != q[0]
                            && p[1] != q[1]
                            && (tree_at(&g, &lib, [p[0], q[1]]) || tree_at(&g, &lib, [q[0], p[1]])))
                    {
                        bad.push((i, p, q));
                        break;
                    }
                    p = q;
                }
            }
            for b in &m.objects[1..4] {
                spread = spread.max(
                    m.objects[i]
                        .x
                        .abs_diff(b.x)
                        .max(m.objects[i].y.abs_diff(b.y)),
                );
            }
        }
    }
    let ends: Vec<_> = m.objects[1..4].iter().map(|o| [o.x, o.y]).collect();
    let near = |q: [u16; 2]| {
        ends.iter()
            .all(|p| p[0].abs_diff(q[0]).max(p[1].abs_diff(q[1])) <= 2)
    };
    eprintln!("{case} ends={ends:?} spread={spread} first_path_errors={bad:?}");
    assert_eq!(ends.iter().collect::<BTreeSet<_>>().len(), 3);
    assert!(
        sim.gameplay.actors[1..4]
            .iter()
            .all(|a| a.intent.is_none() && a.path.is_empty())
    );
    assert!(bad.is_empty());
    match case {
        "stationary" => assert!(ends.iter().all(|p| p[0] < 24)),
        "sealed" => assert!(!near([34, 20])),
        "stop" => assert_eq!(ends, stood),
        "replace" => assert!(near([12, 28])),
        _ => assert!(near(destination)),
    }
    if matches!(case, "open" | "southeast" | "southwest") {
        assert!(spread <= 3);
    }
}

macro_rules! movement_cases { ($($case:ident),*) => { $(
    #[test] #[ignore="Requires original game archives"] fn $case(){run(stringify!($case));}
)* }; }
movement_cases!(open, southeast, southwest, forest, passage, stationary, sealed, stop, replace);

#[test]
#[ignore = "Requires original game archives"]
fn recruitment() {
    let (c, lib, mut m, mut g, mut sim) = setup(1);
    for n in 1..=3 {
        issue(
            &mut sim,
            &mut m,
            &g,
            &lib,
            &c,
            &Request::command("e_peon", vec![0]),
        )
        .unwrap();
        assert_eq!(sim.gameplay.actors[0].jobs.len(), n);
    }
    for _ in 0..2400 {
        advance(
            &mut sim,
            &mut m,
            &mut g,
            &lib,
            &c,
            Duration::from_millis(TICK_MS),
            10,
            false,
        );
        if sim.gameplay.actors[0].jobs.is_empty() {
            break;
        }
    }
    assert!(sim.gameplay.actors[0].jobs.is_empty());
    assert_eq!(
        m.objects.iter().filter(|o| o.class == class::PEON).count(),
        6
    );
}

#[test]
#[ignore = "Requires original archives and OT_WMP_TEST_MAP"]
fn saved_map() {
    let path = std::env::var_os("OT_WMP_TEST_MAP").unwrap();
    let container = crate::hpfs::Container::from_bytes(std::fs::read(path).unwrap()).unwrap();
    let header = &container
        .entries
        .iter()
        .find(|e| e.name.to_lowercase().ends_with(".header"))
        .unwrap()
        .name;
    let mut g = MapGrid::read(&container, header).unwrap();
    let mut m = MissionWorld::read(&container, &g).unwrap();
    let biome = crate::terrain::biome_of(&container.get(header).unwrap()).unwrap();
    let assets = crate::assets::GameAssets::open(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap(),
    )
    .unwrap();
    let c = Catalog::load(&assets).unwrap();
    let lib = ObjectLibrary::load(&assets, &biome).unwrap();
    let mut sim = Simulation::new(&m, &lib, g.side, &biome);
    let ids: Vec<_> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.class == class::PEON && o.owner == 1)
        .take(3)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ids.len(), 3);
    let dest = [19, 2];
    issue(
        &mut sim,
        &mut m,
        &g,
        &lib,
        &c,
        &request("context", ids.clone(), dest, None),
    )
    .unwrap();
    for _ in 0..1200 {
        advance(
            &mut sim,
            &mut m,
            &mut g,
            &lib,
            &c,
            Duration::from_millis(TICK_MS),
            10,
            false,
        );
        if ids.iter().all(|&i| sim.gameplay.actors[i].intent.is_none()) {
            break;
        }
    }
    let ends: BTreeSet<_> = ids
        .iter()
        .map(|&i| [m.objects[i].x, m.objects[i].y])
        .collect();
    eprintln!("saved_map ends={ends:?}");
    assert_eq!(ends.len(), 3);
    assert!(
        ends.iter()
            .all(|p| p[0].abs_diff(dest[0]).max(p[1].abs_diff(dest[1])) <= 3)
    );
}
