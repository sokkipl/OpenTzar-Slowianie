package main
import("encoding/json";"net";"fmt";"time";"reflect")
func selftest()error{
 s,e:=net.Listen("tcp4","127.0.0.1:0");if e!=nil{return e}
 defer s.Close()
 go serve(s)
 for n:=2;n<=8;n+=2{
  cs:=make([]net.Conn,n)
  ds:=make([]*json.Decoder,n)
  slots:=map[int]bool{}
  seed:=0
  for i:=range cs{
   c,e:=net.DialTimeout("tcp4",s.Addr().String(),time.Second);if e!=nil{return e}
   defer c.Close()
   c.SetDeadline(time.Now().Add(15*time.Second))
   cs[i]=c;ds[i]=json.NewDecoder(c)
   if e=json.NewEncoder(c).Encode([]any{"OT176-02",n/2});e!=nil{return e}
  }
  for _,d:=range ds{
   var start [3]int
   if e=d.Decode(&start);e!=nil{return e}
   if start[1]!=n||start[2]<1||start[2]>n||slots[start[2]]||start[0]<1||(seed!=0&&start[0]!=seed){return fmt.Errorf("start %v",start)}
   seed=start[0];slots[start[2]]=true
  }
  for k:=0;k<=20;k++{
   for i,c:=range cs{
    h:="same";if k==20&&i==0{h="other"}
    if e=json.NewEncoder(c).Encode([]any{k,h,[]any{map[string]int{"client":i}}});e!=nil{return e}
   }
   var ref []any
   for _,d:=range ds{
    var m []any
    if e=d.Decode(&m);e!=nil{return e}
    if ref!=nil&&!reflect.DeepEqual(ref,m){return fmt.Errorf("different results")}
    ref=m
    if k==20{if m[0]!=float64(-1){return fmt.Errorf("expected desync")};continue}
    if m[0]!=float64(k)||len(m[1].([]any))!=n{return fmt.Errorf("batch %v",m)}
    for j,x:=range m[1].([]any){if x.([]any)[0]!=float64(j+1){return fmt.Errorf("slot order")}}
   }
  }
  fmt.Printf("OK %dv%d, 20 steps and desync detection\n",n/2,n/2)
 }
 return nil
}
