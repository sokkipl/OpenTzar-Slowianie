//! An update with a different extent or sampling state is never a no-op.
pub fn same_pixels(
    previous: Option<&[u8]>,
    next: Option<&[u8]>,
    same_extent: bool,
    same_sampling: bool,
) -> bool {
    same_extent && same_sampling && previous.is_some() && previous == next
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unchanged_bytes_only_skip_with_matching_extent_and_sampling() {
        let p = Some([255, 0, 0, 255].as_slice());
        assert!(same_pixels(p, p, true, true));
        assert!(!same_pixels(p, p, false, true));
        assert!(!same_pixels(p, p, true, false));
        assert!(!same_pixels(p, Some(&[255, 255, 0, 255]), true, true));
        assert!(!same_pixels(None, None, true, true));
    }
}
