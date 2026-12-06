use super::*;

fn bare() -> (Catalog,ObjectLibrary) {
    (Catalog {
        orders: Ini::default(), menus: Ini::default(), trees: BTreeMap::new(), stats: BTreeMap::new(),
        technologies: Ini::default(), bonus: Ini::default(), heroes: Vec::new(), poplimit: Default::default(),
        notmanna: String::new(), notres: ["Gold".into(),"Stone".into(),"Food".into(),"Wood".into()],
        gateway_taken: String::new(), no_flag_room: String::new(), resadded: String::new(),
        ai: ai::script::Library::new(std::iter::empty::<(String,Vec<u8>)>(), vec![]),
    },ObjectLibrary {
        icons: Ini::default(), sounds: Ini::default(), attributes: Default::default(), images: Ini::default(),
        locale: Ini::default(), objects: BTreeMap::new(), trunks: 0, shrubs: 0, masks: BTreeMap::new(),
        frames: BTreeMap::new(), footprints: Default::default(),
    })
}

#[test]
fn formation_drill_all_four_civs_pay_once_and_unlock_on_completion() {
    let (c,lib) = bare();
    for civilization in 1..=4 {
        let guild = MapObject {
            id: 1, class: class::ACADEMY, owner: 1, civilization, health: 400, max_health: 400,
            x: 5, y: 5, ..Default::default()
        };
        let mut m = MissionWorld {
            objects: vec![guild, MapObject {id: 2, x: 10, y: 10, ..Default::default()}],
            kingdoms: vec![world::Kingdom { civilization, active: true, resources: [1000,51,52,53], ..Default::default() }],
            ..Default::default()
        };
        let mut sim = Simulation::new(&m,&lib,24,"grass");
        sync(&mut sim,&mut m,&lib);
        assert!(drill_guild(&m,&m.objects[0],true));
        assert!(!drill_guild(&m,&m.objects[0],false));
        assert!(start_drill(&mut sim,&mut m,&c,0,false).is_err());
        assert_eq!(m.kingdoms[0].resources,[1000,51,52,53]);
        m.kingdoms[0].resources[0]=999;
        assert!(start_drill(&mut sim,&mut m,&c,0,true).is_err());
        m.kingdoms[0].resources[0]=1000;
        start_drill(&mut sim,&mut m,&c,0,true).unwrap();
        assert_eq!(m.kingdoms[0].resources,[0,51,52,53]);
        assert!(drill_pending(&sim,&m,1));
        assert!(!knows_drill(&m,1));
        assert!(start_drill(&mut sim,&mut m,&c,0,true).is_err());
        assert_eq!(sim.gameplay.actors[0].jobs[0].total, 30_000);
        finish_research(&mut sim,&mut m,&lib,1,FORMATION_DRILL);
        finish_research(&mut sim,&mut m,&lib,1,FORMATION_DRILL);
        assert!(knows_drill(&m,1));
        assert_eq!(researches(&m,1),&[FORMATION_DRILL]);
        assert!(!knows_drill(&m,2));
    }
}
