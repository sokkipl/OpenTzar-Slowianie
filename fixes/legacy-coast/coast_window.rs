//! Visible and prewarmed coastal meshes for the legacy GL renderer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Bounds {
    pub fn from_vertices(origin: [f32; 2], vertices: &[[f32; 3]]) -> Self {
        let mut min = [f32::INFINITY; 2];
        let mut max = [f32::NEG_INFINITY; 2];
        for p in vertices {
            for axis in 0..2 {
                let x = origin[axis] + p[axis];
                min[axis] = min[axis].min(x);
                max[axis] = max[axis].max(x);
            }
        }
        Self { min, max }
    }

    pub fn viewport(center: [f32; 2], half_size: [f32; 2]) -> Self {
        // Include coast just beyond the edge before its first visible frame.
        let pad = 64.;
        Self {
            min: [center[0] - half_size[0] - pad, center[1] - half_size[1] - pad],
            max: [center[0] + half_size[0] + pad, center[1] + half_size[1] + pad],
        }
    }

    pub fn overlaps(self, other: Self) -> bool {
        (0..2).all(|axis| self.min[axis] <= other.max[axis] && other.min[axis] <= self.max[axis])
    }
}

pub fn needs_tick(bounds: Bounds, viewport: Option<Bounds>, last_tick: Option<u64>, tick: u64) -> bool {
    last_tick != Some(tick) && viewport.is_none_or(|v| v.overlaps(bounds))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn padded_edges_and_negative_map_y() {
        let mesh = Bounds::from_vertices([1024., -1024.], &[[0., -32., 0.], [32., 0., 0.]]);
        assert_eq!(mesh, Bounds { min: [1024., -1056.], max: [1056., -1024.] });
        assert!(Bounds::viewport([960., -960.], [0., 0.]).overlaps(mesh));
        assert!(!Bounds::viewport([959., -960.], [0., 0.]).overlaps(mesh));
        assert!(!Bounds::viewport([960., -959.], [0., 0.]).overlaps(mesh));
    }

    #[test]
    fn offscreen_mesh_catches_up_on_pan_without_waiting_for_new_tick() {
        let mesh = Bounds { min: [2016., -2048.], max: [2048., -2016.] };
        let far = Bounds::viewport([512., -512.], [500., 380.]);
        let near = Bounds::viewport([1700., -1700.], [500., 380.]);
        assert!(!needs_tick(mesh, Some(far), Some(3), 9));
        assert!(needs_tick(mesh, Some(near), Some(3), 9));
        assert!(!needs_tick(mesh, Some(near), Some(9), 9));
        assert!(needs_tick(mesh, None, Some(3), 9));
        assert!(needs_tick(mesh, Some(near), None, 0));
    }
}
