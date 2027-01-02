from pathlib import Path
import sys
def replace(s,a,b):
 assert s.count(a)==1,(a[:120],s.count(a));return s.replace(a,b)
def shared(s):
 a=s.index(' static Preferences LoadPrefs(){');b=s.index('\n static void AtomicWrite',a)
 old=s[a:b];new=old.replace('static Preferences LoadPrefs(){','static Preferences LoadPrefsAt31(string file){').replace('ReadAllText(PrefFile)','ReadAllText(file)')
 s=s[:a]+' static Preferences LoadPrefs(){return LoadPrefsAt31(PrefFile);}\n'+new+s[b:]
 a=s.index(' void SaveGameSettings(){');b=s.index('\n void Play(){',a)
 old=s[a:b];new=old.replace('void SaveGameSettings(){','static void SaveGameSettingsAt31(string game,string userData,Preferences settings){').replace('UserData','userData').replace('Path.Combine(Game,','Path.Combine(game,').replace('prefs.','settings.')
 return s[:a]+' void SaveGameSettings(){SaveGameSettingsAt31(Game,UserData,prefs);}\n'+new+s[b:]
def main(s):
 s=replace(s,'class StoneLauncher : Form {','partial class StoneLauncher : Form {')
 s=shared(s)
 s=replace(s,'const string LauncherVersion="0.30";','const string LauncherVersion="0.31";')
 s=replace(s,'multi-beta-v0.30-unified/OpenTzar_Multiplayer_Beta_0.30_Windows_x64.msi','multi-beta-v0.31-unified/OpenTzar_Multiplayer_Beta_0.31_Windows_x64.msi')
 s=replace(s,'Pobierz instalator beta 0.30','Pobierz instalator beta 0.31')
 s=replace(s,'string newer=Path.Combine(probe,"0.31","OpenTzarLauncher.exe");','string newer=Path.Combine(probe,"0.32","OpenTzarLauncher.exe");')
 s=replace(s,'IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.31")','IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.32")')
 s=replace(s,'form.launcherRemote=new LauncherRelease{version="0.31"};','form.launcherRemote=new LauncherRelease{version="0.32"};')
 a=s.index(' void Play(){');b=s.index('\n const string EditorCapability',a)
 s=s[:a]+''' int soloExit31;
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
'''+s[b:]
 s=replace(s,'async void RunPlay(){await Job(Play);}','async void RunPlay(){if(busy)return;if(dirty)SavePrefs();soloExit31=0;await Job(Play);if(soloExit31==PortalHandoff31)RunMultiBeta("lobby");}')
 a=s.index(' void ApplyWindowMode(){');b=s.index('\n void PositionPath',a)
 s=s[:a]+''' void ApplyWindowMode(){
  var area=Screen.FromControl(this).Bounds;
  WindowState=FormWindowState.Normal;FormBorderStyle=FormBorderStyle.None;Bounds=area;
  if(tab==2)PositionPath();Invalidate();
 }
'''+s[b:]
 s=replace(s,'g.Clear(Color.Black);g.SetClip','g.Clear(Color.Black);using(var tile=new TextureBrush(neutralStone,WrapMode.TileFlipXY)){g.FillRectangle(tile,ClientRectangle);}using(var shade=new SolidBrush(Color.FromArgb(110,0,0,0)))g.FillRectangle(shade,ClientRectangle);g.SetClip')
 s=replace(s,'if(key==Keys.Escape&&prefs.fullscreen){Close();return true;}','if(key==Keys.Escape){Close();return true;}')
 s=replace(s,'string[] settingLabels={"Pełny ekran",','string[] settingLabels={"Pełny ekran gry",')
 s=replace(s,''' async void RunMultiBeta(string page){
  if(previewLayout&&previewPortalRoute!=null){previewPortalRoute(page);return;}
  await Job(()=>LaunchMultiBeta(page));
 }''',''' bool portalWait31;
 async void RunMultiBeta(string page){
  if(previewLayout&&previewPortalRoute!=null){previewPortalRoute(page);return;}
  if(busy||portalWait31)return;
  await Job(()=>LaunchMultiBeta(page));
  var child=multiBetaProcess;
  if(child==null||child.HasExited)return;
  portalWait31=true;Hide();
  try{await Task.Run(()=>child.WaitForExit());}
  finally{portalWait31=false;if(!IsDisposed){Show();Activate();}multiBetaProcess=null;child.Dispose();}
 }''')
 s=replace(s,'if(args.Length==1&&args[0]=="--selftest-installed-beta")','if(args.Length==1&&args[0]=="--selftest-shared-solo"){Environment.Exit(SelfTestSolo31());return;}\n  if(args.Length==1&&args[0]=="--selftest-installed-beta")')
 return s
