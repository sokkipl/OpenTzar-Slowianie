//! Geometry for grouping purely visual terrain decorations.
pub fn chunk(footprint: [f32; 4]) -> (i32, i32) {
    // Top-left of the cell. 16 tiles per bucket, 32 world units per tile.
    ((footprint[0] / 512.).floor() as i32, (-(footprint[1] + footprint[3]) / 512.).floor() as i32)
}

pub fn sprite_rect(top_left: [f32; 2], size: [f32; 2]) -> [f32; 4] {
    [top_left[0], top_left[1] - size[1], top_left[0] + size[0], top_left[1]]
}

pub fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

pub fn intersects(rect: [f32; 4], min: [f32; 2], max: [f32; 2]) -> bool {
    rect[0] <= max[0] && rect[1] <= max[1] && min[0] <= rect[2] && min[1] <= rect[3]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tree_and_shadow_cross_the_chunk_edge_without_popping() {
        let footprint = [512., -544., 32., 32.];
        assert_eq!(chunk(footprint), (1, 1));
        let tree = sprite_rect([480., -416.], [96., 128.]);
        let shadow = sprite_rect([512., -480.], [140., 48.]);
        let r = union(tree, shadow);
        assert_eq!(r, [480., -544., 652., -416.]);
        assert!(intersects(r, [400., -500.], [480., -450.]));
        assert!(intersects(r, [640., -490.], [712., -480.]));
        assert!(!intersects(r, [400., -500.], [479., -450.]));
        assert!(!intersects(r, [500., -700.], [700., -545.]));
    }
}
