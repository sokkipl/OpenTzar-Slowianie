//! Native terrain brush. The shape table and corner order match the
//! engine's random_map::encode. Untouched cells retain every original bit.
use crate::map::MapGrid;
type EditResult<T> = Result<T,&'static str>;
const SHAPES:[u16;16]=[15,6,10,2,12,4,8,0,13,5,9,1,11,3,7,15];

fn corners(v:u16)->EditResult<[u8;4]>{
    if v&0x400!=0{return Err("Najpierw usun klif");}
    let a=((v>>7)&7) as u8;let b=((v>>4)&7) as u8;
    if a==b{return Ok([a;4]);}
    let shape=v&15;
    let mask=(1..15).find(|&m|SHAPES[m]==shape).ok_or("Nieznany ksztalt przejscia terenu")?;
    Ok(std::array::from_fn(|i|if mask&(1<<(3-i))!=0{b}else{a}))
}
fn encode(v:[u8;4])->EditResult<u16>{
    let a=*v.iter().min().unwrap() as u16;
    let b=*v.iter().max().unwrap() as u16;
    if a==b{return Ok((a<<7)|(a<<4)|15);}
    if v.iter().any(|&x|x as u16!=a&&x as u16!=b){return Err("Trzy typy terenu na jednym polu; najpierw wyrownaj podloze");}
    let mask=v.iter().enumerate().fold(0usize,|m,(i,&x)|m|(((x as u16==b)as usize)<<(3-i)));
    Ok((a<<7)|(b<<4)|SHAPES[mask])
}
pub fn surface(g:&mut MapGrid,cell:[u16;2],kind:u8,radius:u8)->EditResult<Vec<usize>>{
    let n=g.side;
    if kind>7||radius>8||n==0||g.cells.len()!=n*n{return Err("Nieprawidlowy pedzel");}
    let (x,y)=(cell[0]as usize,cell[1]as usize);
    if x>=n||y>=n{return Err("Pole poza mapa");}
    let r=radius as usize;
    let (x0,y0)=(x.saturating_sub(r),y.saturating_sub(r));
    let (x1,y1)=((x+r+1).min(n),(y+r+1).min(n));
    let mut changes=Vec::new();
    for cy in y0.saturating_sub(1)..(y1+1).min(n){
        for cx in x0.saturating_sub(1)..(x1+1).min(n){
            let i=cy*n+cx;let old=g.cells[i];
            let mut v=corners(old)?;
            for (j,(vx,vy)) in [(cx,cy),(cx+1,cy),(cx+1,cy+1),(cx,cy+1)].into_iter().enumerate(){
                if vx>=x0&&vx<=x1&&vy>=y0&&vy<=y1{v[j]=kind;}
            }
            let new=encode(v)?;
            if corners(old)?!=v{
                if old&0xf800!=0{return Err("Najpierw usun drzewa z obszaru pedzla");}
                changes.push((i,new));
            }
        }
    }
    let indices=changes.iter().map(|(i,_)|*i).collect();
    for (i,v) in changes{g.cells[i]=v;}
    Ok(indices)
}
pub fn tree(g:&mut MapGrid,cell:[u16;2],image:u8)->EditResult<Vec<usize>>{
    let (x,y)=(cell[0]as usize,cell[1]as usize);
    if image>31||x>=g.side||y>=g.side{return Err("Nieprawidlowe drzewo lub pole");}
    let i=y*g.side+x;
    let old=*g.cells.get(i).ok_or("Nieprawidlowy teren")?;
    if image!=0{
        let v=corners(old)?;
        if v[0]==0||v.iter().any(|&c|c!=v[0]){return Err("Drzewo wymaga jednolitego ladu");}
    }
    let new=(old&0x07ff)|((image as u16)<<11);
    if old==new{return Ok(vec![]);}
    g.cells[i]=new;Ok(vec![i])
}
/// Square forest brush. Water, transitions and cliffs are left unchanged.
/// Existing trees are preserved when planting, and removed when erasing.
pub fn forest(g:&mut MapGrid,cell:[u16;2],image:u8,radius:u8)->EditResult<Vec<usize>>{
    let n=g.side;let (x,y)=(cell[0]as usize,cell[1]as usize);
    if image>31||radius>8||x>=n||y>=n||g.cells.len()!=n*n{return Err("Nieprawidłowy pędzel lasu");}
    if radius==0{return tree(g,cell,image);}
    let r=radius as usize;let mut changes=Vec::new();
    for cy in y.saturating_sub(r)..=(y+r).min(n-1){
        for cx in x.saturating_sub(r)..=(x+r).min(n-1){
            let i=cy*n+cx;let old=g.cells[i];
            if image==0{
                if old&0xf800!=0{changes.push((i,old&0x07ff));}
            }else if old&0xf800==0&&corners(old).is_ok_and(|v|v[0]!=0&&v.iter().all(|&c|c==v[0])){
                changes.push((i,old|((image as u16)<<11)));
            }
        }
    }
    let indices=changes.iter().map(|(i,_)|*i).collect();
    for (i,v) in changes{g.cells[i]=v;}
    Ok(indices)
}
pub fn cliff(g:&mut MapGrid,cell:[u16;2],frame:Option<u8>)->EditResult<Vec<usize>>{
    let (x,y)=(cell[0]as usize,cell[1]as usize);
    if x>=g.side||y>=g.side{return Err("Pole poza mapa");}
    let i=y*g.side+x;
    let old=*g.cells.get(i).ok_or("Nieprawidlowy teren")?;
    let a=(old>>7)&7;
    let new=if let Some(v)=frame{
        if v>=84||a==0||old&0xf800!=0{return Err("Klif wymaga wolnego ladu");}
        if old&0x400==0 && corners(old)?.iter().any(|&v|v as u16!=a){return Err("Klif wymaga jednolitego ladu");}
        0x400|(a<<7)|(((v/14)as u16)<<4)|(v%14)as u16
    }else{
        if old&0x400==0{return Ok(vec![]);}
        (old&0xf800)|(a<<7)|(a<<4)|15
    };
    if old==new{return Ok(vec![]);}
    g.cells[i]=new;Ok(vec![i])
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_terrain_brush_seam_and_atomic_failure(){
        let mut g=MapGrid{name:"map".into(),side:8,cells:vec![0x90;64]};
        assert_eq!(surface(&mut g,[3,3],0,0).unwrap().len(),9);
        assert_eq!(corners(g.cells[27]).unwrap(),[0;4]);
        for y in 0..8{for x in 0..8{
            let v=corners(g.cells[y*8+x]).unwrap();
            if x+1<8{let n=corners(g.cells[y*8+x+1]).unwrap();assert_eq!([v[1],v[2]],[n[0],n[3]]);}
            if y+1<8{let n=corners(g.cells[(y+1)*8+x]).unwrap();assert_eq!([v[3],v[2]],[n[0],n[1]]);}
        }}
        let before=g.cells.clone();
        assert!(surface(&mut g,[4,3],2,0).is_err());
        assert_eq!(g.cells,before);
        assert!(tree(&mut g,[3,3],5).is_err());
        assert_eq!(tree(&mut g,[0,0],5).unwrap(),vec![0]);
        assert_eq!(g.cells[0]>>11,5);
        assert_eq!(tree(&mut g,[0,0],0).unwrap(),vec![0]);
        assert_eq!(g.cells[0],before[0]);
    }
    #[test]
    fn editor_terrain_forest_brush(){
        let mut g=MapGrid{name:"map".into(),side:8,cells:vec![0x9f;64]};
        g.cells[0]=15;g.cells[1]=0x49f;g.cells[8]|=7<<11;
        let before=g.cells.clone();
        let indices=forest(&mut g,[0,0],5,1).unwrap();
        assert_eq!(indices,vec![9]);assert_eq!(g.cells[9]>>11,5);
        assert_eq!(g.cells[0],before[0]);assert_eq!(g.cells[1],before[1]);assert_eq!(g.cells[8],before[8]);
        assert_eq!(forest(&mut g,[0,0],0,1).unwrap(),vec![8,9]);
        assert_eq!(g.cells[8],0x9f);assert_eq!(g.cells[9],0x9f);
        let before=g.cells.clone();assert!(forest(&mut g,[9,0],5,1).is_err());assert_eq!(g.cells,before);
    }
    #[test]
    fn editor_terrain_roundtrip_native_shapes(){
        for m in 0..16usize{
            let v=std::array::from_fn(|i|if m&(1<<(3-i))!=0{4}else{1});
            assert_eq!(corners(encode(v).unwrap()).unwrap(),v);
        }
    }
}
