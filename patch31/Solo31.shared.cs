using System;
using System.IO;
using System.Diagnostics;
using System.Collections.Generic;
using System.Linq;

partial class StoneLauncher {
 static readonly string PlayerRoot31=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","Player");
 static readonly string PlayerGame31=Path.Combine(PlayerRoot31,"Game");
 static readonly string PlayerUserData31=Path.Combine(PlayerRoot31,"UserData");
 const int PortalHandoff31=42;
 static string SoloResultsPath31(){return Path.Combine(PlayerUserData31,"solo12.json");}
 static ProcessStartInfo SoloCommand31(string game,string userData,Preferences settings,ReleaseInfo manifest,Dictionary<string,bool> mods){
  if(!Original(settings.path))throw new IOException("Nie znaleziono Tzar.exe. Sprawdź ścieżkę w ustawieniach głównego launchera.");
  if(manifest==null||manifest.files==null||!manifest.files.ContainsKey("OpenTzar.exe"))throw new IOException("Najpierw zainstaluj grę w głównym launcherze.");
  string src=Path.GetFullPath(settings.path).TrimEnd('\\');
  var p=new ProcessStartInfo(Path.Combine(game,"OpenTzar.exe"),"--root \""+userData+"\" --source \""+src+"\" --skip-intro"){WorkingDirectory=game,UseShellExecute=false};
  Func<string,bool> on=id=>{bool b;return mods.TryGetValue(id,out b)&&b;};
  SetGameModEnvironment(p,manifest,on(PfId),on(FormationsId),on(GateId),on(ModesId),on(CannonId),on(IronId),on(SiegeId));
  SetRenderer(p,manifest,settings.renderer);
  // Solo does not inherit network or diagnostic profile from the multiplayer helper.
  foreach(var k in new[]{"OT_LAUNCH30","OT_MULTI_PROFILE","OT_PUBLIC_BETA","OT_PUBLIC_PORTAL","OT33_PAIR","OT33_SEAT","OT35_RUN","OT11_HOST","OT11_CA","OT13_SOURCE","OT_AI_GUILD_TEST","OT_AI_BALANCE_TEST","OT_AI_FORT_TEST","OT_AI_STYLE_TEST","OT_WMP_TEST_PROFILE","OT_FLEET","OT_SOLO_ACCOUNT31"})p.EnvironmentVariables.Remove(k);
  p.EnvironmentVariables["OT_PORTAL_HANDOFF"]="1";
  return p;
 }
 static FileStream AcquireSoloLease31(){
  Directory.CreateDirectory(PlayerRoot31);
  try{return new FileStream(Path.Combine(PlayerRoot31,"solo-launch.lock"),FileMode.OpenOrCreate,FileAccess.ReadWrite,FileShare.None);}
  catch(IOException){throw new IOException("Gra jednoosobowa jest już uruchamiana.");}
 }
 static bool HasSharedSolo31(ReleaseInfo m){
  if(m==null)return false;
  if(m.channel!="PUBLICZNY")return true;
  Version v;
  return m.version!=null&&m.version.StartsWith("WMP-",StringComparison.Ordinal)&&Version.TryParse(m.version.Substring(4),out v)&&v>=new Version(1,7,29);
 }
 static ProcessStartInfo PrepareSolo31(){
  EnsureClosed();
  var settings=LoadPrefsAt31(Path.Combine(PlayerRoot31,"launcher-settings.json"));
  var manifest=ReadState(PlayerGame31);
  if(manifest==null)throw new IOException("Najpierw zainstaluj lub zaktualizuj grę w głównym launcherze.");
  if(!HasSharedSolo31(manifest))throw new IOException("Zaktualizuj grę do WMP-1.7.29 w zakładce AKTUALIZUJ głównego launchera.");
  Verify(PlayerGame31,manifest);
  var mods=ReadModStates(Path.Combine(PlayerRoot31,"launcher-mods.json"));
  var command=SoloCommand31(PlayerGame31,PlayerUserData31,settings,manifest,mods);
  SaveGameSettingsAt31(PlayerGame31,PlayerUserData31,settings);
  // Preserve the launcher asset preflight; run it with the same mod environment.
  var check=SoloCommand31(PlayerGame31,PlayerUserData31,settings,manifest,mods);
  check.Arguments="--ot-check-assets";check.CreateNoWindow=true;
  check.EnvironmentVariables.Remove("OT_PORTAL_HANDOFF");
  using(var c=Process.Start(check)){if(c==null)throw new IOException("Nie udało się sprawdzić zasobów.");c.WaitForExit();if(c.ExitCode!=0)throw new IOException("Kontrola zasobów nie powiodła się.");}
  return command;
 }
 // Shared across both launchers and exercised with a real temporary Tzar path;
 // no second offline game directory or per-portal mod configuration is consulted.
 internal static int SelfTestSolo31(){
  var tmp=Path.Combine(Path.GetTempPath(),"ot-solo31-"+Guid.NewGuid().ToString("N"));
  try{
   Directory.CreateDirectory(tmp);File.WriteAllText(Path.Combine(tmp,"Tzar.exe"),"fixture");
   var m=new ReleaseInfo{files=new Dictionary<string,string>()};
   foreach(string key in new[]{"OpenTzar.exe",PfCapability,FormationsCapability,GateCapability,ModesCapability,CannonCapability,IronCapability,SiegeCapability,"libEGL.dll","libGLESv2.dll"})m.files[key]=new string('a',64);
   var p=new Preferences{path=tmp,renderer=2,fullscreen=false};
   var on=new Dictionary<string,bool>();foreach(var mod in ModCatalog)on[mod.Id]=true;
   var start=SoloCommand31(PlayerGame31,PlayerUserData31,p,m,on);
   if(start.FileName!=Path.Combine(PlayerGame31,"OpenTzar.exe")||start.WorkingDirectory!=PlayerGame31||!start.Arguments.Contains(PlayerUserData31))return 11;
   foreach(string key in new[]{"OT_PF_MOD","OT_FORMATIONS","OT_NEW_MODES","OT_ARTILLERY","OT_IRON_TEST","OT_SIEGE","OT_PORTAL_HANDOFF"})if(start.EnvironmentVariables[key]!="1")return 12;
   if(start.EnvironmentVariables["OT_MAGIC_GATEWAYS"]!=Path.Combine(PlayerGame31,"Mods","MagiczneWrota")||start.EnvironmentVariables["OT_RENDERER"]!="opengl")return 13;
   if(start.EnvironmentVariables.ContainsKey("OT_LAUNCH30")||start.EnvironmentVariables.ContainsKey("OT_MULTI_PROFILE"))return 14;
   if(HasSharedSolo31(new ReleaseInfo{version="WMP-1.7.28",channel="PUBLICZNY"})||
      !HasSharedSolo31(new ReleaseInfo{version="WMP-1.7.29",channel="PUBLICZNY"})||
      !HasSharedSolo31(new ReleaseInfo{version="WMP-1.7.30",channel="PUBLICZNY"}))return 19;
   var prefsFile=Path.Combine(tmp,"launcher-settings.json");AtomicWrite(prefsFile,Json.Serialize(p));
   var stored=LoadPrefsAt31(prefsFile);
   if(stored.path!=p.path||stored.renderer!=2)return 16;
   var modFile=Path.Combine(tmp,"launcher-mods.json");AtomicWrite(modFile,Json.Serialize(on));
   var storedMods=ReadModStates(modFile);
   if(storedMods.Count!=on.Count||storedMods.Any(kv=>!kv.Value))return 17;
   var save=Path.Combine(tmp,"UserData");SaveGameSettingsAt31(tmp,save,stored);
   var saved=Json.Deserialize<Dictionary<string,object>>(File.ReadAllText(Path.Combine(save,"settings.json")));
   if(Convert.ToString(saved["original_folder"])!=tmp||Convert.ToBoolean(saved["fullscreen"]))return 18;
   on[PfId]=false;on[IronId]=false;start=SoloCommand31(PlayerGame31,PlayerUserData31,p,m,on);
   foreach(string key in new[]{"OT_PF_MOD","OT_FORMATIONS","OT_IRON_TEST","OT_SIEGE"})if(start.EnvironmentVariables[key]!="0")return 15;
   return 0;
  }finally{if(Directory.Exists(tmp))Directory.Delete(tmp,true);}
 }
}
