using System;
using System.IO;
using System.Diagnostics;
using System.Windows.Forms;
static class PublicBeta {
 public static string ValidateRoute(string route){
  if(route=="lobby"||route=="tv"||route=="rank")return route;
  throw new ArgumentException("Nieznana zakładka multiplayer.");
 }
 public static string RouteFromEnvironment(){return ValidateRoute(Environment.GetEnvironmentVariable("OT_PUBLIC_PORTAL")??"lobby");}
 public static string Route(string[] args){
  string route="lobby";bool found=false;
  foreach(string a in args){
   if(a=="--public")continue;
   if(a.StartsWith("--portal=",StringComparison.Ordinal)&&!found){route=ValidateRoute(a.Substring(9));found=true;continue;}
   throw new ArgumentException("Nieprawidłowy parametr uruchomienia.");
  }
  return route;
 }
 static int TestRoutes(){
  if(Route(new[]{"--public"})!="lobby")return 11;
  foreach(string r in new[]{"lobby","tv","rank"})if(Route(new[]{"--public","--portal="+r})!=r)return 12;
  foreach(string[] bad in new[]{new[]{"--public","--portal=x"},new[]{"--public","--portal=tv","--portal=rank"},new[]{"--public","--bad"}}){
   try{Route(bad);return 13;}catch(ArgumentException){}
  }
  return 0;
 }
 public static int Run(string[] args){
  try{
   if(Array.IndexOf(args,"--public-pin-selftest")>=0){NativeDirect.Probe();return 0;}
   if(Array.IndexOf(args,"--selftest-direct-routes")>=0)return TestRoutes();
   string route=Route(args);
   Application.EnableVisualStyles();
   string src=Environment.GetEnvironmentVariable("OT13_SOURCE");
   if(String.IsNullOrEmpty(src)||!File.Exists(Path.Combine(src,"Tzar.exe"))){
    using(var box=new OpenFileDialog{Title="Wskaż oryginalny Tzar.exe",Filter="Oryginalny Tzar|Tzar.exe",CheckFileExists=true}){
     if(box.ShowDialog()!=DialogResult.OK)return 0;src=Path.GetDirectoryName(box.FileName);
    }
   }
   if(!File.Exists(Path.Combine(src,"Tzar.exe")))throw new IOException("Potrzebujesz oryginalnej gry Tzar.");
   // The direct library verifies TLS 1.3, the pinned CA and the fixed IP
   // before the lobby is started. No credentials sent by this probe.
   NativeDirect.Probe();
   string data=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","MultiPublicBeta");
   Directory.CreateDirectory(data);
   string run=Path.Combine(data,DateTime.UtcNow.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N"));
   Directory.CreateDirectory(run);
   Environment.SetEnvironmentVariable("OT11_HOST","89.25.136.208:18762");
   Environment.SetEnvironmentVariable("OT11_CA",null);
   Environment.SetEnvironmentVariable("OT33_SEAT","4");
   Environment.SetEnvironmentVariable("OT_MULTI_PROFILE","255");
   Environment.SetEnvironmentVariable("OT33_PAIR",null);
   Environment.SetEnvironmentVariable("OT35_RUN",run);
   Environment.SetEnvironmentVariable("OT13_SOURCE",src);
   Environment.SetEnvironmentVariable("OT_PUBLIC_BETA","1");
   Environment.SetEnvironmentVariable("OT_PUBLIC_PORTAL",route);
   var info=new ProcessStartInfo(Application.ExecutablePath,"--seat"){UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory};
   using(var child=Process.Start(info)){child.WaitForExit();return child.ExitCode;}
  }catch(Exception e){MessageBox.Show("Nie udało się uruchomić beta multiplayer. "+e.Message,"OpenTzar – multiplayer");return 1;}
 }
}
