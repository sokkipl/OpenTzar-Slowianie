package main
import(
 "crypto/rand"
 "crypto/sha256"
 "crypto/subtle"
 "crypto/tls"
 "crypto/x509"
 "encoding/json"
 "fmt"
 "math/big"
 "net"
 "net/mail"
 "net/smtp"
 "os"
 "strings"
 "time"
)
type challenge struct{ hash [32]byte; expires time.Time; tries int }
type session11 struct{ id string; expires time.Time }
var localMail bool
func address(s string)bool{
 a,e:=mail.ParseAddress(s)
 return e==nil&&a.Address==s&&len(s)<=254&&!strings.ContainsAny(s,"\r\n <>")&&strings.Contains(s,"@")
}
func deliver(to,op,code string)bool{
 if localMail{
  if !strings.HasSuffix(to,".test"){return false}
  b,_:=json.Marshal([]string{to,op,code})
  f,e:=os.OpenFile("skrzynka-testowa.txt",os.O_CREATE|os.O_APPEND|os.O_WRONLY,0600)
  if e!=nil{return false}
  _,e=f.Write(append(b,10));f.Close();return e==nil
 }
 addr:=os.Getenv("OT_SMTP_ADDR")
 host,_,e:=net.SplitHostPort(addr)
 from:=os.Getenv("OT_SMTP_FROM")
 if e!=nil||!address(from)||os.Getenv("OT_SMTP_USER")==""||os.Getenv("OT_SMTP_PASSWORD")==""{return false}
 cfg:=&tls.Config{ServerName:host,MinVersion:tls.VersionTLS12}
 if ca:=os.Getenv("OT_SMTP_CA");ca!=""{
  b,e:=os.ReadFile(ca);cfg.RootCAs=x509.NewCertPool()
  if e!=nil||!cfg.RootCAs.AppendCertsFromPEM(b){return false}
 }
 conn,e:=tls.DialWithDialer(&net.Dialer{Timeout:5*time.Second},"tcp",addr,cfg)
 if e!=nil{return false}
 defer conn.Close()
 conn.SetDeadline(time.Now().Add(7*time.Second))
 c,e:=smtp.NewClient(conn,host);if e!=nil{return false}
 defer c.Close()
 if c.Auth(smtp.PlainAuth("",os.Getenv("OT_SMTP_USER"),os.Getenv("OT_SMTP_PASSWORD"),host))!=nil||c.Mail(from)!=nil||c.Rcpt(to)!=nil{return false}
 w,e:=c.Data();if e!=nil{return false}
 subject:="Weryfikacja adresu";if op=="forgot"{subject="Zmiana hasla"}
 _,e=fmt.Fprintf(w,"From: %s\r\nTo: %s\r\nSubject: OpenTzar - %s\r\n\r\nKod: %s\r\nWazny 10 minut. Nie udostepniaj kodu. Jesli to nie Ty, zignoruj wiadomosc.\r\n",from,to,subject,code)
 return e==nil&&w.Close()==nil
}
func(h *hub)allow(key string,max int)bool{
 if time.Now().After(h.reset){h.attempts=map[string]int{};h.reset=time.Now().Add(time.Minute)}
 h.attempts[key]++
 return h.attempts[key]<=max
}
func(h *hub)issue(a login,ip string)bool{
 id:=strings.ToLower(a.Nick)
 if !nickRE.MatchString(a.Nick)||!address(a.Email){return false}
 h.Lock()
 defer h.Unlock()
 now:=time.Now()
 for k,v:=range h.codes{if now.After(v.expires){delete(h.codes,k)}}
 if !h.allow("mailip:"+ip,60)||!h.allow("mail:"+a.Email,3)||!h.allow("nick:"+id,3){return true}
 u,ok:=h.users[id]
 if a.Action=="forgot"&&(!ok||u.Email!=a.Email){return true}
 if a.Action=="verify"{
  if ok{return true}
  for _,v:=range h.users{if v.Email==a.Email{return true}}
 }
 n,e:=rand.Int(rand.Reader,big.NewInt(100000000));if e!=nil{return false}
 code:=fmt.Sprintf("%08d",n.Int64())
 k:=a.Action+"/"+id+"/"+a.Email
 v:=challenge{sha256.Sum256([]byte(code)),now.Add(10*time.Minute),5}
 h.codes[k]=v
 go func(){
  if !deliver(a.Email,a.Action,code){
   h.Lock();defer h.Unlock()
   if h.codes[k].hash==v.hash{delete(h.codes,k)}
   fmt.Fprintln(os.Stderr,"Mail transport unavailable")
  }
 }()
 return true
}
func(h *hub)consume(a login,id string)bool{
 op:="verify";if a.Action=="reset"{op="forgot"}
 k:=op+"/"+id+"/"+a.Email
 v,ok:=h.codes[k];delete(h.codes,k)
 if !ok||time.Now().After(v.expires){return false}
 input:=sha256.Sum256([]byte(a.Code))
 if subtle.ConstantTimeCompare(input[:],v.hash[:])!=1{
  v.tries--;if v.tries>0{h.codes[k]=v};return false
 }
 return true
}
