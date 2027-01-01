using System;
using System.IO;
using System.Diagnostics;
using System.Windows.Forms;
static class PublicBeta {
 public static int Run(string[] args){
  try{
   if(Array.IndexOf(args,"--public-pin-selftest")>=0){NativeDirect.Probe();return 0;}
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
   var info=new ProcessStartInfo(Application.ExecutablePath,"--seat"){UseShellExecute=false,WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory};
   using(var child=Process.Start(info)){child.WaitForExit();return child.ExitCode;}
  }catch(Exception e){MessageBox.Show("Nie udało się uruchomić beta multiplayer. "+e.Message,"OpenTzar – multiplayer");return 1;}
 }
}
