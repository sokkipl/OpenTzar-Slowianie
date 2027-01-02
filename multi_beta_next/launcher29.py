from pathlib import Path
import hashlib,sys,json,re
m=json.loads(Path(sys.argv[2]).read_text(encoding='utf-8-sig'))
assert re.fullmatch(r'[0-9a-f]{64}',m['payloadId']) and re.fullmatch(r'[0-9a-f]{64}',m['files']['Game/OpenTzar.exe'])
assert 'OpenTzar-FINAL-RC2.exe' in m['files'] and 'opentzar_direct_transport.dll' in m['files']
raw=Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest()=="88b960fcbffa27491e331686be3b58af38ca6f1dd5b1a08bf8d5e69de2eacfbc"
s=raw.decode('utf-8-sig')
def edit(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b)
edit('const string LauncherVersion="0.26";','const string LauncherVersion="0.29";')
edit('string newer=Path.Combine(probe,"0.27","OpenTzarLauncher.exe");','string newer=Path.Combine(probe,"0.30","OpenTzarLauncher.exe");')
edit('IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.27")','IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.30")')
edit('form.launcherRemote=new LauncherRelease{version="0.27"};','form.launcherRemote=new LauncherRelease{version="0.30"};')
a=s.index(' // Multiplayer remains disabled until')
b=s.index(' static readonly Color Ink=',a)
s=s[:a]+''' // The separately reviewed MSI is opened through the browser with normal Windows
 // installation UI. No automatic unsigned MSI installation or trust-policy change.
 const string BetaMsiUrl=Prefix+"multi-beta-v0.29-open/OpenTzar_Multiplayer_Beta_0.29_Windows_x64.msi";
 const string BetaPayloadId="52ad8cfe71e2ee62603551f1f580e84247464505cfbab3579f35e829956d6143";
 RectangleF MultiplayerPendingBounds(){return L(626,576,400,40);}
 void PaintMultiplayerPending(Graphics g){
  ActionButton(g,626,576,400,40,"MULTIPLAYER – BETA",20,RunMultiBeta);
 }
 public class BetaRelease {public string payloadId,productCode;public Dictionary<string,string> files;}
 static BetaRelease ReadBeta(){
  using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("multi.beta")){
   if(stream==null)throw new IOException("Brak manifestu wersji beta.");
   using(var reader=new StreamReader(stream)){
    var m=Json.Deserialize<BetaRelease>(reader.ReadToEnd());
    if(m==null||m.payloadId!=BetaPayloadId||m.files==null||m.files.Count!=1292||!m.files.ContainsKey("OpenTzar-FINAL-RC2.exe")||!m.files.ContainsKey("opentzar_direct_transport.dll")||!m.files.ContainsKey("Game/OpenTzar.exe")||m.files["Game/OpenTzar.exe"]!="967fbe6eabf8f2a3708a449cc50999966403340234a7cc68ae01d3e35304e284")throw new IOException("Nieprawidłowy manifest beta.");
    var keys=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    foreach(var kv in m.files){Safe(Game,kv.Key);if(!HashOK(kv.Value)||!keys.Add(kv.Key)||String.Equals(Path.GetFileName(kv.Key),"server.exe",StringComparison.OrdinalIgnoreCase)||String.Equals(Path.GetFileName(kv.Key),"verify13.exe",StringComparison.OrdinalIgnoreCase))throw new IOException("Nieprawidłowy plik beta.");}
    return m;
   }
  }
 }
 static bool VerifiedBeta(string dir,BetaRelease m){
  if(!Directory.Exists(dir))return false;
  try{
   if(!m.files.All(kv=>Match(Safe(dir,kv.Key),kv.Value)))return false;
   var keys=new HashSet<string>(m.files.Keys,StringComparer.OrdinalIgnoreCase);
   foreach(var f in Directory.GetFiles(dir,"*",SearchOption.AllDirectories)){
    var ext=Path.GetExtension(f).ToLowerInvariant();
    if(new[]{".exe",".dll",".cmd",".bat",".ps1",".vbs",".scr",".msi",".sys",".com"}.Contains(ext)){
     var rel=f.Substring(dir.Length+1).Replace(Path.DirectorySeparatorChar,'/');
     if(!keys.Contains(rel))return false;
    }
   }
   return true;
  }catch{return false;}
 }
 Process multiBetaProcess;
 void LaunchMultiBeta(){
  if(multiBetaProcess!=null&&!multiBetaProcess.HasExited)throw new IOException("Multiplayer jest już uruchomiony.");
  var m=ReadBeta();
  string dir=Path.Combine(Root,"MultiBeta",m.payloadId);
  if(!Directory.Exists(dir)){
   Say("Pobierz instalator beta 0.29 w przeglądarce. Po instalacji kliknij MULTIPLAYER – BETA ponownie.");
   Process.Start(new ProcessStartInfo(BetaMsiUrl){UseShellExecute=true});return;
  }
  Say("Sprawdzanie plików multiplayer...");
  if(!VerifiedBeta(dir,m))throw new IOException("Pliki beta są niepełne lub zmienione. Napraw instalację z oficjalnego MSI; nie wyłączaj zabezpieczeń.");
  string exe=Safe(dir,"OpenTzar-FINAL-RC2.exe");
  CheckDownloaded(exe,BetaMsiUrl);
  if(!Match(exe,m.files["OpenTzar-FINAL-RC2.exe"]))throw new IOException("Plik klienta zmienił się po kontroli.");
  var p=new ProcessStartInfo(exe,"--public"){UseShellExecute=false,WorkingDirectory=dir};
  if(Original(prefs.path))p.EnvironmentVariables["OT13_SOURCE"]=Path.GetFullPath(prefs.path);
  else p.EnvironmentVariables.Remove("OT13_SOURCE");
  multiBetaProcess=Process.Start(p);
  Say("Multiplayer beta 0.29 uruchomiony. Zaloguj się lub utwórz konto.");
 }
 async void RunMultiBeta(){await Job(LaunchMultiBeta);}
'''.replace('52ad8cfe71e2ee62603551f1f580e84247464505cfbab3579f35e829956d6143',m['payloadId']).replace('m.files.Count!=1292','m.files.Count!='+str(len(m['files']))).replace('967fbe6eabf8f2a3708a449cc50999966403340234a7cc68ae01d3e35304e284',m['files']['Game/OpenTzar.exe']) + s[b:]
edit('''       var pending=form.MultiplayerPendingBounds();
       if(!form.L(400,494,846,855-494).Contains(pending)||form.hits.Any(h=>h.r.IntersectsWith(pending)||h.name.IndexOf("multiplayer",StringComparison.OrdinalIgnoreCase)>=0))
        throw new IOException("Multiplayer placeholder overlaps a control or is interactive");''','''       var pending=form.MultiplayerPendingBounds();
       var multi=form.hits.Single(h=>h.name=="MULTIPLAYER – BETA");
       if(!form.L(400,494,846,855-494).Contains(pending)||multi.r!=pending||form.hits.Any(h=>h!=multi&&h.r.IntersectsWith(pending)))
        throw new IOException("Multiplayer action overlaps another control or is missing");
       ReadBeta();''')
edit('  bool restarting=args.Length==1&&args[0]=="--restart-after-update";','''  if(args.Length==1&&args[0]=="--selftest-installed-beta"){try{var m=ReadBeta();if(!VerifiedBeta(Path.Combine(Root,"MultiBeta",m.payloadId),m))Environment.Exit(7);return;}catch{Environment.Exit(7);return;}}
  bool restarting=args.Length==1&&args[0]=="--restart-after-update";''')
assert "multi-beta-public-channel" not in s and "OpenTzar_MULTI_BETA_20270101_Windows_x64.zip" not in s
Path('Launcher29.cs').write_text(s,encoding='utf-8-sig')
