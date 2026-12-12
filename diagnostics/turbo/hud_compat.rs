
// Some installations provide a differently sized 1024 sheet. Build the
// missing bands from the same side of the validated local 800 sheet.
// Keep the two outer portions and the bottom border pixel-for-pixel.
fn compatible_panel(tall: Option<Bitmap>, base: &Bitmap, left: bool) -> Bitmap {
    if let Some(b) = tall && (b.width,b.height) == (1024,768) {
        return b;
    }
    debug_assert_eq!((base.width,base.height),(800,600));
    let mut rgba=Vec::with_capacity(1024*768*4);
    let anchor = if left { 640 } else { 460 };
    for y in 0..768usize {
        let sy=match y {
            0..560 => y,
            560..728 => 559 - (y-560)%8,
            _ => y-168,
        };
        for x in 0..1024usize {
            let sx=if x<anchor {x} else if x>=anchor+224 {x-224}
                else {anchor+(x-anchor)%32};
            let at=(sy*800+sx)*4;
            rgba.extend_from_slice(&base.rgba[at..at+4]);
        }
    }
    Bitmap{width:1024,height:768,rgba}
}

#[cfg(test)]
#[test]
fn turbo_panel_compatibility() {
    let mut base=Bitmap{width:800,height:600,rgba:vec![0;800*600*4]};
    for (i,p) in base.rgba.chunks_exact_mut(4).enumerate() {
        p.copy_from_slice(&(i as u32).to_le_bytes());
    }
    for left in [false,true] {
        let out=compatible_panel(Some(base.clone()),&base,left);
        assert_eq!(out.rgba.len(),1024*768*4);
        for (x,y) in [(0,0),(799,0),(0,599),(799,599)] {
            let a=(800*y+x)*4;
            let b=(1024*(if y==0 {0} else {767})+if x==0 {0} else {1023})*4;
            assert_eq!(out.rgba[b..b+4],base.rgba[a..a+4]);
        }
        let mut valid=out.clone();
        valid.rgba.fill(11);
        assert_eq!(compatible_panel(Some(valid.clone()),&base,left).rgba,valid.rgba);
    }
}
