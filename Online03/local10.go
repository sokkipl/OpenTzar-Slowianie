package main

import (
 "crypto/ed25519"
 "crypto/rand"
 "crypto/x509"
 "encoding/pem"
 "math/big"
 "net"
 "os"
 "time"
 "log"
)
func local10(){
 if _,err:=os.Stat("cert.pem");os.IsNotExist(err){
  pub,priv,e:=ed25519.GenerateKey(rand.Reader);if e!=nil{log.Fatal(e)}
  now:=time.Now()
  c:=&x509.Certificate{SerialNumber:big.NewInt(1),NotBefore:now.Add(-time.Minute),NotAfter:now.Add(30*24*time.Hour),IPAddresses:[]net.IP{net.ParseIP("127.0.0.1")},KeyUsage:x509.KeyUsageDigitalSignature,ExtKeyUsage:[]x509.ExtKeyUsage{x509.ExtKeyUsageServerAuth}}
  der,e:=x509.CreateCertificate(rand.Reader,c,c,pub,priv);if e!=nil{log.Fatal(e)}
  k,e:=x509.MarshalPKCS8PrivateKey(priv);if e!=nil{log.Fatal(e)}
  write:=func(name,typ string,data []byte){
   f,e:=os.OpenFile(name,os.O_CREATE|os.O_EXCL|os.O_WRONLY,0600);if e!=nil{log.Fatal(e)}
   if e=pem.Encode(f,&pem.Block{Type:typ,Bytes:data});e!=nil{log.Fatal(e)}
   if e=f.Close();e!=nil{log.Fatal(e)}
  }
  write("key.pem","PRIVATE KEY",k)
  write("cert.pem","CERTIFICATE",der)
 }
 secure("127.0.0.1:18762","cert.pem","key.pem")
}