def helper(s):
 return shared(s).replace("BETA MULTIPLAYER 0.30  •  WMP-1.7.28","BETA MULTIPLAYER 0.31  •  WMP-1.7.29")
def portal(s):
 s=replace(s,'''  CheckGame30();Directory.CreateDirectory(Data30);SaveGameSettings();''','''  if(request==null&&Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"){
   using(var lease=AcquireSoloLease31()){
    var solo=PrepareSolo31();
    if(!String.IsNullOrEmpty(token30)&&System.Text.RegularExpressions.Regex.IsMatch(nick30??"","^[A-Za-z][A-Za-z0-9_]{2,15}$"))
     solo.EnvironmentVariables["OT_SOLO_ACCOUNT31"]=nick30;
    using(var c=Process.Start(solo)){
    if(c==null)throw new IOException("Nie udało się uruchomić gry.");
    client30=c;
    try{await Task.Run(()=>c.WaitForExit());return c.ExitCode;}
    finally{client30=null;}
    }
   }
  }
  CheckGame30();Directory.CreateDirectory(Data30);SaveGameSettings();''')
 s=replace(s,'if(op=="solo"&&(code==0||code==42))await SyncAfterSolo31();','if(op=="solo"&&(code==0||code==42))await SyncAfterSolo31();\n    if(op=="solo"&&code==PortalHandoff31)return new {OpenLobby=true};')
 s=replace(s,'p.EnvironmentVariables.Remove("OT_LAUNCH30");','p.EnvironmentVariables.Remove("OT_LAUNCH30");p.EnvironmentVariables.Remove("OT_PORTAL_HANDOFF");p.EnvironmentVariables.Remove("OT_SOLO_ACCOUNT31");')
 a=s.index(' static Obj[] Local30(){');b=s.index('\n static string Field30',a)
 s=s[:a]+''' static Obj[] Local30(){
  var legacy=Path.Combine(UserData,"solo12.json");
  if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")return ReadResults31(legacy);
  var current=ReadResults31(SoloResultsPath31());
  if(String.Equals(legacy,SoloResultsPath31(),StringComparison.OrdinalIgnoreCase))return current;
  // Old portal results are retained and eligible for verification, without altering the files.
  return current.Concat(ReadResults31(legacy)).GroupBy(r=>Field30(r,"Digest")).Select(g=>g.First()).ToArray();
 }
 static Obj[] ReadResults31(string path){
  if(!File.Exists(path))return new Obj[0];
  return Serializer30().Deserialize<Obj[]>(File.ReadAllText(path))??new Obj[0];
 }
'''+s[b:]
 s=replace(s,'finally{window.WindowState=FormWindowState.Normal;window.Activate();}','finally{window.WindowState=FormWindowState.Normal;window.Bounds=Screen.FromControl(this).Bounds;window.Activate();}')
 a=s.index('    var area=Screen.FromControl(this).WorkingArea;');b=s.index('\n    var web=',a)
 s=s[:a]+'''    var area=Screen.FromControl(this).Bounds;
    window.MinimumSize=Size.Empty;window.FormBorderStyle=FormBorderStyle.None;
    window.StartPosition=FormStartPosition.Manual;window.Bounds=area;
'''+s[b:]
 return s
if __name__=='__main__':
 mode,src,dst=sys.argv[1:];s=Path(src).read_text(encoding="utf-8-sig");Path(dst).write_text(globals()[mode](s),encoding="utf-8-sig")
