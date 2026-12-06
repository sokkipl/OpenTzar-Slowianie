#[cfg(test)]
mod formation_ai_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND};

    #[test]
    fn formation_ai_selects_geometry_for_its_group_composition() {
        assert_eq!(ai_shape(7, 4, 8), Formation::Combined);
        assert_eq!(ai_shape(8, 0, 6), Formation::Wings);
        assert_eq!(ai_shape(0, 0, 5), Formation::Wedge);
        assert_eq!(ai_shape(0, 8, 0), Formation::Loose);
        assert_eq!(ai_shape(10, 5, 0), Formation::Line);
    }

    #[test]
    fn formation_ai_admits_matching_native_approach_only() {
        use super::super::ai::war::Approach;
        let mut a = Actor::default();
        let mut ap = Approach {
            place: 2, serial: 1, rect: [12;4], point: [14,15],
            radius: 24, step: 1, sector: None, due: 0,
        };
        a.intent = Some(Intent::Approach(ap));
        assert!(ai_formation_member(&a, [14,15]));
        assert!(!ai_formation_member(&a, [12,12]));
        a.move_target = Some((7, [0; 4]));
        assert!(!ai_formation_member(&a, [14,15]));
        a.move_target = None;
        ap.step = 3;
        a.intent = Some(Intent::Approach(ap));
        assert!(!ai_formation_member(&a, [14,15]));
        a.intent = Some(Intent::Move([14,15]));
        assert!(!ai_formation_member(&a, [14,15]));
    }

    #[test]
    fn formation_ai_shape_fits_beyond_a_gate_but_not_in_a_corridor() {
        let mut cells = Cells { side: 52, word: vec![LAND;52*52], trunks:0, marks:vec![] };
        for x in 17..=26 {
            for y in 0..52 {
                if y != 25 { cells.set([x,y], BLOCKED, true); }
            }
        }
        cells.set([20,25], GATEWAY, true);
        let mut starts = vec![false;cells.word.len()];
        starts[cells.index([10,25])] = true;
        let shape = formations::plan(ai_shape(7,4,8),7,4,8).unwrap().0;
        let target = [34,25];
        let depth = collect_fields(&cells,target,&starts,19,14).1;
        let slots = formation_fields(&cells,target,&starts,&depth,[1,0],&shape.slots).unwrap();
        assert_eq!(slots.len(), 19);
        assert!(slots.iter().all(|p| p[0] > 26));
        let target = [21,25];
        let depth = collect_fields(&cells,target,&starts,19,14).1;
        assert!(formation_fields(&cells,target,&starts,&depth,[1,0],&shape.slots).is_none());
    }
}
