
#[cfg(test)]
mod reader22 {
    use super::ranked_line22 as read;
    #[test]
    fn backwards_compatible() {
        let mut limit=120;
        assert!(read("[0,[],[]]",0,&mut limit).unwrap().is_none());
        assert!(read("[120,[],[]]",120,&mut limit).is_err());
    }
    #[test]
    fn accept_single_final_marker() {
        let mut limit=0;
        let marker=serde_json::json!({"Winner":1,"Ticks":12800,"Hash":"a".repeat(64)}).to_string();
        assert_eq!(read(&marker,12760,&mut limit).unwrap(),Some((1,"a".repeat(64))));
        assert_eq!(limit,12800);
        assert!(read(&marker,12760,&mut limit).is_err());
        assert!(read("[12799,[],[]]",12799,&mut limit).unwrap().is_none());
    }
    #[test]
    fn bad_marker() {
        for (t,n,w,len) in [(0,0,1,64),(10,9,1,64),(0,41,1,64),(503999,504001,1,64),(1,3,3,64),(1,3,1,63)] {
            let mut limit=0;
            let marker=serde_json::json!({"Winner":w,"Ticks":n,"Hash":"b".repeat(len)}).to_string();
            assert!(read(&marker,t,&mut limit).is_err());
            assert_eq!(limit,0);
        }
    }
}
