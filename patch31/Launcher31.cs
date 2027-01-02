using System;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Linq;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Security.Cryptography;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Web.Script.Serialization;

class ReleaseInfo {
 public string version {get;set;} public string channel {get;set;} public bool mod_switches {get;set;}
 public string full_url {get;set;} public string full_sha256 {get;set;}
 public string delta_from {get;set;} public string delta_url {get;set;} public string delta_sha256 {get;set;}
 public string notes {get;set;} public Dictionary<string,string> files {get;set;}
}
class LauncherRelease {
 public string version {get;set;} public string url {get;set;} public string sha256 {get;set;}
 public Dictionary<string,string> files {get;set;}
}
class GitHubRelease {
 public string tag_name {get;set;} public bool draft {get;set;} public bool prerelease {get;set;}
 public GitHubAsset[] assets {get;set;}
}
class GitHubAsset {
 public string name {get;set;} public string state {get;set;} public string digest {get;set;}
 public string browser_download_url {get;set;} public long size {get;set;}
}
class Preferences {
 public string path {get;set;} public string channel {get;set;} public bool automatic {get;set;}

 public int renderer {get;set;}
 public bool? desktopShortcut {get;set;} public string launcherInstallRoot {get;set;} public bool fullscreen {get;set;} public int resolution {get;set;} public int language {get;set;} public int volume {get;set;}
 public Preferences(){path=@"C:\Program Files\GOG Galaxy\Games\Tzar";channel="PUBLICZNY";automatic=true;resolution=2;language=5;volume=80;}
}
partial class StoneLauncher : Form {
 const string Prefix="https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/";
 const string State=".ot-launcher-manifest.json";
 const string LauncherVersion="0.31";
 const string LauncherManifest=Prefix+"launcher-self-channel/launcher.json";
 const long LauncherMaxBytes=64L*1024*1024;
 static readonly string[] LauncherFiles={"OpenTzarLauncher.exe","skin/play.png","skin/update.png","skin/settings.png","skin/about.png"};
 static readonly string Root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","Player");
 static readonly string Game=Path.Combine(Root,"Game"), Backup=Path.Combine(Root,"backup"), Stage=Path.Combine(Root,"Game.staging"), Retired=Path.Combine(Root,"Game.retired"), UserData=Path.Combine(Root,"UserData");
 static readonly string PrefFile=Path.Combine(Root,"launcher-settings.json"), AppDir=AppDomain.CurrentDomain.BaseDirectory;
 static readonly JavaScriptSerializer Json=new JavaScriptSerializer{MaxJsonLength=16*1024*1024};
 static readonly string[] Tabs={"GRAJ","AKTUALIZUJ","USTAWIENIA","O PROGRAMIE","MODY"};
 static readonly int[] NavPages={0,1,4,2,3};
 sealed class ModEntry {
  public readonly string Id,Title,Summary;
  public ModEntry(string id,string title,string summary){Id=id;Title=title;Summary=summary;}
 }
 // Capabilities must occur in the verified installed game manifest.
 const string PfId="smart-pathfinding", PfCapability="opentzar-pathfinding-v1.txt";
 const string FormationsId="formations", FormationsCapability="opentzar-formations-v1.txt";
 const string IronId="iron",SiegeId="siege-engines";
 const string IronCapability="opentzar-iron-v1.txt",SiegeCapability="opentzar-siege-v1.txt";
 const string NeedIron="Aby włączyć mod „Machiny oblężnicze”, najpierw aktywuj mod „Żelazo”.";
 const string NeedSiegeOff="Najpierw wyłącz mod „Machiny oblężnicze”. Wymaga on aktywnego moda „Żelazo”.";
 Action<string> modWarning;
 const string CannonId="improved-artillery", CannonCapability="opentzar-artillery-v1.txt";
 const string ModesId="new-modes", ModesCapability="opentzar-new-modes-v1.txt";
 const string GateId="myth-gates", GateCapability="opentzar-myth-gates-v1.txt";
 static bool SupportsGates(ReleaseInfo m){return HasCapability(m,GateCapability);}
 static readonly ModEntry[] ModCatalog={
  new ModEntry(PfId,"Ulepszone poruszanie","Omijanie przeszkód dla gracza i AI; zbiórka oddziałów gracza."),
  new ModEntry(FormationsId,"Szyki","Musztra i szyki gracza oraz AI. Wymaga aktywnego pathfindingu."),
  new ModEntry(GateId,"Mitologiczne Wrota","Wybierz rodzaje Wrót w ustawieniach mapy losowej."),
  new ModEntry(ModesId,"Nowe tryby","Flagi, obrona, przetrwanie, atak na gród i walka o wrota."),
  new ModEntry(CannonId,"Ulepszona Baszta Artyleryjska","Zasięg 11 pól, strzał co 2,7 s, lepsze celowanie i ogień na 4 s."),
  new ModEntry(IronId,"Żelazo","Złoża i wydobycie żelaza na mapach losowych."),
  new ModEntry(SiegeId,"Machiny oblężnicze","Taran, wieża i trebusz. Wymaga moda „Żelazo”.")
 };
 static bool HasCapability(ReleaseInfo m,string marker){string digest;return m!=null&&m.files!=null&&m.files.TryGetValue(marker,out digest)&&HashOK(digest);}
 static bool SupportsPathfinding(ReleaseInfo m){return HasCapability(m,PfCapability);}
 static bool SupportsFormations(ReleaseInfo m){return SupportsPathfinding(m)&&HasCapability(m,FormationsCapability);}
 bool ModOn(string id){bool on;return modStates.TryGetValue(id,out on)&&on;}
 bool PfOn(){return ModOn(PfId);}
 static readonly string[] RendererNames={"Auto","Vulkan","Legacy (starsze karty)"};
 static readonly string[] RendererValues={"auto","vulkan","opengl"};
 static int RendererIndex(int i){return i>=0&&i<RendererValues.Length?i:0;}
 static void SetRenderer(ProcessStartInfo start,ReleaseInfo game,int choice){
  start.EnvironmentVariables.Remove("OT_RENDERER");
  bool supported=HasCapability(game,"libEGL.dll")&&HasCapability(game,"libGLESv2.dll");
  if(supported)start.EnvironmentVariables["OT_RENDERER"]=RendererValues[RendererIndex(choice)];
  else if(choice==2)throw new IOException("Tryb Legacy wymaga aktualizacji gry do WMP-1.6.1. Wybierz Auto lub zaktualizuj grę.");
 }
 void NextRenderer(){
  prefs.renderer=(prefs.renderer+1)%RendererNames.Length;
  dirty=true;
  Say(prefs.renderer==2?"Legacy wymaga gry WMP-1.6.1 i obsługi Direct3D 11. Kliknij Zapisz.":
      prefs.renderer==1?"Wymuś Vulkan. Kliknij Zapisz.":"Auto wybiera Vulkan, a przy braku urządzenia próbuje Legacy. Kliknij Zapisz.");
 }
 static void SetGameModEnvironment(ProcessStartInfo p,ReleaseInfo m,bool pathfinding,bool formations,bool gates=false,bool modes=false,bool cannon=false,bool iron=false,bool siege=false){
  bool active=iron&&HasCapability(m,IronCapability);
  p.EnvironmentVariables["OT_IRON_TEST"]=active?"1":"0";
  p.EnvironmentVariables["OT_SIEGE"]=active&&siege&&HasCapability(m,SiegeCapability)?"1":"0";
  p.EnvironmentVariables["OT_ARTILLERY"]=(cannon&&HasCapability(m,CannonCapability))?"1":"0";
  p.EnvironmentVariables["OT_NEW_MODES"]=(modes&&HasCapability(m,ModesCapability))?"1":"0";
  foreach(string key in new[]{"OT_MAGIC_GATEWAYS","OT_MW_PROBA","OT_MW_OTCHLAN","OT_MW_SZYBKO","OT_MW_NOC"})
   p.EnvironmentVariables.Remove(key);
  if(gates&&SupportsGates(m))p.EnvironmentVariables["OT_MAGIC_GATEWAYS"]=Path.Combine(p.WorkingDirectory,"Mods","MagiczneWrota");
  // Clear inherited switches and set explicit values for supported modules.
  p.EnvironmentVariables.Remove("OT_PF_MOD");
  p.EnvironmentVariables.Remove("OT_FORMATIONS");
  if(SupportsPathfinding(m))p.EnvironmentVariables["OT_PF_MOD"]=pathfinding?"1":"0";
  if(SupportsFormations(m))p.EnvironmentVariables["OT_FORMATIONS"]=(pathfinding&&formations)?"1":"0";
 }
 static readonly string ModState=Path.Combine(Root,"launcher-mods.json");
 string modStateWritePath=ModState;
 Dictionary<string,bool> modStates=new Dictionary<string,bool>();
 int modPage, wheelRemainder;
 void ScrollMods(int change){
  int next=Math.Max(0,Math.Min(Math.Max(0,ModCatalog.Length-3),modPage+change));
  if(next!=modPage){modPage=next;focus=-1;Invalidate();Update();}
 }
 protected override void OnMouseWheel(MouseEventArgs e){
  base.OnMouseWheel(e);
  if(tab!=4||busy)return;
  wheelRemainder+=e.Delta;
  int step=wheelRemainder/120;wheelRemainder%=120;
  if(step!=0)ScrollMods(-step);
 }
 readonly bool previewLayout;
 Bitmap panelStone;
 static readonly string[] SkinNames={"play.png","update.png","settings.png","about.png"};
 static readonly int[] PanelStarts={440,440,398,398,440};
 static readonly string[] Languages={"English","Italiano","Français","Deutsch","Español","Polski","Português","Chinese"};
 static readonly int[,] Res={{1280,720},{1600,900},{1920,1080},{2560,1440},{3840,2160}};
 static readonly Color Gold=Color.FromArgb(174,151,105), Pale=Color.FromArgb(153,144,122), Stone=Color.FromArgb(29,28,25), Rim=Color.FromArgb(88,78,59);
 readonly Bitmap[] skins=new Bitmap[4];
 readonly Bitmap neutralStone=LoadNeutralStone();
 const int CanvasHeight=996;
 static readonly Rectangle StatusArtRect=new Rectangle(0,132,400,28), ExitArtRect=new Rectangle(136,0,168,39);
 static readonly RectangleF StatusBounds=new RectangleF(300,934,800,56), ExitBounds=new RectangleF(1110,934,240,56);
 readonly Bitmap footerArt=LoadFooterArt();
 static Bitmap LoadFooterArt(){using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("launcher.footer")){if(stream==null)throw new IOException("Brak grafiki stopki launchera.");using(var image=new Bitmap(stream)){if(image.Width!=400||image.Height!=160)throw new IOException("Nieprawidłowy atlas grafiki stopki.");return new Bitmap(image);}}}
 static Bitmap LoadNeutralStone(){using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("neutral.stone")){if(stream==null)throw new IOException("Brak neutralnej faktury kamienia.");using(var image=new Bitmap(stream))return new Bitmap(image);}}
 readonly List<Hit> hits=new List<Hit>();
 class Hit {public RectangleF r;public Action action;public string name;public Hit(RectangleF r,Action a,string n){this.r=r;action=a;name=n;}}
 LauncherRelease launcherRemote;
 string pendingLauncher;
 string launcherCheckError="";
 Preferences prefs; ReleaseInfo local,remote; int tab=0,focus=-1; bool launcherPage=false; bool busy,dragVolume,dirty; string status=""; TextBox pathBox; ToolTip tip=new ToolTip();
 static string LauncherInstallRoot(Preferences p){
  return Path.GetFullPath(String.IsNullOrWhiteSpace(p.launcherInstallRoot)?Path.Combine(Root,"Launcher"):p.launcherInstallRoot);
 }
 // Treat an already installed, higher version's shortcut as a destination
 // to preserve, never as an instruction to execute a file.
 static bool IsNewerInstalledShortcut(string target,string root,string runningVersion){
  if(String.IsNullOrWhiteSpace(target)||!Path.IsPathRooted(target)||!File.Exists(target)||
     !String.Equals(Path.GetFileName(target),"OpenTzarLauncher.exe",StringComparison.OrdinalIgnoreCase))return false;
  var versionDir=Directory.GetParent(Path.GetFullPath(target));
  Version installed,running;
  return versionDir!=null&&versionDir.Parent!=null&&
    String.Equals(versionDir.Parent.FullName.TrimEnd(Path.DirectorySeparatorChar),Path.GetFullPath(root).TrimEnd(Path.DirectorySeparatorChar),StringComparison.OrdinalIgnoreCase)&&
    Version.TryParse(versionDir.Name,out installed)&&installed.ToString()==versionDir.Name&&Version.TryParse(runningVersion,out running)&&installed>running;
 }
 static void Shortcut(string exe,string installRoot=null){
  string desktop=Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
  if(String.IsNullOrEmpty(desktop))throw new IOException("Nie znaleziono pulpitu Windows.");
  Directory.CreateDirectory(desktop);
  var type=Type.GetTypeFromProgID("WScript.Shell");
  if(type==null)throw new IOException("Nie można utworzyć skrótu Windows.");
  object shell=Activator.CreateInstance(type), link=null;
  var flags=System.Reflection.BindingFlags.InvokeMethod;
  var set=System.Reflection.BindingFlags.SetProperty;
  try {
   link=type.InvokeMember("CreateShortcut",flags,null,shell,new object[]{Path.Combine(desktop,"OpenTzar.lnk")});
   var t=link.GetType();
   if(installRoot!=null){
    var current=t.InvokeMember("TargetPath",System.Reflection.BindingFlags.GetProperty,null,link,new object[0]) as string;
    if(IsNewerInstalledShortcut(current,installRoot,LauncherVersion))return;
   }
   t.InvokeMember("TargetPath",set,null,link,new object[]{exe});
   t.InvokeMember("WorkingDirectory",set,null,link,new object[]{Path.GetDirectoryName(exe)});
   t.InvokeMember("IconLocation",set,null,link,new object[]{exe+",0"});
   t.InvokeMember("Description",set,null,link,new object[]{"OpenTzar — launcher"});
   t.InvokeMember("Save",flags,null,link,new object[0]);
  } finally {if(link!=null)System.Runtime.InteropServices.Marshal.FinalReleaseComObject(link);System.Runtime.InteropServices.Marshal.FinalReleaseComObject(shell);}
 }
 static LauncherRelease ParseLauncher(string json){
  var m=Json.Deserialize<LauncherRelease>(json);Version v;
  if(m==null||!Version.TryParse(m.version,out v)||v.ToString()!=m.version||!HashOK(m.sha256)||m.files==null||m.files.Count!=LauncherFiles.Length||!LauncherFiles.All(n=>m.files.ContainsKey(n)&&HashOK(m.files[n])))throw new IOException("Nieprawidłowy manifest launchera.");
  string expected=Prefix+"launcher-v"+v+"/OpenTzar_Launcher_"+v+".zip";
  if(!String.Equals(m.url,expected,StringComparison.Ordinal))throw new IOException("Nieprawidłowy adres wydania launchera.");
  return m;
 }
 void CheckLauncher(){
  launcherRemote=null;launcherCheckError="";
  try{using(var client=Client()){
   var raw=client.DownloadData(LauncherManifest);
   if(raw.Length>65536)throw new IOException("Manifest launchera jest zbyt duży.");
   launcherRemote=ParseLauncher(System.Text.Encoding.UTF8.GetString(raw));
  }}catch(Exception e){launcherCheckError=e.Message;throw;}
 }
 bool NewLauncher(){return launcherRemote!=null&&new Version(launcherRemote.version)>new Version(LauncherVersion);}

 // Trust the official repository's published release metadata over HTTPS.
 // SHA-256 integrity is not an Authenticode publisher signature.
 static void VerifyPublishedRelease(LauncherRelease m,GitHubRelease release){
  if(release==null||release.draft||release.prerelease||release.tag_name!="launcher-v"+m.version||release.assets==null)throw new IOException("Nie znaleziono zatwierdzonego publicznego wydania.");
  string name="OpenTzar_Launcher_"+m.version+".zip";
  var assets=release.assets.Where(a=>a!=null&&a.name==name).ToArray();
  if(assets.Length!=1)throw new IOException("Nieprawidłowa lista plików wydania.");
  var asset=assets[0];
  if(asset.state!="uploaded"||asset.browser_download_url!=m.url||asset.size<=0||asset.size>LauncherMaxBytes||!String.Equals(asset.digest,"sha256:"+m.sha256,StringComparison.OrdinalIgnoreCase))throw new IOException("GitHub nie potwierdził sumy SHA-256 wydania.");
 }
 static void ConfirmPublishedRelease(LauncherRelease m){
  using(var client=Client()){
   client.Headers["Accept"]="application/vnd.github+json";
   var raw=client.DownloadData("https://api.github.com/repos/sokkipl/OpenTzar-Slowianie/releases/tags/launcher-v"+m.version);
   if(raw.Length>1024*1024)throw new IOException("Zbyt duża odpowiedź GitHub.");
   VerifyPublishedRelease(m,Json.Deserialize<GitHubRelease>(System.Text.Encoding.UTF8.GetString(raw)));
  }
 }
 static void VerifyLauncherFiles(string dir,LauncherRelease m){
  foreach(var name in LauncherFiles)if(!Match(Safe(dir,name),m.files[name]))throw new IOException("Niezgodny plik launchera: "+name);
 }
 // Standard Windows Attachment Services: apply origin/security policies
 // to downloaded files and allow the configured antivirus to validate them.
 [ComImport,Guid("73db1241-1e85-4581-8e4f-a81e1d0f8c57"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IAttachmentExecute {
  void SetClientTitle([MarshalAs(UnmanagedType.LPWStr)]string title);
  void SetClientGuid(ref Guid guid);
  void SetLocalPath([MarshalAs(UnmanagedType.LPWStr)]string path);
  void SetFileName([MarshalAs(UnmanagedType.LPWStr)]string name);
  void SetSource([MarshalAs(UnmanagedType.LPWStr)]string source);
  void SetReferrer([MarshalAs(UnmanagedType.LPWStr)]string referrer);
  [PreserveSig] int CheckPolicy();
  void Prompt(IntPtr parent,int prompt,out int action);
  void Save();
 }
 IAttachmentExecute CreateAttachmentService(){
  if(System.Threading.Thread.CurrentThread.GetApartmentState()!=System.Threading.ApartmentState.STA)throw new IOException("Usługa załączników wymaga wątku STA.");
  return (IAttachmentExecute)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("4125DD96-E03A-4103-8F70-E0597D803B9C"),true));
 }
 void CheckDownloaded(string path,string source){
  // Attachment Services is a Windows Shell COM object. Create and release it on the STA UI thread.
  if(InvokeRequired){Invoke(new Action<string,string>(CheckDownloaded),path,source);return;}
  IAttachmentExecute attachment=null;
  try{attachment=CreateAttachmentService();}
  catch(Exception e){throw new IOException("Nie udało się uruchomić usługi zabezpieczeń Windows (COM, 0x"+e.HResult.ToString("X8")+"). Aktualizacja nie została zainstalowana. "+e.Message,e);}
  try{
   var id=new Guid("ac3d078b-f1c4-4d81-a660-05ed27ae049b");
   attachment.SetClientGuid(ref id);
   attachment.SetClientTitle("OpenTzar");
   attachment.SetLocalPath(path);
   attachment.SetSource(source);
   int policy=attachment.CheckPolicy();
   if(policy==1){int action;attachment.Prompt(Handle,1,out action);if(action!=1)throw new IOException("Windows lub użytkownik anulował zapis aktualizacji.");}
   else if(policy!=0)throw new IOException("Polityka zabezpieczeń Windows blokuje aktualizację.");
   attachment.Save();
   if(!File.Exists(path))throw new IOException("Plik został zablokowany przez zabezpieczenia Windows.");
  }finally{Marshal.FinalReleaseComObject(attachment);}
 }
 void ExtractLauncher(string zip,string dir,LauncherRelease m){
  using(var a=ZipFile.OpenRead(zip)){
   var seen=new HashSet<string>(StringComparer.Ordinal);long total=0;
   foreach(var e in a.Entries){
    if(String.IsNullOrEmpty(e.Name))continue;
    string name=e.FullName.Replace('\\','/');
    if(!m.files.ContainsKey(name)||!seen.Add(name)||e.Length<0||e.Length>LauncherMaxBytes||total>LauncherMaxBytes-e.Length)throw new IOException("Nieprawidłowy plik aktualizacji: "+name);
    total+=e.Length;string dst=Safe(dir,name);Directory.CreateDirectory(Path.GetDirectoryName(dst));
    e.ExtractToFile(dst,false);CheckDownloaded(dst,m.url);
   }
   if(seen.Count!=LauncherFiles.Length)throw new IOException("Niepełna paczka launchera.");
  }
  VerifyLauncherFiles(dir,m);
 }
 void DownloadLauncher(string expectedVersion){
  EnsureClosed();
  CheckLauncher();
  var m=launcherRemote;
  if(m==null)throw new IOException("Brak dostępnego wydania.");
  ConfirmPublishedRelease(m);
  if(m.version!=expectedVersion||new Version(m.version)<=new Version(LauncherVersion))throw new IOException("Wydanie zmieniło się. Sprawdź aktualizacje ponownie.");
  string root=LauncherInstallRoot(prefs),dest=Path.Combine(root,m.version);
  Directory.CreateDirectory(root);
  string stage=Path.Combine(root,"reviewed-"+Guid.NewGuid().ToString("N")),zip=stage+".zip";
  Directory.CreateDirectory(stage);
  try{
   Say("Pobieranie aktualizacji "+m.version+"...");
   using(var client=Client())client.DownloadFile(m.url,zip);
   CheckDownloaded(zip,m.url);
   if(new FileInfo(zip).Length>LauncherMaxBytes||!Match(zip,m.sha256))throw new IOException("Niezgodna suma paczki launchera.");
   Say("Sprawdzanie SHA-256 i zabezpieczeń Windows...");
   ExtractLauncher(zip,stage,m);
   if(Directory.Exists(dest)){
    // Never overwrite an unknown existing installation.
    VerifyLauncherFiles(dest,m);
    foreach(string name in LauncherFiles)CheckDownloaded(Safe(dest,name),m.url);
   }else Directory.Move(stage,dest);
   VerifyLauncherFiles(dest,m);
  }finally{if(File.Exists(zip))File.Delete(zip);Remove(stage);}
  pendingLauncher=Safe(dest,"OpenTzarLauncher.exe");
  Say("Aktualizacja sprawdzona. Uruchamianie wersji "+m.version+"...");
 }
 async void RunLauncherUpdate(){
  if(!NewLauncher()){
   await Job(()=>{CheckLauncher();Say(NewLauncher()?"Dostępna wersja launchera: "+launcherRemote.version+".":"Launcher "+LauncherVersion+" jest aktualny.");});return;
  }
  if(dirty){Dialog("Najpierw zapisz ustawienia.",false);return;}
  string wanted=launcherRemote.version;
  if(!Dialog("Zainstalować launcher "+wanted+" i uruchomić go ponownie? Wersja nie jest podpisana cyfrowo. Sprawdzimy sumę SHA-256 i zabezpieczenia Windows. Gra i zapisy zostaną bez zmian.",true))return;
  pendingLauncher=null;
  string updateError=null;
  await Job(()=>{try{DownloadLauncher(wanted);}catch(Exception e){updateError=e.Message;throw;}});
  if(pendingLauncher==null){
   if(updateError!=null)MessageBox.Show(this,updateError,"Aktualizacja launchera nie powiodła się",MessageBoxButtons.OK,MessageBoxIcon.Error);
   return;
  }
  // Old versions sometimes rewrote the shortcut to themselves. A shortcut
  // error must not prevent the already verified new version from starting.
  string shortcutWarning=null;
  if(prefs.desktopShortcut!=false){try{Shortcut(pendingLauncher);}catch(Exception e){shortcutWarning=e.Message;}}
  try{
   EnsureClosed();
   using(var p=Process.Start(RestartInfo(pendingLauncher))){
    if(p==null)throw new IOException("Windows nie uruchomił aktualizacji.");
   }
   Close();
  }catch(Exception e){
   string error="Wersja "+wanted+" została zainstalowana, ale nie uruchomiła się automatycznie. "+e.Message;
   if(shortcutWarning!=null)error+=" Nie udało się też zapisać skrótu: "+shortcutWarning;
   Say(error);
   MessageBox.Show(this,error,"Nie udało się ponownie uruchomić launchera",MessageBoxButtons.OK,MessageBoxIcon.Error);
  }
 }
 static ProcessStartInfo RestartInfo(string exe){
  return new ProcessStartInfo(exe,"--restart-after-update"){WorkingDirectory=Path.GetDirectoryName(exe),UseShellExecute=true};
 }
 static void RequireRejected(Action action){
  try{action();}catch{return;}throw new IOException("Test bezpieczeństwa nie odrzucił błędnych danych.");
 }
 static void SelfTestLauncher(){
  using(var art=LoadFooterArt()){
   if(!new Rectangle(0,0,art.Width,art.Height).Contains(StatusArtRect)||!new Rectangle(0,0,art.Width,art.Height).Contains(ExitArtRect)||StatusBounds.IntersectsWith(ExitBounds)||StatusBounds.Bottom>CanvasHeight||ExitBounds.Bottom>CanvasHeight||ExitBounds.Right>1368)throw new IOException("Test układu stopki.");
  }
  var m=new LauncherRelease{version="99.1",url=Prefix+"launcher-v99.1/OpenTzar_Launcher_99.1.zip",sha256=new string('a',64),files=LauncherFiles.ToDictionary(n=>n,n=>new string('b',64))};
  if(ParseLauncher(Json.Serialize(m)).version!="99.1")throw new IOException("Test manifestu.");
  string valid=m.url;m.url=Prefix+"launcher-v99.2/other.zip";RequireRejected(()=>ParseLauncher(Json.Serialize(m)));m.url=valid;
  m.files["../other.exe"]=new string('a',64);RequireRejected(()=>ParseLauncher(Json.Serialize(m)));m.files.Remove("../other.exe");
  m.sha256="bad";RequireRejected(()=>ParseLauncher(Json.Serialize(m)));m.sha256=new string('a',64);
  var asset=new GitHubAsset{name="OpenTzar_Launcher_99.1.zip",state="uploaded",digest="sha256:"+m.sha256,browser_download_url=m.url,size=100};
  var release=new GitHubRelease{tag_name="launcher-v99.1",assets=new[]{asset}};
  VerifyPublishedRelease(m,release);
  release.draft=true;RequireRejected(()=>VerifyPublishedRelease(m,release));release.draft=false;
  asset.digest="sha256:"+new string('c',64);RequireRejected(()=>VerifyPublishedRelease(m,release));
  var gpuGame=new ReleaseInfo{files=new Dictionary<string,string>{{"libEGL.dll",new string('a',64)},{"libGLESv2.dll",new string('b',64)}}};
  var start=new ProcessStartInfo{UseShellExecute=false};
  if(Json.Deserialize<Preferences>("{}").renderer!=0)throw new IOException("Old settings must default to Auto");
  for(int choice=0;choice<3;choice++){
   var saved=Json.Deserialize<Preferences>(Json.Serialize(new Preferences{renderer=choice}));
   SetRenderer(start,gpuGame,saved.renderer);
   if(start.EnvironmentVariables["OT_RENDERER"]!=RendererValues[choice])throw new IOException("Renderer round trip failed");
  }
  SetRenderer(start,gpuGame,99);
  if(start.EnvironmentVariables["OT_RENDERER"]!="auto")throw new IOException("Unsafe renderer fallback");
  gpuGame.files.Remove("libEGL.dll");
  RequireRejected(()=>SetRenderer(start,gpuGame,2));
  SetRenderer(start,null,0);
  if(start.EnvironmentVariables.ContainsKey("OT_RENDERER"))throw new IOException("Old game inherited a renderer");
  var game=new ReleaseInfo{version="TEST20.4-B3.2",files=new Dictionary<string,string>{{"OpenTzar.exe",new string('a',64)}}};
  if(HasNativeEditor(null)||HasNativeEditor(game))throw new IOException("Legacy editor must not be selectable.");
  game.files[EditorCapability]="bad";if(HasNativeEditor(game))throw new IOException("Invalid editor capability.");
  game.version="WMP-1.1";game.files[EditorCapability]=new string('b',64);if(!HasNativeEditor(game))throw new IOException("Native editor capability missing.");
  if(!NativeEditorArguments(@"C:\Open Tzar\UserData",@"C:\Program Files\Tzar").EndsWith(" --editor",StringComparison.Ordinal))throw new IOException("Native editor command missing.");

 }
 static string ActualVersion(ReleaseInfo m){return m==null?"brak":m.version;}
 static string Display(ReleaseInfo m){if(m==null)return "brak";return m.version=="TEST20"?"0.1":m.version;}
 static ReleaseInfo ReadState(string dir){try{return Parse(File.ReadAllText(Path.Combine(dir,State)));}catch{return null;}}
 static bool ExistsGame(){return File.Exists(Path.Combine(Game,"OpenTzar.exe"));}
 static bool Original(string p){try{return !String.IsNullOrWhiteSpace(p)&&File.Exists(Path.Combine(p,"Tzar.exe"));}catch{return false;}}
 static bool IsRunning(){return Process.GetProcessesByName("OpenTzar").Length>0;}
 static void EnsureClosed(){if(IsRunning())throw new IOException("Najpierw zamknij grę.");}
 static string ChannelTag(string channel){return channel=="TESTOWY"?"launcher-test-channel":"launcher-public-channel";}
 static Preferences LoadPrefs(){return LoadPrefsAt31(PrefFile);}
 static Preferences LoadPrefsAt31(string file){try{var p=Json.Deserialize<Preferences>(File.ReadAllText(file));if(p!=null){p.channel=p.channel=="TESTOWY"?"TESTOWY":"PUBLICZNY";p.renderer=RendererIndex(p.renderer);p.resolution=Math.Max(0,Math.Min(4,p.resolution));p.language=Math.Max(0,Math.Min(7,p.language));p.volume=Math.Max(0,Math.Min(100,p.volume));return p;}}catch{}return new Preferences();}
 static void AtomicWrite(string p,string s){Directory.CreateDirectory(Path.GetDirectoryName(p));var tmp=p+".tmp";File.WriteAllText(tmp,s,new System.Text.UTF8Encoding(false));if(File.Exists(p))File.Replace(tmp,p,null);else File.Move(tmp,p);}
 static void Remove(string p){if(Directory.Exists(p))Directory.Delete(p,true);}
 static string Safe(string root,string relative){if(String.IsNullOrEmpty(relative)||relative.Contains(":")||relative.Contains("\\")||relative.StartsWith("/")||relative.Split('/').Any(s=>s==""||s=="."||s==".."||s.EndsWith(".")||s.EndsWith(" ")))throw new IOException("Niedozwolona ścieżka w paczce.");string p=Path.GetFullPath(Path.Combine(root,relative.Replace('/',Path.DirectorySeparatorChar)));if(!p.StartsWith(Path.GetFullPath(root)+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))throw new IOException("Ścieżka poza katalogiem gry.");return p;}
 static string Hash(string p){using(var s=File.OpenRead(p))using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(s)).Replace("-","").ToLowerInvariant();}
 static bool Match(string p,string h){return File.Exists(p)&&String.Equals(Hash(p),h,StringComparison.OrdinalIgnoreCase);}
 static bool HashOK(string h){return h!=null&&h.Length==64&&h.All(Uri.IsHexDigit);}
 static void CheckUrl(string u){if(String.IsNullOrEmpty(u)||!u.StartsWith(Prefix,StringComparison.Ordinal))throw new IOException("Nieprawidłowy adres wydania.");}
 static ReleaseInfo Parse(string s){var m=Json.Deserialize<ReleaseInfo>(s);if(m==null||String.IsNullOrWhiteSpace(m.version)||m.files==null||!m.files.ContainsKey("OpenTzar.exe")||m.files.ContainsKey(State)||!HashOK(m.full_sha256))throw new IOException("Nieprawidłowy manifest.");CheckUrl(m.full_url);var seen=new HashSet<string>(StringComparer.OrdinalIgnoreCase);foreach(var kv in m.files){Safe(Game,kv.Key);if(!seen.Add(kv.Key)||!HashOK(kv.Value))throw new IOException("Nieprawidłowa suma lub ścieżka.");}if(!String.IsNullOrEmpty(m.delta_url)){CheckUrl(m.delta_url);if(!HashOK(m.delta_sha256))throw new IOException("Nieprawidłowa suma aktualizacji.");}return m;}
 static void CopyDir(string from,string to){Directory.CreateDirectory(to);foreach(var f in Directory.GetFiles(from)){if((File.GetAttributes(f)&FileAttributes.ReparsePoint)!=0)throw new IOException("Niedozwolony link w instalacji.");File.Copy(f,Path.Combine(to,Path.GetFileName(f)),true);}foreach(var d in Directory.GetDirectories(from)){if((File.GetAttributes(d)&FileAttributes.ReparsePoint)!=0)throw new IOException("Niedozwolony link w instalacji.");CopyDir(d,Path.Combine(to,Path.GetFileName(d)));}}
 static void Verify(string root,ReleaseInfo m){if(m==null)throw new IOException("Brak manifestu wersji.");foreach(var kv in m.files)if(!Match(Safe(root,kv.Key),kv.Value))throw new IOException("Uszkodzony lub brakujący plik: "+kv.Key);}
 static void Extract(string zip,string dir,ReleaseInfo m){using(var a=ZipFile.OpenRead(zip)){var seen=new HashSet<string>(StringComparer.OrdinalIgnoreCase);foreach(var e in a.Entries){if(String.IsNullOrEmpty(e.Name))continue;string n=e.FullName.Replace('\\','/');if(!m.files.ContainsKey(n)||!seen.Add(n))throw new IOException("Nieoczekiwany plik: "+n);string p=Safe(dir,n);Directory.CreateDirectory(Path.GetDirectoryName(p));e.ExtractToFile(p,true);}}}
 static void Recover(){Directory.CreateDirectory(Root);if(!Directory.Exists(Game)){if(Directory.Exists(Retired))Directory.Move(Retired,Game);else if(Directory.Exists(Backup))CopyDir(Backup,Game);}if(Directory.Exists(Game)&&Directory.Exists(Retired))Remove(Retired);Remove(Stage);}
 static void BackupCurrent(){if(!ExistsGame())return;var m=ReadState(Game);Verify(Game,m);string next=Backup+".new",old=Backup+".old";Remove(next);CopyDir(Game,next);Verify(next,m);Remove(old);if(Directory.Exists(Backup))Directory.Move(Backup,old);try{Directory.Move(next,Backup);}catch{if(!Directory.Exists(Backup)&&Directory.Exists(old))Directory.Move(old,Backup);throw;}Remove(old);}
 static void SwapStage(){Remove(Retired);if(Directory.Exists(Game))Directory.Move(Game,Retired);try{Directory.Move(Stage,Game);}catch{if(!Directory.Exists(Game)&&Directory.Exists(Retired))Directory.Move(Retired,Game);throw;}Remove(Retired);}
 static void MigrateUserData(){Directory.CreateDirectory(UserData);string marker=Path.Combine(UserData,".launcher-migrated");if(File.Exists(marker)||!Directory.Exists(Game))return;foreach(var n in new[]{"saves","Screenshots"}){var src=Path.Combine(Game,n);var dst=Path.Combine(UserData,n);if(Directory.Exists(src)&&!Directory.Exists(dst))CopyDir(src,dst);}foreach(var n in new[]{"settings.json","setup-options.json","random-options.json","campaign-progress.rtzp","campaign-progress.json"}){var src=Path.Combine(Game,n);var dst=Path.Combine(UserData,n);if(File.Exists(src)&&!File.Exists(dst))File.Copy(src,dst);}File.WriteAllText(marker,"1");}
 static WebClient Client(){var c=new WebClient();c.Encoding=System.Text.Encoding.UTF8;c.Headers["User-Agent"]="OpenTzar-StoneLauncher/"+LauncherVersion;return c;}
 void Say(string s){if(IsDisposed)return;if(InvokeRequired){Invoke(new Action<string>(Say),s);return;}status=s;Invalidate();}
 async Task Job(Action action){if(busy)return;busy=true;Invalidate();try{await Task.Run(action);}catch(Exception e){Say(e.Message);}finally{busy=false;local=ReadState(Game);Invalidate();}}
 void Check(){Say("Sprawdzanie kanału "+prefs.channel+"...");try{using(var c=Client()){var m=Parse(c.DownloadString(Prefix+ChannelTag(prefs.channel)+"/update.json"));if(m.channel!=prefs.channel)throw new IOException("Manifest z innego kanału.");remote=m;}Say("Sprawdzono aktualizacje.");}catch(Exception){string seed=Path.Combine(AppDir,"seed",prefs.channel=="TESTOWY"?"test.json":"public.json");if(!File.Exists(seed)){remote=null;throw new IOException("Nie można połączyć się z kanałem. Gra może działać offline.");}var m=Parse(File.ReadAllText(seed));if(m.channel!=prefs.channel)throw;remote=m;Say("Tryb offline: dostępna wersja z paczki.");}}
 void Install(bool repair){EnsureClosed();if(remote==null)Check();var m=remote;if(m==null||m.channel!=prefs.channel)throw new IOException("Najpierw sprawdź wybrany kanał.");var old=ReadState(Game);bool had=ExistsGame();bool protectedOld=false;
 string zip=Path.Combine(Root,"download.tmp.zip");try{
  if(had){try{BackupCurrent();protectedOld=true;}catch{if(!repair)throw;Say("Uszkodzona instalacja — zachowuję istniejącą kopię zapasową.");}}
  bool delta=!repair&&old!=null&&old.version==m.delta_from&&old.channel==m.channel&&!String.IsNullOrEmpty(m.delta_url);
  if(delta){try{Verify(Game,old);}catch{delta=false;}}
  string seed=Path.Combine(AppDir,"seed",m.channel=="TESTOWY"?"test.zip":"public.zip");
  if(Match(seed,m.full_sha256)){delta=false;File.Copy(seed,zip,true);Say("Instalowanie z dołączonej paczki...");}
  else {Say(delta?"Pobieranie zmienionych plików...":"Pobieranie pełnej gry...");using(var c=Client())c.DownloadFile(delta?m.delta_url:m.full_url,zip);}
  if(!Match(zip,delta?m.delta_sha256:m.full_sha256))throw new IOException("Niezgodna suma kontrolna ZIP.");
  Say("Sprawdzanie i instalowanie plików...");Remove(Stage);Directory.CreateDirectory(Stage);
  if(Directory.Exists(Game))CopyDir(Game,Stage);
  if(old!=null)foreach(var k in old.files.Keys)if(!m.files.ContainsKey(k)){var p=Safe(Stage,k);if(File.Exists(p))File.Delete(p);}
  Extract(zip,Stage,m);Verify(Stage,m);AtomicWrite(Path.Combine(Stage,State),Json.Serialize(m));EnsureClosed();SwapStage();
  Say("Zainstalowano "+m.version+".");
 }catch(Exception e){if(had&&protectedOld){if(!Directory.Exists(Game)){CopyDir(Backup,Game);Verify(Game,ReadState(Backup));}Say("Aktualizacja nie powiodła się. Przywrócono poprzednią działającą wersję. "+e.Message);}else Say("Aktualizacja nie powiodła się. "+e.Message);}finally{if(File.Exists(zip))File.Delete(zip);Remove(Stage);}
 }
 void Restore(){EnsureClosed();var b=ReadState(Backup);Verify(Backup,b);Remove(Stage);CopyDir(Backup,Stage);Verify(Stage,b);SwapStage();Say("Przywrócono wersję "+b.version+".");}
 void VerifyAssets(){if(!ExistsGame())throw new IOException("Najpierw zainstaluj grę.");Verify(Game,ReadState(Game));var check=new ProcessStartInfo(Path.Combine(Game,"OpenTzar.exe"),"--ot-check-assets"){WorkingDirectory=Game,UseShellExecute=false,CreateNoWindow=true};SetGameModEnvironment(check,ReadState(Game),PfOn(),ModOn(FormationsId),ModOn(GateId),ModOn(ModesId),ModOn(CannonId));using(var p=Process.Start(check)){p.WaitForExit();if(p.ExitCode!=0)throw new IOException("Kontrola zasobów nie powiodła się.");}Say("Zasoby gry sprawne.");}
 void SaveGameSettings(){SaveGameSettingsAt31(Game,UserData,prefs);}
 static void SaveGameSettingsAt31(string game,string userData,Preferences settings){Directory.CreateDirectory(userData);var p=Path.Combine(userData,"settings.json");var old=Path.Combine(game,"settings.json");if(!File.Exists(p)&&File.Exists(old))File.Copy(old,p);Dictionary<string,object> d;try{d=Json.Deserialize<Dictionary<string,object>>(File.ReadAllText(p));}catch{d=new Dictionary<string,object>();}if(d==null)d=new Dictionary<string,object>();d.Remove("resolution");d["window"]=new int[]{Res[settings.resolution,0],Res[settings.resolution,1]};d["fullscreen"]=settings.fullscreen;d["language"]=settings.language;d["sound"]=settings.volume;d["music"]=settings.volume;d["opentzar_language_migrated"]=true;d["original_folder"]=settings.path;AtomicWrite(p,Json.Serialize(d));}
 int soloExit31;
 void Play(){
  soloExit31=0;
  if(multiBetaProcess!=null&&!multiBetaProcess.HasExited)throw new IOException("Najpierw zamknij okno multiplayer.");
  using(var lease=AcquireSoloLease31())
  using(var process=Process.Start(PrepareSolo31())){
   if(process==null)throw new IOException("Nie udało się uruchomić gry.");
   Say("Uruchomiono grę.");
   process.WaitForExit();soloExit31=process.ExitCode;
   if(soloExit31!=0&&soloExit31!=PortalHandoff31)throw new IOException("Błąd gry ("+soloExit31+"). Sprawdź log i ustawienia grafiki.");
  }
 }

 const string EditorCapability="Edytor/WMP-KOMPAT.md";
 static bool HasNativeEditor(ReleaseInfo m){return m!=null&&m.files!=null&&m.files.ContainsKey("OpenTzar.exe")&&m.files.ContainsKey(EditorCapability)&&HashOK(m.files["OpenTzar.exe"])&&HashOK(m.files[EditorCapability]);}
 bool NativeEditorAvailable(){return ExistsGame()&&HasNativeEditor(local);}
 // Native map editing belongs to OpenTzar; a missing capability must never
 // silently launch the original TzarEdit or the obsolete conversion panel.
 static string NativeEditorArguments(string root,string source){return "--root \""+root.TrimEnd('\\')+"\" --source \""+source.TrimEnd('\\')+"\" --editor";}
 void Editor(bool campaign){
  local=ReadState(Game);
  if(!NativeEditorAvailable()){
   if(prefs.channel=="TESTOWY"){
    if(!Dialog("Nowy edytor map wymaga aktualnej gry. Przełączyć kanał aktualizacji na PUBLICZNY? Zmiana gry wymaga osobnego potwierdzenia.",true))return;
    prefs.channel="PUBLICZNY";SavePrefs();
   }else Dialog("Nowy edytor map wymaga aktualnej gry OpenTzar (WMP-1 lub nowszej). Stary edytor nie zostanie uruchomiony.",false);
   launcherPage=false;remote=null;Page(1);return;
  }
  if(campaign&&!Dialog("Kampanie otworzysz w natywnym edytorze OpenTzara: menu Plik → Edytor kampanii.",true))return;
  RunNativeEditor();
 }
 async void RunNativeEditor(){await Job(()=>{
  EnsureClosed();
  if(!Original(prefs.path))throw new IOException("Wskaż folder oryginalnego Tzara w ustawieniach.");
  if(!HasNativeEditor(ReadState(Game)))throw new IOException("Zaktualizuj grę do wersji z natywnym edytorem map.");
  VerifyAssets();SaveGameSettings();
  var editor=new ProcessStartInfo(Path.Combine(Game,"OpenTzar.exe"),NativeEditorArguments(UserData,prefs.path)){WorkingDirectory=Game,UseShellExecute=false};SetGameModEnvironment(editor,ReadState(Game),false,false,ModOn(GateId),false,false,ModOn(IronId),ModOn(SiegeId));
  editor.EnvironmentVariables.Remove("OT_PF_MOD");
  SetRenderer(editor,ReadState(Game),prefs.renderer);
  var p=Process.Start(editor);
  if(p==null)throw new IOException("Nie udało się uruchomić edytora OpenTzara.");
  using(p){if(p.WaitForExit(1500))throw new IOException("Edytor OpenTzara zakończył pracę z błędem "+p.ExitCode+". Sprawdź logi w folderze UserData.");}
  Say("Uruchomiono natywny edytor map OpenTzara.");
 });}
 void SavePrefs(){string previous=LoadPrefs().channel;AtomicWrite(PrefFile,Json.Serialize(prefs));dirty=false;SaveGameSettings();ApplyWindowMode();if(previous!=prefs.channel)remote=null;Say("Zapisano ustawienia.");}
 void ChoosePath(){using(var d=new FolderBrowserDialog()){d.Description="Wskaż folder oryginalnego Tzara";if(Directory.Exists(prefs.path))d.SelectedPath=prefs.path;if(d.ShowDialog(this)==DialogResult.OK){prefs.path=d.SelectedPath;pathBox.Text=prefs.path;dirty=true;Invalidate();}}}
 bool Dialog(string message,bool confirm){using(var f=new Form()){f.Text="OpenTzar";f.StartPosition=FormStartPosition.CenterParent;f.FormBorderStyle=FormBorderStyle.FixedDialog;f.ClientSize=new Size(520,175);f.BackColor=Stone;f.ForeColor=Gold;f.Font=new Font("Georgia",11);f.MaximizeBox=false;f.MinimizeBox=false;var l=new Label{Text=message,AutoSize=false,Bounds=new Rectangle(16,12,488,100),ForeColor=Gold};f.Controls.Add(l);var ok=new Button{Text=confirm?"POTWIERDŹ":"OK",DialogResult=DialogResult.OK,Bounds=new Rectangle(130,123,125,36),FlatStyle=FlatStyle.Flat,BackColor=Stone,ForeColor=Gold};ok.FlatAppearance.BorderColor=Rim;ok.FlatAppearance.MouseOverBackColor=Color.FromArgb(49,44,35);ok.FlatAppearance.MouseDownBackColor=Stone;f.Controls.Add(ok);f.AcceptButton=ok;if(confirm){var no=new Button{Text="ANULUJ",DialogResult=DialogResult.Cancel,Bounds=new Rectangle(265,123,125,36),FlatStyle=FlatStyle.Flat,BackColor=Stone,ForeColor=Gold};no.FlatAppearance.BorderColor=Rim;no.FlatAppearance.MouseOverBackColor=Color.FromArgb(49,44,35);no.FlatAppearance.MouseDownBackColor=Stone;f.Controls.Add(no);f.CancelButton=no;}return f.ShowDialog(this)==DialogResult.OK;}}
 public StoneLauncher():this(false){}
 StoneLauncher(bool preview){
  previewLayout=preview;
  if(preview){prefs=new Preferences{path="",automatic=false};local=new ReleaseInfo{version="WMP-1.1",channel="PUBLICZNY"};}
  else{Recover();MigrateUserData();prefs=LoadPrefs();local=ReadState(Game);modStates=ReadModStates(ModState);}
  for(int i=0;i<skins.Length;i++){string p=Path.Combine(AppDir,"skin",SkinNames[i]);if(!File.Exists(p))throw new IOException("Brak zaakceptowanej grafiki: "+p);using(var b=new Bitmap(p))skins[i]=new Bitmap(b);}
  Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);Text="OpenTzar";BackColor=Color.Black;DoubleBuffered=true;KeyPreview=true;StartPosition=FormStartPosition.CenterScreen;FormBorderStyle=FormBorderStyle.FixedSingle;MaximizeBox=false;AutoScaleMode=AutoScaleMode.None;
  var wa=Screen.PrimaryScreen.WorkingArea;int h=Math.Min(850,wa.Height-65);ClientSize=new Size((int)(h*1088.0/CanvasHeight),h);
  pathBox=new TextBox{Visible=false,BackColor=Stone,ForeColor=Gold,BorderStyle=BorderStyle.FixedSingle,Font=new Font("Georgia",10),Text=prefs.path};pathBox.TextChanged+=(s,e)=>{prefs.path=pathBox.Text;dirty=true;Invalidate();};Controls.Add(pathBox);pathBox.Leave+=(s,e)=>{pathBox.Hide();Invalidate();};pathBox.KeyDown+=(s,e)=>{if(e.KeyCode==Keys.Enter||e.KeyCode==Keys.Escape){e.SuppressKeyPress=true;pathBox.Hide();Invalidate();}};ApplyWindowMode();
  Shown+=async(s,e)=>{try{if(prefs.desktopShortcut!=false)Shortcut(Application.ExecutablePath,LauncherInstallRoot(prefs));}catch(Exception ex){Say("Skrót: "+ex.Message);}if(prefs.automatic)await Job(()=>{try{Check();}catch(Exception ex){Say(ex.Message);}try{CheckLauncher();}catch{};});};FormClosing+=(s,e)=>{if(busy){e.Cancel=true;}else if(dirty&&!Dialog("Masz niezapisane ustawienia. Zamknąć launcher?",true))e.Cancel=true;};
 }
 void ApplyWindowMode(){
  var area=Screen.FromControl(this).Bounds;
  WindowState=FormWindowState.Normal;FormBorderStyle=FormBorderStyle.None;Bounds=area;
  if(tab==2)PositionPath();Invalidate();
 }

 void PositionPath(){var r=L(790,695,380,36);pathBox.Bounds=new Rectangle((int)(Ox+(r.X-280)*Sx),(int)(Oy+r.Y*Sy),(int)(r.Width*Sx),(int)(r.Height*Sy));}
 bool NewGame(){return remote!=null&&(local==null||local.full_sha256!=remote.full_sha256);}
 bool updateMenuOpen;
 void UpdateMenu(){updateMenuOpen=!updateMenuOpen;focus=-1;Invalidate();}
 void SelectUpdate(bool launcher){launcherPage=launcher;updateMenuOpen=false;focus=-1;Invalidate();}
 void StoneFill(Graphics g,RectangleF r){
  // Dedicated neutral crop from the supplied concept sheet, no weapons, letters or borders.
  using(var brush=new TextureBrush(neutralStone,WrapMode.TileFlipXY)){
   brush.ScaleTransform(1.25f,1.25f);
   g.FillRectangle(brush,r);
  }
  using(var shade=new SolidBrush(Color.FromArgb(25,12,10,7)))g.FillRectangle(shade,r);
 }
 // The frame comes from the approved original artwork, not a drawn grey rectangle.
 void CleanButton(Graphics g,RectangleF r,string label,float size,bool glow){
  DrawSkin(g,skins[1],r,518,784,608,58);
  // Only replace the baked caption; keep the rim and shape of the actual button.
  var face=R(r.X+Math.Min(16,r.Width/8),r.Y+r.Height*.22f,r.Width-2*Math.Min(16,r.Width/8),r.Height*.56f);
  FillOriginalStone(g,face);
  PaintText(g,face,label,size,true,glow?Color.FromArgb(245,180,73):Color.FromArgb(209,171,105));
 }
 // The only panel texture is sampled from between the original Play controls.
 // Coordinates match the approved 1648x928 artwork space.
 void FillOriginalStone(Graphics g,RectangleF r){
  if(panelStone==null){
   panelStone=new Bitmap(218,65,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
   using(var tile=Graphics.FromImage(panelStone)){
    tile.InterpolationMode=InterpolationMode.HighQualityBicubic;
    DrawSkin(tile,skins[0],R(0,0,109,65),414,629,109,65);
    DrawSkin(tile,skins[0],R(109,0,109,65),1125,628,109,65);
    // Blend the two overlapping samples so the seam is not a straight brightness jump.
    using(var blend=new Bitmap(28,65,System.Drawing.Imaging.PixelFormat.Format32bppArgb)){
     using(var bg=Graphics.FromImage(blend))DrawSkin(bg,skins[0],R(0,0,28,65),1125,628,28,65);
     for(int y=0;y<65;y++)for(int x=0;x<28;x++){
      var c=blend.GetPixel(x,y);blend.SetPixel(x,y,Color.FromArgb(x*255/27,c));
     }
     tile.DrawImageUnscaled(blend,81,0);
    }
   }
  }
  using(var brush=new TextureBrush(panelStone,WrapMode.TileFlipXY))g.FillRectangle(brush,r);
 }
 void PaintPanelStone(Graphics g){
  // Keep the original frame and original raster buttons. Replace the panel as one layer;
  // then draw labels without any texture or solid fill behind individual labels.
  float y=tab==2||tab==3?442:494;
  var panel=L(400,y,846,855-y);
  var saved=g.Save();
  try{
   g.SetClip(panel,CombineMode.Intersect);
   if(tab==0){
    foreach(var r in new[]{L(537,629,577,74),L(428,708,387,61),L(832,708,387,61),L(428,791,387,54),L(832,791,387,54)})g.ExcludeClip(Rectangle.Round(r));
   }else if(tab==1){
    g.ExcludeClip(Rectangle.Round(L(457,695,733,78)));
   }else if(tab==2){
    foreach(var r in new[]{L(865,439,151,43),L(1044,439,170,43),L(852,485,47,38),L(1169,485,47,38),
      L(852,525,47,38),L(1169,525,47,38),L(865,602,151,43),L(1044,602,170,43),L(843,648,373,38),
      L(1173,690,68,49),L(405,798,194,52),L(609,798,289,52),L(896,798,349,52)})
     g.ExcludeClip(Rectangle.Round(r));
   }
   FillOriginalStone(g,panel);
  }finally{g.Restore(saved);}
 }
 void ActionButton(Graphics g,float x,float y,float w,float h,string label,float size,Action action,bool glow=false){
  var r=L(x,y,w,h);CleanButton(g,r,label,size,glow);
  if(action!=null)Add(r,action,label);
 }
 // The separately reviewed MSI is opened through the browser with normal Windows
 // installation UI. No automatic unsigned MSI installation or trust-policy change.
 const string BetaMsiUrl=Prefix+"multi-beta-v0.31-unified/OpenTzar_Multiplayer_Beta_0.31_Windows_x64.msi";
 const string BetaPayloadId="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
 RectangleF[] MultiplayerBounds(){return new[]{L(418,508,258,54),L(692,508,258,54),L(966,508,258,54)};}
 static readonly string[] PortalNames={"MULTIPLAYER","TV TZAR","RANKINGI"};
 static readonly string[] PortalPages={"lobby","tv","rank"};
 static string PortalArgs(string page){
  if(!PortalPages.Contains(page))throw new ArgumentException("Nieznana zakładka multiplayer.");
  return "--public --portal="+page;
 }
 Action<string> previewPortalRoute;
 void PaintMultiplayerPending(Graphics g){
  for(int i=0;i<PortalNames.Length;i++){
   string page=PortalPages[i];
   ActionButton(g,418+i*274,508,258,54,PortalNames[i],22,()=>RunMultiBeta(page),i==0);
  }
 }
 public class BetaRelease {public string payloadId,productCode;public Dictionary<string,string> files;}
 static BetaRelease ReadBeta(){
  using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("multi.beta")){
   if(stream==null)throw new IOException("Brak manifestu wersji beta.");
   using(var reader=new StreamReader(stream)){
    var m=Json.Deserialize<BetaRelease>(reader.ReadToEnd());
    if(m==null||m.payloadId!=BetaPayloadId||m.files==null||m.files.Count!=3||!m.files.ContainsKey("OpenTzar-FINAL-RC2.exe")||!m.files.ContainsKey("opentzar_direct_transport.dll")||!m.files.ContainsKey("Game/OpenTzar.exe")||m.files["Game/OpenTzar.exe"]!="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")throw new IOException("Nieprawidłowy manifest beta.");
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
 void LaunchMultiBeta(string page){
  if(multiBetaProcess!=null&&!multiBetaProcess.HasExited)throw new IOException("Multiplayer jest już uruchomiony.");
  var m=ReadBeta();
  string dir=Path.Combine(Root,"MultiBeta",m.payloadId);
  if(!Directory.Exists(dir)){
   Say("Pobierz instalator beta 0.31 w przeglądarce. Po instalacji wybierz ponownie zakładkę multiplayer.");
   Process.Start(new ProcessStartInfo(BetaMsiUrl){UseShellExecute=true});return;
  }
  Say("Sprawdzanie plików multiplayer...");
  if(!VerifiedBeta(dir,m))throw new IOException("Pliki beta są niepełne lub zmienione. Napraw instalację z oficjalnego MSI; nie wyłączaj zabezpieczeń.");
  string exe=Safe(dir,"OpenTzar-FINAL-RC2.exe");
  CheckDownloaded(exe,BetaMsiUrl);
  if(!Match(exe,m.files["OpenTzar-FINAL-RC2.exe"]))throw new IOException("Plik klienta zmienił się po kontroli.");
  var p=new ProcessStartInfo(exe,PortalArgs(page)){UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=dir};
  if(Original(prefs.path))p.EnvironmentVariables["OT13_SOURCE"]=Path.GetFullPath(prefs.path);
  else p.EnvironmentVariables.Remove("OT13_SOURCE");
  multiBetaProcess=Process.Start(p);
  Say("Multiplayer uruchomiony. Zaloguj się lub utwórz konto.");
 }
 bool portalWait31;
 async void RunMultiBeta(string page){
  if(previewLayout&&previewPortalRoute!=null){previewPortalRoute(page);return;}
  if(busy||portalWait31)return;
  await Job(()=>LaunchMultiBeta(page));
  var child=multiBetaProcess;
  if(child==null||child.HasExited)return;
  portalWait31=true;Hide();
  try{await Task.Run(()=>child.WaitForExit());}
  finally{portalWait31=false;if(!IsDisposed){Show();Activate();}multiBetaProcess=null;child.Dispose();}
 }
 static readonly Color Ink=Color.FromArgb(215,178,111),MutedInk=Color.FromArgb(184,166,135);
 void Heading(Graphics g,float y,string title){PaintText(g,L(412,y,824,38),title,25,true,Ink);}
 void Rule(Graphics g,float x,float y,float w){var r=L(x,y,w,1);using(var p=new Pen(Color.FromArgb(136,103,63),1))g.DrawLine(p,r.X,r.Y,r.Right,r.Y);}
 static Dictionary<string,bool> ReadModStates(string path){
  if(!File.Exists(path))return new Dictionary<string,bool>();
  try{var s=Json.Deserialize<Dictionary<string,bool>>(File.ReadAllText(path))??new Dictionary<string,bool>();
   bool on;if(!s.TryGetValue(IronId,out on)||!on)s.Remove(SiegeId);
   return s;}
  catch(ArgumentException){return new Dictionary<string,bool>();}
  catch(InvalidOperationException){return new Dictionary<string,bool>();}
 }
 static void SetModState(string path,Dictionary<string,bool> states,string id,bool enabled){
  var copy=new Dictionary<string,bool>(states);copy[id]=enabled;
  AtomicWrite(path,Json.Serialize(copy));states[id]=enabled;
 }
 void ModSwitch(Graphics g,RectangleF r,bool enabled,bool available){
  CleanButton(g,r,"",16,false);
  float tw=76,th=24,x=r.Right-tw-13,y=r.Y+(r.Height-th)/2;
  var rail=R(x,y,tw,th);
  using(var b=new LinearGradientBrush(rail,enabled?Color.FromArgb(106,79,31):Color.FromArgb(44,40,30),Color.FromArgb(20,18,14),LinearGradientMode.Vertical))g.FillRectangle(b,rail);
  using(var p=new Pen(enabled?Ink:Rim,1.5f))g.DrawRectangle(p,rail.X,rail.Y,rail.Width,rail.Height);
  var thumb=R(x+(enabled?tw-28:3),y+3,25,th-6);
  using(var b=new LinearGradientBrush(thumb,enabled?Color.FromArgb(225,166,63):Color.FromArgb(131,115,81),Color.FromArgb(79,57,25),LinearGradientMode.Vertical))g.FillRectangle(b,thumb);
  using(var p=new Pen(enabled?Ink:Rim))g.DrawRectangle(p,thumb.X,thumb.Y,thumb.Width,thumb.Height);
  PaintText(g,R(r.X+8,r.Y,r.Width-tw-24,r.Height),enabled?"ON":available?"OFF":"—",17,true,enabled?Ink:MutedInk);
 }
 void PaintMods(Graphics g){
  Heading(g,510,"MODY OPENTZARA");Rule(g,465,557,718);
  const int perPage=3;
  int pages=Math.Max(0,ModCatalog.Length-perPage);
  for(int row=0;row<perPage&&modPage+row<ModCatalog.Length;row++){
   var mod=ModCatalog[modPage+row];
   bool formations=mod.Id==FormationsId;
   bool supported=mod.Id==IronId?HasCapability(local,IronCapability):mod.Id==SiegeId?(HasCapability(local,IronCapability)&&HasCapability(local,SiegeCapability)):mod.Id==CannonId?HasCapability(local,CannonCapability):mod.Id==ModesId?HasCapability(local,ModesCapability):mod.Id==GateId?SupportsGates(local):formations?SupportsFormations(local):SupportsPathfinding(local);
   bool available=supported&&(!formations||PfOn());
   bool saved=ModOn(mod.Id),enabled=available&&saved;
   int y=571+row*77;
   P(g,443,y,550,26,mod.Title,21);
   P(g,443,y+25,550,23,mod.Summary,16);
   string reason=!supported?"Najpierw zaktualizuj grę na kanale PUBLICZNYM.":
    formations&&!PfOn()?(saved?"Wstrzymano. Włącz „Ulepszone poruszanie”, aby wznowić.":"Najpierw włącz „Ulepszone poruszanie”."):"";
   if(reason.Length>0)P(g,443,y+48,758,19,reason,15);
   var r=L(1010,y+3,204,44);ModSwitch(g,r,enabled,available);
   if(available)Add(r,()=>{
    string warning=mod.Id==SiegeId&&!saved&&!ModOn(IronId)?NeedIron:
     mod.Id==IronId&&saved&&ModOn(SiegeId)?NeedSiegeOff:null;
    if(warning!=null){
     if(modWarning!=null)modWarning(warning);
     else MessageBox.Show(this,warning,"Zależność modów",MessageBoxButtons.OK,MessageBoxIcon.Information);
     return;
    }
    SetModState(modStateWritePath,modStates,mod.Id,!saved);
    focus=-1;
    Say(mod.Title+": "+(!saved?"ON":"OFF")+". Zadziała od następnego uruchomienia gry.");Invalidate();
   },mod.Title+(saved?" – wyłącz":" – włącz"));
  }
  Rule(g,465,817,718);P(g,445,825,758,35,"Zmiana działa od następnego uruchomienia gry.",17,true);
  if(!SupportsFormations(local)||!SupportsGates(local)||(modPage>0&&(!HasCapability(local,ModesCapability)||!HasCapability(local,CannonCapability))))ActionButton(g,1009,729,205,41,"SPRAWDŹ AKTUALIZACJĘ GRY",12,()=>{launcherPage=false;Page(1);});
  if(modPage>0)ActionButton(g,444,773,175,35,"W GÓRĘ",16,()=>ScrollMods(-1));
  P(g,620,774,400,32,"Kółko myszy    "+(modPage+1)+"–"+Math.Min(ModCatalog.Length,modPage+3)+" / "+ModCatalog.Length,16,true);
  if(modPage<pages)ActionButton(g,1030,773,181,35,"W DÓŁ",16,()=>ScrollMods(1));
 }
 float Sx{get{return Math.Max(0.01f,Math.Min(ClientSize.Width/1088f,ClientSize.Height/(float)CanvasHeight));}}float Sy{get{return Sx;}}
 float Ox{get{return (ClientSize.Width-1088f*Sx)/2;}}float Oy{get{return (ClientSize.Height-CanvasHeight*Sy)/2;}}
 RectangleF R(float x,float y,float w,float h){return new RectangleF(x,y,w,h);}
 RectangleF L(float x,float y,float w,float h){float a=440,b=PanelStarts[tab],f=(928-a)/(928-b);return R(x,a+(y-b)*f,w,h*f);}
 void Add(RectangleF r,Action a,string n){hits.Add(new Hit(r,a,n));}
 void B(float x,float y,float w,float h,Action a,string n){Add(L(x,y,w,h),a,n);}
 void Page(int p){if(busy)return;updateMenuOpen=false;tab=p;focus=-1;pathBox.Hide();if(p==2){PositionPath();pathBox.Text=prefs.path;}Invalidate();if(p==1&&remote==null)StartCheck();}
 void EditPath(){PositionPath();pathBox.Text=prefs.path;pathBox.Show();pathBox.Focus();pathBox.SelectAll();}
 async void StartCheck(){await Job(()=>{try{Check();}catch(Exception e){Say(e.Message);}try{CheckLauncher();if(NewLauncher())Say("Dostępny launcher: "+launcherRemote.version);}catch{launcherRemote=null;}});}
 void StartInstall(){if(remote==null){StartCheck();return;}if(local!=null&&local.channel!=remote.channel&&!Dialog("Zainstalować wersję z kanału "+prefs.channel+"? Zostanie zachowana kopia poprzedniej wersji.",true))return;RunInstall(false);}
 async void RunInstall(bool repair){await Job(()=>Install(repair));}
 async void RunPlay(){if(busy)return;if(dirty)SavePrefs();soloExit31=0;await Job(Play);if(soloExit31==PortalHandoff31)RunMultiBeta("lobby");}
 async void RunVerify(){await Job(VerifyAssets);}
 async void RunRestore(){if(Dialog("Przywrócić poprzednią instalację? Ustawienia i zapisy pozostaną zachowane.",true))await Job(Restore);}
 void PaintText(Graphics g,RectangleF r,string s,float size,bool centered,Color color){using(var f=new Font("Georgia",size,FontStyle.Regular,GraphicsUnit.Pixel))using(var brush=new SolidBrush(color))using(var shadow=new SolidBrush(Color.FromArgb(12,12,10)))using(var sf=new StringFormat{Alignment=centered?StringAlignment.Center:StringAlignment.Near,LineAlignment=StringAlignment.Center,Trimming=StringTrimming.EllipsisCharacter}){g.DrawString(s,f,shadow,R(r.X+1,r.Y+1,r.Width,r.Height),sf);g.DrawString(s,f,brush,r,sf);}}
 void P(Graphics g,float x,float y,float w,float h,string s,float size,bool center=false){PaintText(g,L(x,y,w,h),s,size,center,MutedInk);}
 void MarkOriginalSwitch(Graphics g,float x,float y,float w,float h,bool active){
  if(!active)return;
  var r=L(x,y,w,h);using(var pen=new Pen(Color.FromArgb(230,174,79),1.6f))g.DrawLine(pen,r.Left+8,r.Bottom-2,r.Right-8,r.Bottom-2);
 }
 void DrawSkin(Graphics g,Bitmap b,RectangleF dst,float x,float y,float w,float h){g.DrawImage(b,dst,R(x*b.Width/1648,y*b.Height/928,w*b.Width/1648,h*b.Height/928),GraphicsUnit.Pixel);}
 protected override void OnPaint(PaintEventArgs e){base.OnPaint(e);var g=e.Graphics;g.InterpolationMode=InterpolationMode.HighQualityBicubic;g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;g.ResetTransform();g.ResetClip();g.Clear(Color.Black);using(var tile=new TextureBrush(neutralStone,WrapMode.TileFlipXY)){g.FillRectangle(tile,ClientRectangle);}using(var shade=new SolidBrush(Color.FromArgb(110,0,0,0)))g.FillRectangle(shade,ClientRectangle);g.SetClip(new RectangleF(Ox,Oy,1088*Sx,CanvasHeight*Sy));g.TranslateTransform(Ox,Oy);g.ScaleTransform(Sx,Sy);g.TranslateTransform(-280,0);
  hits.Clear();
  DrawSkin(g,skins[0],R(0,0,1648,440),0,0,1648,440);
  DrawSkin(g,skins[tab==4?0:tab],R(0,440,1648,488),0,PanelStarts[tab],1648,928-PanelStarts[tab]);
  var badge=R(1216,402,107,28);FillOriginalStone(g,badge);PaintText(g,badge,Display(local),20,true,Ink);
  PaintPanelStone(g);
  for(int i=0;i<NavPages.Length;i++){
   int page=NavPages[i];var r=R(634,166+i*50,380,46);
   Add(r,()=>Page(page),Tabs[page]);
   if(page==tab){using(var p=new Pen(Rim,1))g.DrawRectangle(p,r.X+6,r.Y+4,r.Width-12,r.Height-8);}
  }
  if(NewGame()||NewLauncher())PaintText(g,R(976,218,32,40),"!",27,true,Color.FromArgb(255,207,95));
  if(tab==0){
   // Play action artwork below y=619 remains exactly as shipped in the original skin.

   bool installed=ExistsGame()||previewLayout,original=Original(prefs.path)||previewLayout;
   PaintMultiplayerPending(g);
   P(g,425,570,795,35,(installed?Display(local):"Do zainstalowania")+"  •  "+(original?"Oryginalny Tzar wykryty":"Wskaż oryginalnego Tzara"),20,true);
   if(installed)B(542,635,567,64,RunPlay,"Uruchom grę");
   else{CleanButton(g,L(542,635,567,64),"ZAINSTALUJ GRĘ",29,true);B(542,635,567,64,()=>RunInstall(false),"Zainstaluj grę");}
   B(432,712,380,56,()=>Editor(false),"EDYTOR MAP");
   B(836,712,381,56,()=>Editor(true),"Kampanie w edytorze");
   B(432,793,380,47,RunVerify,"Sprawdź zasoby");B(836,793,381,47,()=>{Directory.CreateDirectory(Game);Process.Start("explorer.exe",Game);},"Otwórz folder gry");
  }else if(tab==1){
   CleanButton(g,R(600,440,448,65),launcherPage?"AKTUALIZUJ LAUNCHER  ▼":"AKTUALIZUJ GRĘ  ▼",25,launcherPage?NewLauncher():NewGame());
   Add(R(600,440,448,65),UpdateMenu,"Wybierz rodzaj aktualizacji");
   var bak=ReadState(Backup);
   P(g,464,510,388,35,launcherPage?"Kanał: LAUNCHER":"Kanał: "+prefs.channel,21);
   P(g,464,550,388,35,"Obecna wersja: "+(launcherPage?LauncherVersion:Display(local)),21);
   P(g,464,590,388,35,"Dostępna: "+(launcherPage?(launcherRemote==null?"nie sprawdzono":(NewLauncher()?launcherRemote.version:LauncherVersion)):(remote==null?"nie sprawdzono":remote.version)),21);
   P(g,464,630,388,36,launcherPage?"Gra i zapisy bez zmian":"Kopia: "+(bak==null?"brak kopii":bak.version+" — gotowa"),19);
   PaintText(g,L(885,507,340,36),launcherPage?"Aktualizacja launchera":"Co dodaje aktualizacja:",22,false,Ink);
   P(g,885,546,342,132,launcherPage?(NewLauncher()?"Nowa wersja launchera jest dostępna.":(launcherCheckError!=""?launcherCheckError:"Sprawdź dostępność aktualizacji launchera.")):(remote==null?"Sprawdź dostępność aktualizacji.":remote.notes),19);
   var main=L(468,697,711,72);
   string action=launcherPage?(NewLauncher()?"AKTUALIZUJ LAUNCHER":launcherRemote==null?"SPRAWDŹ AKTUALIZACJĘ":"MASZ AKTUALNĄ WERSJĘ"):(remote==null?"SPRAWDŹ AKTUALIZACJĘ":NewGame()?"POBIERZ AKTUALIZACJĘ":"MASZ AKTUALNĄ WERSJĘ");
   // Both ready-to-download pages use the original textured CTA and
   // gilded triangle intact. The section title identifies what will update.
   bool ready=launcherPage?NewLauncher():NewGame();
   if(!ready){
    var caption=L(549,708,588,47);FillOriginalStone(g,caption);PaintText(g,caption,action,25,true,Ink);
   }
   if(launcherPage)Add(main,RunLauncherUpdate,action);else Add(main,NewGame()?(Action)StartInstall:StartCheck,action);
   // The old single wide action is split into two actual buttons, in the same stone style.

   CleanButton(g,L(522,786,300,56),"LISTA ZMIAN GRY",20,false);
   B(522,786,300,56,()=>Dialog(remote==null?"Brak listy zmian.":remote.notes,false),"Pełna lista zmian");
   CleanButton(g,L(830,786,302,56),launcherPage?"SPRAWDŹ GRĘ":"SPRAWDŹ LAUNCHER",18,launcherPage?NewGame():NewLauncher());
   B(830,786,302,56,()=>{launcherPage=!launcherPage;focus=-1;Invalidate();StartCheck();},"Sprawdź drugi rodzaj aktualizacji");
  }else if(tab==2){
   string[] settingLabels={"Pełny ekran gry","Rozdzielczość","Język","Głośność","Sprawdzanie aktualizacji","Kanał aktualizacji","Folder oryginalnego Tzara"};
   for(int row=0;row<settingLabels.Length;row++)PaintText(g,L(430,448+40*row,365,31),settingLabels[row],21,false,Ink);
   MarkOriginalSwitch(g,867,444,145,35,!prefs.fullscreen);MarkOriginalSwitch(g,1047,444,157,35,prefs.fullscreen);
   B(867,444,145,35,()=>{prefs.fullscreen=false;dirty=true;Invalidate();},"Pełny ekran – wyłącz");
   B(1047,444,157,35,()=>{prefs.fullscreen=true;dirty=true;Invalidate();},"Pełny ekran – włącz");
   P(g,898,490,270,30,Res[prefs.resolution,0]+"x"+Res[prefs.resolution,1],21,true);B(854,490,42,30,()=>{prefs.resolution=(prefs.resolution+4)%5;dirty=true;Invalidate();},"Rozdzielczość wstecz");B(1170,490,40,30,()=>{prefs.resolution=(prefs.resolution+1)%5;dirty=true;Invalidate();},"Rozdzielczość dalej");
   P(g,898,530,270,30,Languages[prefs.language],21,true);B(854,530,42,30,()=>{prefs.language=(prefs.language+7)%8;dirty=true;Invalidate();},"Język wstecz");B(1170,530,40,30,()=>{prefs.language=(prefs.language+1)%8;dirty=true;Invalidate();},"Język dalej");
   var vr=L(800,572,370,27);using(var p=new Pen(Rim,4))g.DrawLine(p,vr.Left,vr.Y+vr.Height/2,vr.Right,vr.Y+vr.Height/2);using(var b=new SolidBrush(Gold))g.FillRectangle(b,vr.Left+vr.Width*prefs.volume/100-6,vr.Top,12,vr.Height);P(g,1173,568,60,33,prefs.volume+"%",19,true);B(795,568,380,36,()=>{},"Głośność");
   MarkOriginalSwitch(g,867,606,145,36,!prefs.automatic);MarkOriginalSwitch(g,1047,606,157,36,prefs.automatic);
   B(867,606,145,36,()=>{prefs.automatic=false;dirty=true;Invalidate();},"Automatyczne aktualizacje – wyłącz");
   B(1047,606,157,36,()=>{prefs.automatic=true;dirty=true;Invalidate();},"Automatyczne aktualizacje – włącz");
   MarkOriginalSwitch(g,850,652,175,29,prefs.channel=="TESTOWY");MarkOriginalSwitch(g,1044,652,160,29,prefs.channel=="PUBLICZNY");B(850,650,175,34,()=>{prefs.channel="TESTOWY";remote=null;dirty=true;Invalidate();},"Kanał testowy");B(1044,650,160,34,()=>{prefs.channel="PUBLICZNY";remote=null;dirty=true;Invalidate();},"Kanał publiczny");
   PaintText(g,L(797,695,366,36),prefs.path,17,false,Gold);B(790,692,380,42,EditPath,"Edytuj ścieżkę");
   B(1180,695,52,37,ChoosePath,"Wybierz folder");
   var graphics=L(784,739,453,51);
   CleanButton(g,graphics,"Grafika: "+RendererNames[prefs.renderer]+"  ›",19,prefs.renderer==2);
   Add(graphics,NextRenderer,"Zmień tryb grafiki");
   CleanButton(g,L(428,739,340,51),Original(prefs.path)?"Tzar.exe wykryty":"Sprawdź folder Tzara",19,false);
   B(428,739,340,51,()=>{Dialog(Original(prefs.path)?"Znaleziono Tzar.exe":"Nie znaleziono Tzar.exe",false);Invalidate();},"Weryfikuj ścieżkę");
   B(410,802,186,46,()=>{try{SavePrefs();}catch(Exception ex){Dialog(ex.Message,false);}},"Zapisz");
   B(614,802,275,46,()=>{if(Dialog("Przywrócić domyślne ustawienia?",true)){prefs=new Preferences();pathBox.Text=prefs.path;remote=null;dirty=true;Invalidate();}},"Przywróć domyślne");
   B(900,802,342,46,RunRestore,"Przywróć poprzednią wersję");
  }else if(tab==3){
   Heading(g,455,"Launcher do zarządzania grą OpenTzar");Rule(g,448,505,752);
   string[] names={"Wersja launchera:","Wersja gry:","Kanał aktualizacji:","Gra bazowa:","Folder oryginalnego Tzara:","Funkcje:"};
   string[] values={LauncherVersion,Display(local),prefs.channel,Original(prefs.path)?"Oryginalny Tzar wykryty":"Nie znaleziono Tzar.exe",prefs.path,"Gra, aktualizacje, mody i ustawienia"};
   for(int row=0;row<names.Length;row++){int yy=518+row*40;PaintText(g,L(449,yy,296,29),names[row],20,false,Ink);P(g,751,yy,459,29,values[row],row==4?17:19);}
   Rule(g,448,769,752);P(g,435,784,777,43,"Wymaga oryginalnej gry Tzar: The Burden of the Crown.",20,true);
  }else{
   CleanButton(g,R(615,440,418,54),"MODY",26,false);PaintMods(g);
  }
  if(tab==1&&updateMenuOpen){
   var first=R(600,505,448,51);var second=R(600,556,448,51);
   CleanButton(g,first,"AKTUALIZUJ GRĘ"+(NewGame()?"  !":""),23,NewGame());
   CleanButton(g,second,"AKTUALIZUJ LAUNCHER"+(NewLauncher()?"  !":""),23,NewLauncher());
   hits.Clear();Add(R(600,440,448,65),UpdateMenu,"Zamknij menu");Add(first,()=>SelectUpdate(false),"Aktualizuj grę");Add(second,()=>SelectUpdate(true),"Aktualizuj launcher");
  }
  // Independent footer: never paint a rectangular texture patch over the original stone frame.
  g.FillRectangle(Brushes.Black,R(280,928,1088,CanvasHeight-928));
  g.DrawImage(footerArt,StatusBounds,StatusArtRect,GraphicsUnit.Pixel);
  g.DrawImage(footerArt,ExitBounds,ExitArtRect,GraphicsUnit.Pixel);
  PaintText(g,R(350,944,700,34),String.IsNullOrEmpty(status)?"Gotowy":status,18,true,Gold);
  Add(ExitBounds,()=>Close(),"Wyjście");
  if(focus>=0&&focus<hits.Count){var h=hits[focus].r;using(var pen=new Pen(Gold,1))g.DrawRectangle(pen,h.X+2,h.Y+2,h.Width-4,h.Height-4);}
 }
 PointF Logical(Point p){return new PointF((p.X-Ox)/Sx+280,(p.Y-Oy)/Sy);}
 protected override void OnMouseMove(MouseEventArgs e){base.OnMouseMove(e);var p=Logical(e.Location);if(dragVolume&&tab==2){var r=L(800,572,370,27);prefs.volume=Math.Max(0,Math.Min(100,(int)((p.X-r.X)*100/r.Width)));dirty=true;Invalidate();}Cursor=!busy&&hits.Any(h=>h.r.Contains(p))?Cursors.Hand:Cursors.Default;}
 protected override void OnMouseDown(MouseEventArgs e){base.OnMouseDown(e);if(busy||e.Button!=MouseButtons.Left)return;var p=Logical(e.Location);if(tab==2&&L(795,568,380,36).Contains(p)){dragVolume=true;Capture=true;OnMouseMove(e);return;}var h=hits.FirstOrDefault(x=>x.r.Contains(p));if(h!=null){try{h.action();}catch(Exception ex){Dialog(ex.Message,false);}}}
 protected override void OnMouseUp(MouseEventArgs e){dragVolume=false;Capture=false;base.OnMouseUp(e);}
 protected override bool ProcessCmdKey(ref Message msg,Keys key){if(key==Keys.Tab&&!pathBox.Focused){focus=(focus+1)%Math.Max(1,hits.Count);Invalidate();return true;}if(key==Keys.Enter&&focus>=0&&focus<hits.Count&&!busy&&!pathBox.Focused){try{hits[focus].action();}catch(Exception ex){Dialog(ex.Message,false);}return true;}if(key==Keys.Escape&&updateMenuOpen){updateMenuOpen=false;Invalidate();return true;}if(key==Keys.Escape){Close();return true;}return base.ProcessCmdKey(ref msg,key);}
 protected override void Dispose(bool disposing){if(disposing){foreach(var b in skins)if(b!=null)b.Dispose();neutralStone.Dispose();footerArt.Dispose();if(panelStone!=null)panelStone.Dispose();tip.Dispose();}base.Dispose(disposing);}
 static bool InstallFirstRun(){
  var p=LoadPrefs();
  if(p.desktopShortcut.HasValue)return true;
  string defaultRoot=Path.Combine(Root,"Launcher");
  using(var f=new Form{Text="OpenTzar — instalacja",StartPosition=FormStartPosition.CenterScreen,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,MinimizeBox=false,ClientSize=new Size(650,310),BackColor=Stone,ForeColor=Gold,Font=new Font("Georgia",11),Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath)}){
   var header=new Label{Text="OpenTzar",Font=new Font("Georgia",38,FontStyle.Bold),ForeColor=Color.FromArgb(230,169,63),TextAlign=ContentAlignment.MiddleCenter,Bounds=new Rectangle(0,8,650,80)};
   var subtitle=new Label{Text="INSTALACJA LAUNCHERA",TextAlign=ContentAlignment.MiddleCenter,Bounds=new Rectangle(0,90,650,32)};
   var label=new Label{Text="Wybierz folder instalacji launchera:",Bounds=new Rectangle(30,135,590,27)};
   var folder=new TextBox{Text=defaultRoot,Bounds=new Rectangle(30,165,475,30),BackColor=Color.FromArgb(44,40,32),ForeColor=Gold};
   var browse=new Button{Text="WYBIERZ",Bounds=new Rectangle(515,163,105,34),FlatStyle=FlatStyle.Flat,ForeColor=Gold,BackColor=Stone};
   browse.Click+=(sender,e)=>{using(var d=new FolderBrowserDialog{Description="Folder instalacji OpenTzar",ShowNewFolderButton=true}){if(Directory.Exists(folder.Text))d.SelectedPath=folder.Text;if(d.ShowDialog(f)==DialogResult.OK)folder.Text=d.SelectedPath;}};
   var install=new Button{Text="ZAINSTALUJ",Bounds=new Rectangle(300,235,150,44),FlatStyle=FlatStyle.Flat,ForeColor=Gold,BackColor=Stone,DialogResult=DialogResult.OK};
   var cancel=new Button{Text="ANULUJ",Bounds=new Rectangle(465,235,155,44),FlatStyle=FlatStyle.Flat,ForeColor=Gold,BackColor=Stone,DialogResult=DialogResult.Cancel};
   f.Controls.AddRange(new Control[]{header,subtitle,label,folder,browse,install,cancel});f.AcceptButton=install;f.CancelButton=cancel;
   if(f.ShowDialog()!=DialogResult.OK)return false;
   string root=Path.GetFullPath(folder.Text),dest=Path.Combine(root,LauncherVersion),exe=Path.Combine(dest,"OpenTzarLauncher.exe");
   if(Directory.Exists(dest)&&!String.Equals(Path.GetFullPath(AppDir).TrimEnd(Path.DirectorySeparatorChar),dest.TrimEnd(Path.DirectorySeparatorChar),StringComparison.OrdinalIgnoreCase))throw new IOException("Folder tej wersji już istnieje. Wybierz inny folder.");
   if(!Directory.Exists(dest)){
    Directory.CreateDirectory(root);
    string temp=Path.Combine(root,"install-"+Guid.NewGuid().ToString("N"));
    try{Directory.CreateDirectory(temp);File.Copy(Application.ExecutablePath,Path.Combine(temp,"OpenTzarLauncher.exe"));
     Directory.CreateDirectory(Path.Combine(temp,"skin"));
     foreach(string name in SkinNames){string target=Path.Combine(temp,"skin",name),source=Path.Combine(AppDir,"skin",name);
      if(File.Exists(source))File.Copy(source,target);else using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("skin."+name)){if(stream==null)throw new IOException("Brak grafiki instalatora: "+name);using(var output=File.Create(target))stream.CopyTo(output);}
     }
     Directory.Move(temp,dest);
    }finally{Remove(temp);}
   }
   p.launcherInstallRoot=root;
   p.desktopShortcut=MessageBox.Show(f,"Launcher został zainstalowany. Utworzyć skrót OpenTzar na pulpicie?","OpenTzar",MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes;
   AtomicWrite(PrefFile,Json.Serialize(p));
   if(p.desktopShortcut==true)Shortcut(exe);
   if(!String.Equals(Application.ExecutablePath,exe,StringComparison.OrdinalIgnoreCase)){Process.Start(new ProcessStartInfo(exe,"--restart-after-update"){WorkingDirectory=dest,UseShellExecute=true});return false;}
   return true;
  }
 }
 static void SelfTestUi(string folder){
  Directory.CreateDirectory(folder);
  foreach(var id in new[]{"synthetic-toggle-state"}){
   string file=Path.Combine(folder,"state.json");var states=new Dictionary<string,bool>();
   SetModState(file,states,id,true);
   if(!ReadModStates(file)[id])throw new IOException("ON state not saved");
   SetModState(file,states,id,false);
   if(ReadModStates(file)[id])throw new IOException("OFF state not saved");
   File.Delete(file);
  }
  if(ModCatalog.Length!=7||ModCatalog[5].Id!=IronId||ModCatalog[6].Id!=SiegeId||ModCatalog[4].Id!=CannonId||ModCatalog[3].Id!=ModesId||ModCatalog[2].Id!=GateId||ModCatalog[0].Id!=PfId||ModCatalog[1].Id!=FormationsId)throw new IOException("Invalid mod catalogue");
  var supported=new ReleaseInfo{version="WMP-1.3",files=new Dictionary<string,string>{{PfCapability,new string('a',64)},{FormationsCapability,new string('b',64)},{GateCapability,new string('c',64)},{ModesCapability,new string('d',64)},{CannonCapability,new string('e',64)},{IronCapability,new string('f',64)},{SiegeCapability,new string('7',64)}}};
  var pfOnly=new ReleaseInfo{version="WMP-1.2",files=new Dictionary<string,string>{{PfCapability,new string('a',64)}}};
  var invalid=new ReleaseInfo{files=new Dictionary<string,string>{{FormationsCapability,new string('b',64)}}};
  var p=new ProcessStartInfo{UseShellExecute=false};
  foreach(bool iron in new[]{false,true})foreach(bool siege in new[]{false,true}){
   SetGameModEnvironment(p,supported,false,false,false,false,false,iron,siege);
   if(p.EnvironmentVariables["OT_IRON_TEST"]!=(iron?"1":"0")||p.EnvironmentVariables["OT_SIEGE"]!=(iron&&siege?"1":"0"))throw new IOException("Iron / siege dependency");
   SetGameModEnvironment(p,pfOnly,false,false,false,false,false,iron,siege);
   if(p.EnvironmentVariables["OT_IRON_TEST"]!="0"||p.EnvironmentVariables["OT_SIEGE"]!="0")throw new IOException("Unsupported client");
  }
  foreach(bool cannon in new[]{false,true}){
   SetGameModEnvironment(p,supported,false,false,false,false,cannon);
   if(p.EnvironmentVariables["OT_ARTILLERY"]!=(cannon?"1":"0"))throw new IOException("Artillery switch");
   SetGameModEnvironment(p,pfOnly,true,false,false,false,cannon);
   if(p.EnvironmentVariables["OT_ARTILLERY"]!="0")throw new IOException("Legacy artillery");
  }
  foreach(bool modes in new[]{false,true}){
   SetGameModEnvironment(p,supported,false,false,false,modes);
   if(p.EnvironmentVariables["OT_NEW_MODES"]!=(modes?"1":"0"))throw new IOException("Modes switch");
   SetGameModEnvironment(p,pfOnly,true,false,false,modes);
   if(p.EnvironmentVariables["OT_NEW_MODES"]!="0")throw new IOException("Legacy modes");
  }
  foreach(bool pf in new[]{false,true})foreach(bool forms in new[]{false,true}){
   p.EnvironmentVariables["OT_PF_MOD"]="inherited";
   p.EnvironmentVariables["OT_FORMATIONS"]="inherited";
   SetGameModEnvironment(p,supported,pf,forms);
   if(p.EnvironmentVariables["OT_PF_MOD"]!=(pf?"1":"0")||p.EnvironmentVariables["OT_FORMATIONS"]!=((pf&&forms)?"1":"0"))throw new IOException("Mod environment truth table");
  }
  p.WorkingDirectory=folder;
  foreach(bool pf in new[]{false,true})foreach(bool gates in new[]{false,true}){
   p.EnvironmentVariables["OT_MW_PROBA"]="1";
   p.EnvironmentVariables["OT_MAGIC_GATEWAYS"]="inherited";
   SetGameModEnvironment(p,supported,pf,false,gates);
   if(p.EnvironmentVariables.ContainsKey("OT_MW_PROBA")||p.EnvironmentVariables["OT_MAGIC_GATEWAYS"]!=(gates?Path.Combine(folder,"Mods","MagiczneWrota"):null))throw new IOException("Gate environment");
  }
  SetGameModEnvironment(p,pfOnly,true,true,true);
  if(p.EnvironmentVariables.ContainsKey("OT_MAGIC_GATEWAYS"))throw new IOException("Legacy game gates");
  if(p.EnvironmentVariables["OT_PF_MOD"]!="1"||p.EnvironmentVariables.ContainsKey("OT_FORMATIONS"))throw new IOException("PF-only game must not receive formations");
  p.EnvironmentVariables["OT_FORMATIONS"]="inherited";
  SetGameModEnvironment(p,invalid,true,true);
  if(p.EnvironmentVariables.ContainsKey("OT_PF_MOD")||p.EnvironmentVariables.ContainsKey("OT_FORMATIONS"))throw new IOException("Unsupported game must not inherit mod switches");
  string probe=Path.Combine(folder,"synthetic-launchers");
  string newer=Path.Combine(probe,"0.32","OpenTzarLauncher.exe");
  Directory.CreateDirectory(Path.GetDirectoryName(newer));
  File.WriteAllText(newer,"test placeholder, not launched");
  if(!IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,LauncherVersion)||
     IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.32")||
     IsNewerInstalledShortcut(Path.GetFullPath(newer),folder,LauncherVersion))
   throw new IOException("Incorrect versioned shortcut protection");
  var restart=RestartInfo(Path.GetFullPath(newer));
  if(restart.FileName!=Path.GetFullPath(newer)||restart.Arguments!="--restart-after-update"||
     restart.WorkingDirectory!=Path.GetDirectoryName(restart.FileName)||!restart.UseShellExecute)
   throw new IOException("Restart does not target the installed version");
  Remove(probe);
  using(var form=new StoneLauncher(true)){
   form.local=supported;
   form.modStateWritePath=Path.Combine(folder,"test-mods-"+Guid.NewGuid().ToString("N")+".json");
   foreach(var width in new[]{720,960,1920}){
    for(int page=0;page<Tabs.Length;page++){
     int height=width==1920?1080:width*3/4;
     form.tab=page;form.ClientSize=new Size(width,height);
     using(var bmp=new Bitmap(width,height))using(var g=Graphics.FromImage(bmp)){
      form.OnPaint(new PaintEventArgs(g,new Rectangle(0,0,width,height)));
      if(form.hits.Count<(page>=3?6:9))throw new IOException("Missing launch actions on page "+page);
      if(page==4&&(form.hits.Count!=9||form.ModOn(GateId)||form.PfOn()||form.ModOn(FormationsId)||form.hits.Any(h=>h.name=="Szyki – włącz")))throw new IOException("Expected pathfinding off and formations locked by default");
      if(page==2){
       var toggle=form.hits.Single(h=>h.name=="Zmień tryb grafiki");
       if(form.hits.Any(h=>h!=toggle&&h.r.IntersectsWith(toggle.r)))throw new IOException("Overlapping graphics selector");
       foreach(int expected in new[]{1,2,0}){
        toggle.action();
        if(form.prefs.renderer!=expected)throw new IOException("Graphics selector cycle");
       }
       form.dirty=false;
      }
      if(page==0){
       if(!form.hits.Any(h=>h.name.StartsWith("EDYTOR MAP"))||!form.hits.Any(h=>h.name=="Uruchom grę")||!form.hits.Any(h=>h.name=="Kampanie w edytorze"))throw new IOException("Missing original actions");
       var bounds=form.MultiplayerBounds();
       for(int i=0;i<PortalNames.Length;i++){
        var multi=form.hits.Single(h=>h.name==PortalNames[i]);
        if(!form.L(400,494,846,855-494).Contains(bounds[i])||multi.r!=bounds[i]||form.hits.Any(h=>h!=multi&&h.r.IntersectsWith(bounds[i])))
         throw new IOException("Portal action overlaps another control or is missing");
        var selected="";form.previewPortalRoute=x=>selected=x;multi.action();form.previewPortalRoute=null;
        if(selected!=PortalPages[i]||PortalArgs(selected)!="--public --portal="+PortalPages[i])throw new IOException("Incorrect direct route");
        var px=new Point((int)(form.Ox+(multi.r.X-280+multi.r.Width/2)*form.Sx),(int)(form.Oy+(multi.r.Y+multi.r.Height/2)*form.Sy));
        if(!multi.r.Contains(form.Logical(px)))throw new IOException("Scaled hit-test mismatch");
       }
       if(form.Sx!=form.Sy||form.Ox<-.001f||form.Oy<-.001f)throw new IOException("Aspect ratio incorrect");
       ReadBeta();
      }
      foreach(var h in form.hits){
       if(h.r.Left<280||h.r.Right>1368||h.r.Top<0||h.r.Bottom>CanvasHeight)throw new IOException("Action outside viewport: "+h.name);

      }
      if(width==960)bmp.Save(Path.Combine(folder,"launcher-page-"+page+".png"),System.Drawing.Imaging.ImageFormat.Png);if(width==1920&&page==0)bmp.Save(Path.Combine(folder,"launcher-wide.png"),System.Drawing.Imaging.ImageFormat.Png);
     }
    }
   }
   // Verify that the two available-update views render the exact same
   // original CTA pixels and retain separate click handlers and labels.
   form.tab=1;form.ClientSize=new Size(960,720);
   form.remote=new ReleaseInfo{version="WMP-99.0",full_sha256=new string('c',64),notes="Test",files=new Dictionary<string,string>()};
   form.launcherRemote=new LauncherRelease{version="0.32"};
   using(var gameCta=new Bitmap(960,720))using(var launcherCta=new Bitmap(960,720)){
    foreach(bool lp in new[]{false,true}){
     form.launcherPage=lp;var b=lp?launcherCta:gameCta;
     using(var g=Graphics.FromImage(b))form.OnPaint(new PaintEventArgs(g,new Rectangle(0,0,960,720)));
     if(!form.hits.Any(h=>h.name==(lp?"AKTUALIZUJ LAUNCHER":"POBIERZ AKTUALIZACJĘ")))
      throw new IOException("Missing update action");
     b.Save(Path.Combine(folder,lp?"launcher-update-action.png":"game-update-action.png"),System.Drawing.Imaging.ImageFormat.Png);
    }
    for(int y=(int)(form.Oy+704*form.Sy);y<=(int)(form.Oy+755*form.Sy);y++)for(int x=(int)(form.Ox+(488-280)*form.Sx);x<=(int)(form.Ox+(1154-280)*form.Sx);x++)
     if(gameCta.GetPixel(x,y)!=launcherCta.GetPixel(x,y))throw new IOException("Update actions have different original artwork");
   }
   form.launcherPage=false;form.tab=4;
   using(var bmp=new Bitmap(960,720))using(var g=Graphics.FromImage(bmp)){
    Action render=()=>form.OnPaint(new PaintEventArgs(g,new Rectangle(0,0,960,720)));
    Action<string> click=name=>form.hits.Single(h=>h.name==name).action();
    render();form.OnMouseWheel(new MouseEventArgs(MouseButtons.None,0,500,600,-120));render();
    if(form.modPage!=1)throw new IOException("Mouse wheel");
    click("W DÓŁ");render();
    click("W DÓŁ");render();click("W DÓŁ");render();
    string warning=null;form.modWarning=msg=>{warning=msg;};
    click("Machiny oblężnicze – włącz");render();
    if(warning!=NeedIron||form.ModOn(SiegeId))throw new IOException("Missing iron warning");
    click("Żelazo – włącz");render();click("Machiny oblężnicze – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[SiegeId])throw new IOException("Siege enabling");
    click("Żelazo – wyłącz");render();
    if(warning!=NeedSiegeOff||!ReadModStates(form.modStateWritePath)[IronId])throw new IOException("Blocked disabling iron");
    click("Machiny oblężnicze – wyłącz");render();click("Żelazo – wyłącz");render();
    form.modWarning=null;
    click("W GÓRĘ");render();click("W GÓRĘ");render();
    click("Ulepszona Baszta Artyleryjska – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[CannonId]||form.PfOn())throw new IOException("Artillery ON");
    click("Ulepszona Baszta Artyleryjska – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[CannonId])throw new IOException("Artillery OFF");
    click("Nowe tryby – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[ModesId]||form.PfOn())throw new IOException("Modes ON");
    bmp.Save(Path.Combine(folder,"modes-enabled.png"),System.Drawing.Imaging.ImageFormat.Png);
    click("Nowe tryby – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[ModesId])throw new IOException("Modes OFF");
    click("W GÓRĘ");render();click("W GÓRĘ");render();click("Mitologiczne Wrota – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[GateId]||form.PfOn())throw new IOException("Gates require independent settings");
    click("Ulepszone poruszanie – włącz");render();
    click("Szyki – włącz");render();
    var saved=ReadModStates(form.modStateWritePath);
    if(!saved[PfId]||!saved[FormationsId])throw new IOException("Both settings must be saved independently");
    click("Ulepszone poruszanie – wyłącz");render();
    if(form.hits.Any(h=>h.name.StartsWith("Szyki –"))||!form.ModOn(FormationsId))throw new IOException("PF off must suspend, not erase, the formation preference");
    click("Ulepszone poruszanie – włącz");render();
    click("Szyki – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[FormationsId])throw new IOException("The formations OFF toggle did not persist");
    click("Mitologiczne Wrota – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[GateId])throw new IOException("Gate toggle OFF");
    form.local=pfOnly;render();
    if(form.hits.Any(h=>h.name.StartsWith("Mitologiczne Wrota –")))throw new IOException("Legacy game toggle");
    if(form.hits.Any(h=>h.name.StartsWith("Szyki –"))||!form.hits.Any(h=>h.name=="SPRAWDŹ AKTUALIZACJĘ GRY"))throw new IOException("An old game should offer only the supported switch and an update");
   }
   File.Delete(form.modStateWritePath);
  }
 }
 [STAThread] public static void Main(string[] args){ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  if(args.Length==2&&(args[0]=="--verify-seed"||args[0]=="--verify-public")){try{var dir=args[1];var kind=args[0]=="--verify-public"?"public":"test";var m=Parse(File.ReadAllText(Path.Combine(dir,kind+".json")));if(!Match(Path.Combine(dir,kind+".zip"),m.full_sha256))Environment.Exit(3);var tmp=Path.Combine(Path.GetTempPath(),"ot-verify-"+Guid.NewGuid());try{Directory.CreateDirectory(tmp);Extract(Path.Combine(dir,kind+".zip"),tmp,m);Verify(tmp,m);}finally{Remove(tmp);}return;}catch{Environment.Exit(4);}}
  if(args.Length==2&&args[0]=="--selftest-launcher-ui"){try{SelfTestUi(args[1]);return;}catch(Exception e){Directory.CreateDirectory(args[1]);File.WriteAllText(Path.Combine(args[1],"ui-error.txt"),e.ToString());Environment.Exit(6);return;}}
  if(args.Length==1&&args[0]=="--selftest-launcher-update"){try{SelfTestLauncher();return;}catch{Environment.Exit(5);return;}}
  if(args.Length==1&&args[0]=="--selftest-shared-solo"){Environment.Exit(SelfTestSolo31());return;}
  if(args.Length==1&&args[0]=="--selftest-installed-beta"){try{var m=ReadBeta();if(!VerifiedBeta(Path.Combine(Root,"MultiBeta",m.payloadId),m))Environment.Exit(7);return;}catch{Environment.Exit(7);return;}}
  bool restarting=args.Length==1&&args[0]=="--restart-after-update";
  using(var mutex=new System.Threading.Mutex(false,"Local\\OpenTzarLauncherPlayer")){
   bool owned=false;
   try{
    try{owned=mutex.WaitOne(restarting?30000:0);}catch(System.Threading.AbandonedMutexException){owned=true;}
    if(!owned){MessageBox.Show("Launcher jest już uruchomiony.");return;}
    Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
    Application.SetUnhandledExceptionMode(UnhandledExceptionMode.CatchException);
    Application.ThreadException+=(sender,e)=>MessageBox.Show("Wystąpił błąd launchera.\n"+e.Exception.Message,"OpenTzar",MessageBoxButtons.OK,MessageBoxIcon.Error);
    try{if(restarting||InstallFirstRun())Application.Run(new StoneLauncher());}catch(Exception e){MessageBox.Show(e.Message,"OpenTzar");}
   }finally{if(owned)mutex.ReleaseMutex();}
  }
 }
}
