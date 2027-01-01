from pathlib import Path
import hashlib,sys
p=Path(sys.argv[1])
raw=p.read_bytes()
assert hashlib.sha256(raw).hexdigest()=="88b960fcbffa27491e331686be3b58af38ca6f1dd5b1a08bf8d5e69de2eacfbc"
s=raw.decode('utf-8-sig')
def edit(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b)
edit('const string LauncherVersion="0.26";','const string LauncherVersion="0.27";')
edit('string newer=Path.Combine(probe,"0.27","OpenTzarLauncher.exe");','string newer=Path.Combine(probe,"0.28","OpenTzarLauncher.exe");')
edit('IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.27")','IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.28")')
edit('form.launcherRemote=new LauncherRelease{version="0.27"};','form.launcherRemote=new LauncherRelease{version="0.28"};')
a=s.index(' // Multiplayer remains disabled until')
b=s.index(' static readonly Color Ink=',a)
s=s[:a]+''' // The stable game stays untouched. The public beta is a separately verified installation.
 RectangleF MultiplayerPendingBounds(){return L(626,576,400,40);}
 void PaintMultiplayerPending(Graphics g){
  ActionButton(g,626,576,400,40,"MULTIPLAYER – BETA",20,RunMultiBeta);
 }
 public class BetaRelease {public string url,sha256;public Dictionary<string,string> files;}
 static BetaRelease ReadBeta(){
  using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("multi.beta")){
   if(stream==null)throw new IOException("Brak manifestu wersji beta.");
   using(var reader=new StreamReader(stream)){
    var m=Json.Deserialize<BetaRelease>(reader.ReadToEnd());
    if(m==null||m.url!=Prefix+"multi-beta-public-channel/OpenTzar_MULTI_BETA_20270101_Windows_x64.zip"||!HashOK(m.sha256)||m.files==null||m.files.Count>1600||!m.files.ContainsKey("OpenTzar-FINAL-RC1.exe"))throw new IOException("Nieprawidłowy manifest beta.");
    var keys=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    foreach(var kv in m.files){Safe(Game,kv.Key);if(!HashOK(kv.Value)||!keys.Add(kv.Key))throw new IOException("Nieprawidłowy plik beta.");}
    return m;
   }
  }
 }
 static bool VerifiedBeta(string dir,BetaRelease m){
  if(!Directory.Exists(dir))return false;
  try{return m.files.All(kv=>Match(Safe(dir,kv.Key),kv.Value));}catch{return false;}
 }
 Process multiBetaProcess;
 void LaunchMultiBeta(){
  if(multiBetaProcess!=null&&!multiBetaProcess.HasExited)throw new IOException("Multiplayer jest już uruchomiony.");
  var m=ReadBeta();
  string parent=Path.Combine(Root,"MultiBeta"),dir=Path.Combine(parent,m.sha256.Substring(0,16));
  Directory.CreateDirectory(parent);
  if(!VerifiedBeta(dir,m)){
   var stage=Path.Combine(parent,"stage-"+Guid.NewGuid().ToString("N"));
   Directory.CreateDirectory(stage);
   var zip=stage+".zip";
   try{
    Say("Pobieranie publicznej wersji beta multiplayer...");
    using(var c=Client())c.DownloadFile(m.url,zip);
    if(!Match(zip,m.sha256))throw new IOException("Nieprawidłowa suma paczki beta.");
    CheckDownloaded(zip,m.url);
    using(var a=ZipFile.OpenRead(zip)){
     var seen=new HashSet<string>(StringComparer.Ordinal);
     long total=0,max=2000000000;
     foreach(var e in a.Entries){
      if(String.IsNullOrEmpty(e.Name))continue;
      string n=e.FullName;
      if(!m.files.ContainsKey(n)||!seen.Add(n)||e.Length<0||e.Length>max-total)throw new IOException("Nieprawidłowa zawartość beta.");
      total+=e.Length;
      string dst=Safe(stage,n);Directory.CreateDirectory(Path.GetDirectoryName(dst));e.ExtractToFile(dst,false);
      if(!Match(dst,m.files[n]))throw new IOException("Uszkodzony plik beta: "+n);
      if(n.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)||n.EndsWith(".dll",StringComparison.OrdinalIgnoreCase))CheckDownloaded(dst,m.url);
     }
     if(seen.Count!=m.files.Count)throw new IOException("Niepełna paczka beta.");
    }
    if(!VerifiedBeta(stage,m))throw new IOException("Weryfikacja beta nie powiodła się.");
    if(Directory.Exists(dir))Directory.Move(dir,dir+".old-"+Guid.NewGuid().ToString("N"));
    Directory.Move(stage,dir);
   }finally{if(File.Exists(zip))File.Delete(zip);if(Directory.Exists(stage))Remove(stage);}
  }
  var p=new ProcessStartInfo(Safe(dir,"OpenTzar-FINAL-RC1.exe"),"--public"){UseShellExecute=false,WorkingDirectory=dir};
  if(Original(prefs.path))p.EnvironmentVariables["OT13_SOURCE"]=Path.GetFullPath(prefs.path);
  else p.EnvironmentVariables.Remove("OT13_SOURCE");
  multiBetaProcess=Process.Start(p);
  Say("Multiplayer beta uruchomiony. Użyj konta testowego.");
 }
 async void RunMultiBeta(){await Job(LaunchMultiBeta);}
''' + s[b:]
edit('''       var pending=form.MultiplayerPendingBounds();
       if(!form.L(400,494,846,855-494).Contains(pending)||form.hits.Any(h=>h.r.IntersectsWith(pending)||h.name.IndexOf("multiplayer",StringComparison.OrdinalIgnoreCase)>=0))
        throw new IOException("Multiplayer placeholder overlaps a control or is interactive");''','''       var pending=form.MultiplayerPendingBounds();
       var multi=form.hits.Single(h=>h.name=="MULTIPLAYER – BETA");
       if(!form.L(400,494,846,855-494).Contains(pending)||multi.r!=pending||form.hits.Any(h=>h!=multi&&h.r.IntersectsWith(pending)))
        throw new IOException("Multiplayer action overlaps another control or is missing");
       ReadBeta();''')
Path('multi_beta/Launcher27.cs').write_text(s,encoding='utf-8-sig')
