using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Text;
class Pair35 {
 static readonly string root=AppDomain.CurrentDomain.BaseDirectory;
 static string dir,src;
 static bool check;
 static Process Start(string name,string args,int seat){
  var p=new ProcessStartInfo(Path.Combine(name=="server.exe"?Path.Combine(root,"Game"):root,name),args){UseShellExecute=false,WorkingDirectory=dir,CreateNoWindow=true};
  if(seat>0){p.WorkingDirectory=Path.Combine(dir,seat.ToString());Directory.CreateDirectory(p.WorkingDirectory);}
  p.EnvironmentVariables["OT11_HOST"]="127.0.0.1:18762";
  p.EnvironmentVariables["OT11_CA"]=Path.Combine(dir,"cert.pem");
  p.EnvironmentVariables["OT33_PAIR"]="1";
  p.EnvironmentVariables["OT33_SEAT"]=seat.ToString();
  p.EnvironmentVariables["OT35_RUN"]=dir;
  p.EnvironmentVariables["OT13_SOURCE"]=src;
  return Process.Start(p);
 }
 [STAThread] public static int Main(string[] args){
  if(Array.IndexOf(args,"--seat")>=0){StoneLauncher.Main(args);return 0;}
  check=Array.IndexOf(args,"--check")>=0;
  bool tv=Array.IndexOf(args,"--tv")>=0;
  Process host=null;
  var seats=new List<Process>();
  try{
   src=root;
   if(!check){
    Application.EnableVisualStyles();
    using(var box=new OpenFileDialog{Title="FINAL-RC1 – wskaż Tzar.exe z oryginalnej gry",Filter="Oryginalny Tzar|Tzar.exe",CheckFileExists=true}){
     if(box.ShowDialog()!=DialogResult.OK)return 0;
     src=Path.GetDirectoryName(box.FileName);
    }
    if(!File.Exists(Path.Combine(src,"Tzar.exe")))throw new IOException("Wskaż oryginalny plik Tzar.exe.");
    // Keep the installation root for --source. GameAssets resolves its own archives.
    if(File.Exists(Path.Combine(src,"Packs","images.wdt")))
     Console.WriteLine("FINAL-RC1 - wykryto Packs\\images.wdt");
    else if(File.Exists(Path.Combine(src,"images.wdt")))
     Console.WriteLine("FINAL-RC1 - wykryto images.wdt obok Tzar.exe");
    else
     Console.WriteLine("FINAL-RC1 - weryfikacja archiwow przez silnik gry.");
   }
   dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","FINAL-RC1",DateTime.Now.ToString("yyyyMMdd-HHmmss")+"-"+Process.GetCurrentProcess().Id);
   Directory.CreateDirectory(dir);
   File.WriteAllText(Path.Combine(dir,"source13.txt"),src,new UTF8Encoding(false));
   host=Start("server.exe","-local10",0);
   for(int i=0;i<100&&!host.HasExited&&!File.Exists(Path.Combine(dir,"cert.pem"));i++)Thread.Sleep(100);
   Thread.Sleep(500);
   if(host.HasExited||!File.Exists(Path.Combine(dir,"cert.pem")))throw new Exception("Nie udało się uruchomić serwera. Zamknij inne lokalne testy na porcie 18762.");
   Console.WriteLine("FINAL-RC1  |  127.0.0.1  |  "+(tv?"2 + TV":"1v1"));
   Console.WriteLine("Logi: "+dir);
   for(int i=1;i<=(tv?3:2);i++){
    if(i>1)Thread.Sleep(2400);
    seats.Add(Start("OpenTzar-FINAL-RC1.exe","--seat"+(check?" --smoke30":""),i));
   }
   foreach(var p in seats){
    if(check&&!p.WaitForExit(85000)){p.Kill();throw new Exception("Timeout");}
    p.WaitForExit();
    if(p.ExitCode!=0)throw new Exception("Kod wyjścia launchera "+p.ExitCode);
   }
   if(check){
    for(int i=1;i<=seats.Count;i++){
     var d=Path.Combine(dir,i.ToString());
     if(File.Exists(Path.Combine(d,"FAIL30.txt")))throw new Exception(File.ReadAllText(Path.Combine(d,"FAIL30.txt")));
     if(!File.Exists(Path.Combine(d,"PASS30.txt")))throw new Exception("Brak wyniku "+i);
    }
    Console.WriteLine("PASS42 local profiles: "+seats.Count);
   }
   return 0;
  }catch(Exception e){
   Console.Error.WriteLine(e.Message);
   if(!check)MessageBox.Show(e.Message,"FINAL-RC1");
   return 1;
  }finally{if(host!=null&&!host.HasExited){host.Kill();host.WaitForExit();}}
 }
}
