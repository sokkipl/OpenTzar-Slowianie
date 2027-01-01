using System;
using System.IO;
using System.Diagnostics;
using System.Net.Sockets;
using System.Net.Security;
using System.Security.Authentication;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Windows.Forms;
using System.Linq;

static class PublicBeta {
 const string Host="89.25.136.208";
 const int Port=18762;
 const string Pin="b5c168d22ac428ff15c743b963511242d7872935a66f9b61945e27b2337bf800";
 static string Hex(byte[] b){return BitConverter.ToString(b).Replace("-","").ToLowerInvariant();}
 static bool Pinned(X509Certificate certificate) {
  if(certificate==null)return false;
  using(var cert=new X509Certificate2(certificate))
  using(var sha=SHA256.Create()){
   var now=DateTime.UtcNow;
   return now>=cert.NotBefore.ToUniversalTime()&&now<=cert.NotAfter.ToUniversalTime()&&Hex(sha.ComputeHash(cert.RawData))==Pin;
  }
 }
 static string ServerCertificate(){
  byte[] der=null;
  using(var tcp=new TcpClient()){
   var connect=tcp.BeginConnect(Host,Port,null,null);
   using(var wait=connect.AsyncWaitHandle){if(!wait.WaitOne(8000))throw new IOException("Serwer testowy nie odpowiada.");}
   tcp.EndConnect(connect);tcp.ReceiveTimeout=8000;tcp.SendTimeout=8000;
   using(var tls=new SslStream(tcp.GetStream(),false,(s,c,ch,e)=>{
    if(!Pinned(c))return false;
    der=c.GetRawCertData();return true;
   })){
    tls.ReadTimeout=8000;tls.WriteTimeout=8000;
    tls.AuthenticateAsClient(Host,null,SslProtocols.Tls12,false);
    if(der==null)throw new IOException("Brak potwierdzonego certyfikatu.");
   }
  }
  return "-----BEGIN CERTIFICATE-----\r\n"+Convert.ToBase64String(der,Base64FormattingOptions.InsertLineBreaks)+"\r\n-----END CERTIFICATE-----\r\n";
 }
 public static int Run(string[] args){
  try{
   if(args.Contains("--public-pin-selftest"))return Pinned(null)?1:0;
   Application.EnableVisualStyles();
   string src=Environment.GetEnvironmentVariable("OT13_SOURCE");
   if(String.IsNullOrEmpty(src)||!File.Exists(Path.Combine(src,"Tzar.exe"))){
    using(var box=new OpenFileDialog{Title="Wskaż oryginalny Tzar.exe",Filter="Oryginalny Tzar|Tzar.exe",CheckFileExists=true}){
     if(box.ShowDialog()!=DialogResult.OK)return 0;
     src=Path.GetDirectoryName(box.FileName);
    }
   }
   if(!File.Exists(Path.Combine(src,"Tzar.exe")))throw new IOException("Potrzebujesz oryginalnej gry Tzar.");
   string data=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","MultiPublicBeta");
   Directory.CreateDirectory(data);
   string run=Path.Combine(data,DateTime.UtcNow.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N"));
   Directory.CreateDirectory(run);
   string cert=Path.Combine(run,"cert.pem");
   File.WriteAllText(cert,ServerCertificate(),Encoding.ASCII);
   Environment.SetEnvironmentVariable("OT11_HOST",Host+":"+Port);
   Environment.SetEnvironmentVariable("OT11_CA",cert);
   Environment.SetEnvironmentVariable("OT33_SEAT","4");
   Environment.SetEnvironmentVariable("OT_MULTI_PROFILE","255");
   Environment.SetEnvironmentVariable("OT33_PAIR",null);
   Environment.SetEnvironmentVariable("OT35_RUN",run);
   Environment.SetEnvironmentVariable("OT13_SOURCE",src);
   Environment.SetEnvironmentVariable("OT_PUBLIC_BETA","1");
   var info=new ProcessStartInfo(Application.ExecutablePath,"--seat"){UseShellExecute=false,WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory};
   using(var child=Process.Start(info)){child.WaitForExit();return child.ExitCode;}
  }catch(Exception e){MessageBox.Show("Nie udało się uruchomić beta multiplayer. "+e.Message,"OpenTzar – multiplayer");return 1;}
 }
}
