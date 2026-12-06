
#[cfg(test)]
mod formation_terrain_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND};

    fn flat() -> Cells {
        Cells { side: 24, word: vec![LAND; 24*24], trunks: 0, marks: vec![] }
    }

    #[test]
    fn formation_shifts_without_claiming_bridge_or_occupied_cells() {
        let mut cells = flat();
        let click = [12,12];
        cells.set(click, BRIDGE, true);
        cells.set([12,11], OCCUPIED[1], true);
        let starts = vec![false; cells.word.len()];
        let depth = collect_fields(&cells, click, &starts, 5, 6).1;
        let targets = formation_fields(&cells, click, &starts, &depth, [0,-1],
            &[[-2,0],[-1,0],[0,0],[1,0],[2,0]]).unwrap();
        assert_eq!(targets.len(), 5);
        assert!(targets.iter().all(|&p| parking(&cells,p) && cells.free(1,p)));
        assert!(targets.windows(2).all(|w| w[0][1] == w[1][1] && w[0][0]+1 == w[1][0]));
    }

    #[test]
    fn formation_does_not_stop_inside_narrow_corridor_and_can_reform_beyond_it() {
        let mut cells = flat();
        for x in 7..=16 { for y in 0..24 {
            if y != 12 { cells.set([x,y], BLOCKED, true); }
        }}
        let mut starts = vec![false; cells.word.len()];
        starts[cells.index([5,12])] = true;
        let slots = [[-1,0],[0,0],[1,0]];
        let click = [12,12];
        let depth = collect_fields(&cells, click, &starts, 3, 5).1;
        assert!(formation_fields(&cells, click, &starts, &depth, [1,0], &slots).is_none());
        let release = [20,12];
        let depth = collect_fields(&cells, release, &starts, 3, 5).1;
        assert_ne!(depth[cells.index([5,12])], u32::MAX);
        assert_eq!(formation_fields(&cells, release, &starts, &depth, [1,0], &slots).unwrap(),
            [[20,11],[20,12],[20,13]]);
    }

    #[test]
    fn formation_cannot_put_units_across_a_sealed_wall() {
        let mut cells = flat();
        for y in 0..24 { cells.set([12,y], BLOCKED, true); }
        let click = [11,12];
        let starts = vec![false; cells.word.len()];
        let depth = collect_fields(&cells, click, &starts, 2, 8).1;
        let result = formation_fields(&cells, click, &starts, &depth, [0,1], &[[-5,0],[5,0]]);
        assert!(result.is_none());
    }
}
