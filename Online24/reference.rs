    // Generate real orders, periodic state checks and a final verdict once per
    // format. Protocol clients later replay these without running 80 worlds.
    if review && h["Reference24"]==true {
        let mut views=online::Views::default();
        let ticks=h["Ticks"].as_u64().unwrap();
        let mut pending=std::collections::BTreeMap::new();
        let mut winner=0;
        for t in 0..ticks {
            if t%20==0 {
                let mut digest=blake3::Hasher::new();
                for o in &m.objects {
                    digest.update(&[o.owner]);
                    for v in [o.id,o.x,o.y,o.health,o.class as u16]{digest.update(&v.to_le_bytes());}
                }
                for k in &m.kingdoms{for r in k.resources{digest.update(&r.to_le_bytes());}}
                println!("CHECK24 {} {}",t,digest.finalize().to_hex());
            }
            let me=(t%100) as usize;
            if me<count && t+8<ticks {
                let slot=me as u8+1;
                let step=t as usize;
                let mut batch=vec![];
                /* ORDERS24 */
                if !batch.is_empty() {
                    println!("SEND24 {} {} {}",t,slot,serde_json::to_string(&batch).unwrap());
                    pending.insert(t+8,batch.into_iter().map(|r|(slot,r)).collect::<Vec<_>>());
                }
            }
            let mut status=vec![[0i64;4];count];
            if t+1==ticks {
                status[0][1]=23;
                let mut scores=[0u64;2];
                for i in 0..count{scores[i/n]+=sim.gameplay.score.get(&(i as u8+1)).copied().unwrap_or(0);}
                winner=if scores[0]<scores[1]{2}else{1};
            }
            online::advance14(&mut views,&mut sim,&mut m,&mut g,&lib,&c,t,1,pending.remove(&t).unwrap_or_default(),&status);
        }
        let blows:usize=OT_BLOWS.iter().map(|x|x.load(std::sync::atomic::Ordering::Relaxed) as usize).sum();
        assert!(blows>0 && sim.gameplay.script.over.is_some() && pending.is_empty());
        println!("END24 {} {} {}",winner,blake3::hash(&online::final14(&sim,&m).unwrap()).to_hex(),blows);
        return
    }
