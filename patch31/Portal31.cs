using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Text;
using System.Net.Sockets;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Drawing;
using System.Web.Script.Serialization;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using Obj=System.Collections.Generic.Dictionary<string,object>;

partial class StoneLauncher {
 static bool smoke30;
 const string Build42="OT-1728-MULTI-RC2";
 static int Profile42(){int p;
  if(!Int32.TryParse(Environment.GetEnvironmentVariable("OT_MULTI_PROFILE")??"0",out p)||p<0||p>255||((p&2)!=0&&(p&1)==0)||((p&192)!=0&&(p&32)==0))
   throw new IOException("Nieprawidłowy profil modów serwera.");
  return p;
 }
 void SetNetworkMods42(ProcessStartInfo p){
  int v=Profile42();
  SetGameModEnvironment(p,local,(v&1)!=0,(v&2)!=0,(v&4)!=0,(v&8)!=0,(v&16)!=0,(v&32)!=0,(v&64)!=0);
  p.EnvironmentVariables["OT_FLEET"]=(v&128)!=0?"1":"0";
  SetRenderer(p,local,prefs.renderer);
  // Never allow inherited diagnostic switches to alter a common match.
  foreach(var k in new[]{"OT_AI_GUILD_TEST","OT_AI_BALANCE_TEST","OT_AI_FORT_TEST","OT_AI_STYLE_TEST","OT_WMP_TEST_PROFILE"})
   p.EnvironmentVariables.Remove(k);
  int actual=0;
  Func<string,bool> on=k=>p.EnvironmentVariables[k]=="1";
  if(on("OT_PF_MOD"))actual|=1;
  if(on("OT_FORMATIONS"))actual|=2;
  if(!String.IsNullOrEmpty(p.EnvironmentVariables["OT_MAGIC_GATEWAYS"]))actual|=4;
  if(on("OT_NEW_MODES"))actual|=8;
  if(on("OT_ARTILLERY"))actual|=16;
  if(on("OT_IRON_TEST"))actual|=32;
  if(on("OT_SIEGE"))actual|=64;
  if(on("OT_IRON_TEST")&&on("OT_FLEET"))actual|=128;
  if(actual!=v)throw new IOException("Brak zgodnych zasobów dla tego profilu modów.");
 }
 static int Seat35 {get{return int.Parse(Environment.GetEnvironmentVariable("OT33_SEAT")??"0");}}
 static bool Twin35 {get{return Host30=="127.0.0.1:18762" && Environment.GetEnvironmentVariable("OT33_PAIR")=="1";}}
 static readonly string Data30=Path.Combine(Root,"Service");
 static readonly Encoding Utf30=new UTF8Encoding(false);
 Process client30;
 string token30,nick30;
 static readonly string Host30=Environment.GetEnvironmentVariable("OT11_HOST");
 static readonly string CA30=String.IsNullOrEmpty(Host30)?Path.Combine(Data30,"cert.pem"):Environment.GetEnvironmentVariable("OT11_CA");
 static readonly string Origin30="https://v6.invalid/";
 static bool Active30(Process p){return p!=null&&!p.HasExited;}
 static void End30(Process p){try{if(Active30(p))p.Kill();}catch{}}
 void Stop30(){
  // No local service or proxy process in the public launcher.
 }
 ProcessStartInfo Program30(string exe,string args){
  return new ProcessStartInfo(Path.Combine(Game,exe),args){UseShellExecute=false,WorkingDirectory=Data30,CreateNoWindow=true};
 }
 void Connect30(){
  if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")throw new IOException("Uruchom multiplayer z publicznego launchera.");
  NativeDirect.Probe();
  Directory.CreateDirectory(Data30);
 }
 static JavaScriptSerializer Serializer30(){return new JavaScriptSerializer{MaxJsonLength=220000000,RecursionLimit=160};}
 object Ask30(string data,byte[] proof){
  var answer=NativeDirect.Query(data,proof);
  if(answer=="[-42]")throw new IOException("Niezgodna wersja gry lub profil modów serwera.");
  if(answer=="[-3]")throw new IOException("Serwer odrzucił żądanie. Sprawdź dane i ważność sesji.");
  return Serializer30().Deserialize<object>(answer);
 }
 void CheckGame30(){
  if(!Original(prefs.path))throw new IOException("W ustawieniach launchera wskaż folder zawierający Tzar.exe.");
  if(!File.Exists(Path.Combine(Game,"OpenTzar.exe")))throw new IOException("Brak klienta FINAL-RC1 w folderze launchera.");
  if(Active30(client30))throw new IOException("Gra jest już uruchomiona.");
  Verify(Game,local);
 }
 async Task<int> Play30(string request){
  if(request==null&&Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"){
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
  CheckGame30();Directory.CreateDirectory(Data30);SaveGameSettings();
  string src=Path.GetFullPath(prefs.path).TrimEnd('\\');
  var p=Program30("OpenTzar.exe","--root \""+UserData+"\" --source \""+src+"\" --skip-intro");
  p.WorkingDirectory=Game;p.CreateNoWindow=false;
  if(request!=null){SetNetworkMods42(p);}
  else {SetGameModEnvironment(p,local,PfOn(),ModOn(FormationsId),ModOn(GateId),ModOn(ModesId),ModOn(CannonId),ModOn(IronId),ModOn(SiegeId));SetRenderer(p,local,prefs.renderer);}
  p.EnvironmentVariables.Remove("OT_LAUNCH30");p.EnvironmentVariables.Remove("OT_PORTAL_HANDOFF");p.EnvironmentVariables.Remove("OT_SOLO_ACCOUNT31");
  if(request!=null){
   p.RedirectStandardInput=true;p.EnvironmentVariables["OT_LAUNCH30"]="1";
   if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")throw new IOException("Brak publicznego profilu multiplayer.");
  }
  using(var c=Process.Start(p)){
   client30=c;
   try{
    if(request!=null){
     var data=Utf30.GetBytes(request+"\n");
     c.StandardInput.BaseStream.Write(data,0,data.Length);c.StandardInput.Close();
    }
    await Task.Run(()=>c.WaitForExit());
    File.AppendAllText(Path.Combine(Environment.GetEnvironmentVariable("OT35_RUN"),"wynik-"+Seat35+".txt"),DateTime.Now.ToString("s")+"  kod gry "+c.ExitCode+Environment.NewLine);
    return c.ExitCode;
   }finally{client30=null;}
  }
 }
 async void Offline30(bool unused){
  try{Hide();await Play30(null);}catch(Exception ex){MessageBox.Show(ex.Message);}finally{Show();Activate();}
 }
 static Obj[] Local30(){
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

 static string Field30(Obj q,string k){return q.ContainsKey(k)?Convert.ToString(q[k]):"";}
 // Read only a user-picked JPEG or PNG; send a small cropped JPEG,
 // never the original, metadata, or a filename to the server/web view.
 static void AvatarSize43(Stream input,bool png){
  long w=0,h=0;
  if(png){
   input.Position=16;byte[] size=new byte[8];
   if(input.Read(size,0,8)!=8)throw new IOException("Nieprawidłowy PNG.");
   w=((long)size[0]<<24)|((long)size[1]<<16)|((long)size[2]<<8)|size[3];
   h=((long)size[4]<<24)|((long)size[5]<<16)|((long)size[6]<<8)|size[7];
  }else{
   input.Position=2;
   for(int sections=0;sections<2048&&input.Position<input.Length;sections++){
    if(input.ReadByte()!=255)break;
    int marker=input.ReadByte();while(marker==255)marker=input.ReadByte();
    if(marker<=0||marker==217||marker==218)break;
    if(marker==1||(marker>=208&&marker<=215))continue;
    int hi=input.ReadByte(),lo=input.ReadByte();
    if(hi<0||lo<0)break;
    int length=(hi<<8)|lo;if(length<2||input.Position+length-2>input.Length)break;
    if(marker>=192&&marker<=207&&marker!=196&&marker!=200&&marker!=204&&length>=8){
     input.ReadByte();h=(input.ReadByte()<<8)|input.ReadByte();w=(input.ReadByte()<<8)|input.ReadByte();break;
    }
    input.Seek(length-2,SeekOrigin.Current);
   }
  }
  if(w<1||h<1||w>4096||h>4096)throw new IOException("Nieprawidłowy rozmiar. Maksimum 4096 × 4096 pikseli.");
  input.Position=0;
 }
 static string AvatarPick43(Form window){
  using(var box=new OpenFileDialog{Title="Wybierz awatar widoczny dla innych graczy",Filter="Obrazy JPG i PNG|*.jpg;*.jpeg;*.png",CheckFileExists=true,Multiselect=false}){
   if(box.ShowDialog(window)!=DialogResult.OK)return null;
   using(var input=new FileStream(box.FileName,FileMode.Open,FileAccess.Read,FileShare.Read)){
    if(input.Length<8||input.Length>8*1024*1024)throw new IOException("Obraz musi mieć od 8 B do 8 MB.");
    byte[] h=new byte[8];if(input.Read(h,0,8)!=8)throw new IOException("Nieprawidłowy obraz.");
    bool jpg=h[0]==255&&h[1]==216&&h[2]==255;
    bool png=h.SequenceEqual(new byte[]{137,80,78,71,13,10,26,10});
    if(!jpg&&!png)throw new IOException("Wybierz prawdziwy plik JPG lub PNG.");
    AvatarSize43(input,png);
    using(var source=Image.FromStream(input,false,true)){
     if(source.Width<1||source.Height<1||source.Width>4096||source.Height>4096)throw new IOException("Maksymalny rozmiar to 4096 × 4096 pikseli.");
     using(var dest=new Bitmap(96,96,System.Drawing.Imaging.PixelFormat.Format24bppRgb))
     using(var g=Graphics.FromImage(dest))
     using(var output=new MemoryStream()){
      g.Clear(Color.FromArgb(42,36,28));
      g.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
      int edge=Math.Min(source.Width,source.Height);
      g.DrawImage(source,new Rectangle(0,0,96,96),new Rectangle((source.Width-edge)/2,(source.Height-edge)/2,edge,edge),GraphicsUnit.Pixel);
      dest.Save(output,System.Drawing.Imaging.ImageFormat.Jpeg);
      if(output.Length>16*1024)throw new IOException("Nie udało się zmniejszyć obrazu. Wybierz inny plik.");
      return Convert.ToBase64String(output.ToArray());
     }
    }
   }
  }
 }
 // The WebView never receives the long-lived grant, password, or session.
 // Windows DPAPI binds the grant to this Windows user. The stable Player
 // folder survives MSI payload upgrades; a short file lock avoids rotation races.
 static readonly byte[] RememberEntropy31=Encoding.UTF8.GetBytes("OpenTzar Remember31 DPAPI v1");
 static readonly string RememberPath31=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","Player","remember-account31.dpapi");
 string loginNotice31="";
 internal static int TestRememberDPAPI31(){
  string dir=Path.Combine(Path.GetTempPath(),"OT-remember-test-"+Guid.NewGuid().ToString("N"));
  byte[] clear=null,round=null;
  try{
   Directory.CreateDirectory(dir);
   string file=Path.Combine(dir,"synthetic.dpapi");
   const string example="TestSyntheticRememberToken_123456789012345";
   clear=Utf30.GetBytes(Serializer30().Serialize(new {Nick="Synthetic",RememberToken=example}));
   byte[] encrypted=System.Security.Cryptography.ProtectedData.Protect(clear,RememberEntropy31,System.Security.Cryptography.DataProtectionScope.CurrentUser);
   if(encrypted.Length<1||encrypted.SequenceEqual(clear)||Utf30.GetString(encrypted).Contains(example))return 31;
   File.WriteAllBytes(file,encrypted);
   round=System.Security.Cryptography.ProtectedData.Unprotect(File.ReadAllBytes(file),RememberEntropy31,System.Security.Cryptography.DataProtectionScope.CurrentUser);
   if(!round.SequenceEqual(clear))return 32;
   byte[] altered=File.ReadAllBytes(file);altered[altered.Length/2]^=1;
   try{System.Security.Cryptography.ProtectedData.Unprotect(altered,RememberEntropy31,System.Security.Cryptography.DataProtectionScope.CurrentUser);return 33;}
   catch(System.Security.Cryptography.CryptographicException){}
   try{System.Security.Cryptography.ProtectedData.Unprotect(encrypted,Utf30.GetBytes("wrong entropy"),System.Security.Cryptography.DataProtectionScope.CurrentUser);return 34;}
   catch(System.Security.Cryptography.CryptographicException){}
   return 0;
  }catch{return 35;}
  finally{
   if(clear!=null)Array.Clear(clear,0,clear.Length);
   if(round!=null)Array.Clear(round,0,round.Length);
   try{if(Directory.Exists(dir))Directory.Delete(dir,true);}catch{}
  }
 }
 bool RememberAllowed31(){return !smoke30&&!Twin35&&Seat35==4&&Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1";}
 static bool ValidRemember31(string name,string secret){
  return System.Text.RegularExpressions.Regex.IsMatch(name??"","^[A-Za-z][A-Za-z0-9_]{2,15}$")&&System.Text.RegularExpressions.Regex.IsMatch(secret??"","^[A-Za-z0-9_-]{43}$");
 }
 static FileStream LockRemember31(){
  Directory.CreateDirectory(Path.GetDirectoryName(RememberPath31));
  return new FileStream(RememberPath31+".lock",FileMode.OpenOrCreate,FileAccess.ReadWrite,FileShare.None);
 }
 static void DeleteRemember31(){if(File.Exists(RememberPath31))File.Delete(RememberPath31);}
 static Obj ReadRemember31(){
  if(!File.Exists(RememberPath31))return null;
  try{
   var info=new FileInfo(RememberPath31);if(info.Length<1||info.Length>4096)throw new IOException("Nieprawidłowy zapis");
   byte[] encrypted=File.ReadAllBytes(RememberPath31);
   byte[] clear=System.Security.Cryptography.ProtectedData.Unprotect(encrypted,RememberEntropy31,System.Security.Cryptography.DataProtectionScope.CurrentUser);
   try{
    var q=Serializer30().Deserialize<Obj>(Utf30.GetString(clear));
    if(q==null||!ValidRemember31(Field30(q,"Nick"),Field30(q,"RememberToken")))throw new IOException("Nieprawidłowy zapis");
    return q;
   }finally{Array.Clear(clear,0,clear.Length);}
  }catch{DeleteRemember31();return null;}
 }
 static void StoreRemember31(string name,string token){
  if(!ValidRemember31(name,token))throw new IOException("Nieprawidłowy token zapamiętania.");
  byte[] clear=Utf30.GetBytes(Serializer30().Serialize(new {Nick=name,RememberToken=token}));
  byte[] encrypted;
  try{encrypted=System.Security.Cryptography.ProtectedData.Protect(clear,RememberEntropy31,System.Security.Cryptography.DataProtectionScope.CurrentUser);}
  finally{Array.Clear(clear,0,clear.Length);}
  string tmp=RememberPath31+"."+Guid.NewGuid().ToString("N")+".tmp";
  try{
   using(var output=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){output.Write(encrypted,0,encrypted.Length);output.Flush(true);}
   if(File.Exists(RememberPath31))File.Replace(tmp,RememberPath31,null);else File.Move(tmp,RememberPath31);
  }finally{if(File.Exists(tmp))File.Delete(tmp);}
 }
 async Task<string> RememberRequest31(string op,string name,string token){
  var req=new Obj{{"Action",op},{"Nick",name},{"RememberToken",token},{"Build",Build42},{"Profile",Profile42()}};
  string json=Json.Serialize(req);
  return await Task.Run(()=>NativeDirect.Query(json,null));
 }
 async Task RestoreRemember31(){
  if(!RememberAllowed31()||!String.IsNullOrEmpty(token30))return;
  try{
   using(var guard=LockRemember31()){
    var grant=ReadRemember31();if(grant==null)return;
    string name=Field30(grant,"Nick"),secret=Field30(grant,"RememberToken");
    string reply=await RememberRequest31("remember_login",name,secret);
    if(reply=="[-3]"){DeleteRemember31();loginNotice31="Zapamiętane logowanie wygasło. Zaloguj się ponownie.";return;}
    var result=Serializer30().Deserialize<Obj>(reply);
    string restored=Field30(result,"Nick"),next=Field30(result,"RememberToken"),session=Field30(result,"Session");
    if(!ValidRemember31(restored,next)||String.IsNullOrEmpty(session))throw new IOException("Nieprawidłowa odpowiedź logowania.");
    try{StoreRemember31(restored,next);}
    catch{
     // Rotated secret could not be stored. Revoke it, never silently keep a
     // stale file or claim that automatic login is active.
     try{await RememberRequest31("remember_revoke",restored,next);}catch{}
     DeleteRemember31();loginNotice31="Nie udało się bezpiecznie zapisać logowania. Zaloguj się ręcznie.";return;
    }
    token30=session;nick30=restored;
   }
  }catch{loginNotice31="Nie udało się odtworzyć zapamiętanego logowania. Spróbuj ponownie lub zaloguj się ręcznie.";}
 }
 async Task<object> LoginRemember31(Obj q){
  bool requested=RememberAllowed31()&&q.ContainsKey("Remember")&&q["Remember"] is bool&&(bool)q["Remember"];
  q["Remember"]=requested;
  var name=Field30(q,"Nick");
  if(!RememberAllowed31()){
   var local=(Obj)await Task.Run(()=>Ask30(Json.Serialize(q),null));
   token30=Field30(local,"Session");nick30=name;return new {Nick=nick30,Notice=""};
  }
  // Acquire the storage lock before password verification / token rotation.
  using(var guard=LockRemember31()){
   var previous=ReadRemember31();
   if(previous!=null){
    // Remove any prior remembered device grant only after its revocation
    // succeeds or the server confirms the token is no longer valid.
    string reply=await RememberRequest31("remember_revoke",Field30(previous,"Nick"),Field30(previous,"RememberToken"));
    if(reply!="[1]"&&reply!="[-3]")throw new IOException("Nie można odwołać poprzedniego logowania.");
    DeleteRemember31();
   }
   var result=(Obj)await Task.Run(()=>Ask30(Json.Serialize(q),null));
   string session=Field30(result,"Session"),remembered=Field30(result,"RememberToken");
   if(String.IsNullOrEmpty(session))throw new IOException("Brak sesji.");
   string notice="";
   if(requested){
    if(!ValidRemember31(name,remembered)){
     notice="Ten serwer nie obsługuje zapamiętania logowania.";
    }else{
     try{StoreRemember31(name,remembered);}
     catch{
      // Revoking this grant also revokes its associated short-lived session.
      // Sign in again without remembering; no password is ever written to disk.
      string reply=await RememberRequest31("remember_revoke",name,remembered);
      if(reply!="[1]"&&reply!="[-3]")throw new IOException("Nie udało się odwołać niezapisanego logowania.");
      q["Remember"]=false;
      result=(Obj)await Task.Run(()=>Ask30(Json.Serialize(q),null));
      session=Field30(result,"Session");
      if(String.IsNullOrEmpty(session))throw new IOException("Brak sesji.");
      notice="Zalogowano bez zapamiętywania: nie udało się bezpiecznie zapisać tokenu.";
     }
    }
   }
   token30=session;nick30=name;return new {Nick=nick30,Notice=notice};
  }
 }
 async Task<object> LogoutRemember31(){
  string notice="";
  try{
   if(RememberAllowed31()){
    using(var guard=LockRemember31()){
     var grant=ReadRemember31();
     try{
      // The server revokes the grant associated with this session as part of logout.
      if(!String.IsNullOrEmpty(token30)){
       var q=new Obj{{"Action","logout"},{"Nick",nick30},{"Session",token30},{"Build",Build42},{"Profile",Profile42()}};
       string reply=await Task.Run(()=>NativeDirect.Query(Json.Serialize(q),null));
       if(reply!="[1]"&&reply!="[-3]")throw new IOException("Serwer nie potwierdził wylogowania.");
       // A short-lived session can have expired. Revoke the stored grant
       // explicitly as well; [-3] is an already revoked/invalid grant.
       if(grant!=null&&String.Equals(Field30(grant,"Nick"),nick30,StringComparison.OrdinalIgnoreCase)){
        string confirmed=await RememberRequest31("remember_revoke",Field30(grant,"Nick"),Field30(grant,"RememberToken"));
        if(confirmed!="[1]"&&confirmed!="[-3]")throw new IOException("Serwer nie potwierdził odwołania tokenu.");
       }
      }
     }catch{notice="Wylogowano lokalnie; nie udało się potwierdzić odwołania tokenu na serwerze.";}
     finally{if(grant==null||String.Equals(Field30(grant,"Nick"),nick30,StringComparison.OrdinalIgnoreCase))DeleteRemember31();}
    }
   }else if(!String.IsNullOrEmpty(token30)){
    var q=new Obj{{"Action","logout"},{"Nick",nick30},{"Session",token30},{"Build",Build42},{"Profile",Profile42()}};
    await Task.Run(()=>Ask30(Json.Serialize(q),null));
   }
  }catch{notice="Nie udało się zakończyć zapamiętanej sesji. Spróbuj ponownie.";}
  finally{nick30=null;token30=null;}
  return new {Notice=notice};
 }

 // Offline skirmish file is written atomically by the game. It is not the
 // proof-bearing solo12.json. Only records for this account are synced;
 // direct-launch records stay unassigned until the user expressly claims one.
 static readonly string SkirmishRoot31=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"OpenTzar","Player");
 static readonly string SkirmishPath31=Path.Combine(SkirmishRoot31,"UserData","solo-skirmish31.json");
 static bool IntegerSkirmish31(Obj r,string key,long low,long high,out long value){
  value=0;object raw;
  if(!r.TryGetValue(key,out raw)||!(raw is int||raw is long))return false;
  value=Convert.ToInt64(raw);return value>=low&&value<=high;
 }
 static bool ValidSkirmishLocal31(Obj r){
  if(r==null||!System.Text.RegularExpressions.Regex.IsMatch(Field30(r,"Id"),"^[a-f0-9]{32}$"))return false;
  object won,cheats;if(!r.TryGetValue("Won",out won)||!(won is bool)||!r.TryGetValue("Cheats",out cheats)||!(cheats is bool))return false;
  long at,civ,ticks,side,difficulty;
  if(!IntegerSkirmish31(r,"At",1577836800L,(long)(DateTime.UtcNow.AddDays(1)-new DateTime(1970,1,1,0,0,0,DateTimeKind.Utc)).TotalSeconds,out at)
   ||!IntegerSkirmish31(r,"Civ",0,4,out civ)||!IntegerSkirmish31(r,"Ticks",0,12096000,out ticks)
   ||!IntegerSkirmish31(r,"Side",0,1024,out side)||!IntegerSkirmish31(r,"Difficulty",0,10,out difficulty))return false;
  string mode=Field30(r,"Mode"),title=Field30(r,"Title"),nick=Field30(r,"Nick");
  if(mode!="deathmatch"&&mode!="skirmish"||title.Length>240||Utf30.GetByteCount(title)>512||title.Any(Char.IsControl))return false;
  return String.IsNullOrEmpty(nick)||System.Text.RegularExpressions.Regex.IsMatch(nick,"^[A-Za-z][A-Za-z0-9_]{2,15}$");
 }
 static Obj[] ReadLocalSkirmishes31(){return ReadSkirmishFile31(SkirmishPath31);}
 static Obj[] ReadSkirmishFile31(string path){
  if(!File.Exists(path))return new Obj[0];
  if(new FileInfo(path).Length>4*1024*1024)throw new IOException("Historia lokalna jest zbyt duża.");
  var rows=Serializer30().Deserialize<Obj[]>(File.ReadAllText(path));
  if(rows==null||rows.Length>4096)throw new IOException("Nieprawidłowa historia potyczek.");
  return rows;
 }
 static Obj PublicSkirmish31(Obj r){
  var outRow=new Obj();
  foreach(string key in new[]{"Id","At","Won","Civ","Mode","Ticks","Title","Side","Difficulty","Cheats"})if(r.ContainsKey(key))outRow[key]=r[key];
  return outRow;
 }
 async Task<Obj> SkirmishAsk31(string action,Obj record=null){
  var q=new Obj{{"Action",action},{"Nick",nick30},{"Session",token30},{"Build",Build42},{"Profile",Profile42()}};
  if(record!=null)q["Skirmish"]=record;
  string json=Json.Serialize(q);
  return (Obj)await Task.Run(()=>Ask30(json,null));
 }
 static bool SkirmishOK31(Obj q){return q!=null&&q.ContainsKey("OK")&&q["OK"] is bool&&(bool)q["OK"];}
 static System.Collections.Generic.HashSet<string> KnownSkirmish31(Obj server){
  var known=new System.Collections.Generic.HashSet<string>(StringComparer.Ordinal);
  if(server!=null&&server.ContainsKey("KnownIds")&&server["KnownIds"] is System.Collections.IEnumerable){
   foreach(object value in (System.Collections.IEnumerable)server["KnownIds"])if(value is string)known.Add((string)value);
  }
  return known;
 }
 bool IsOwnSkirmish31(Obj r){return ValidSkirmishLocal31(r)&&String.Equals(Field30(r,"Nick"),nick30,StringComparison.OrdinalIgnoreCase);}
 async Task<object> ProfileSkirmishes31(){
  if(String.IsNullOrEmpty(nick30)||String.IsNullOrEmpty(token30))throw new IOException("Zaloguj się.");
  var rows=ReadLocalSkirmishes31();
  var own=rows.Where(IsOwnSkirmish31).GroupBy(r=>Field30(r,"Id")).Select(g=>g.First()).OrderByDescending(r=>Convert.ToInt64(r["At"])).ToArray();
  var unassigned=rows.Where(r=>ValidSkirmishLocal31(r)&&String.IsNullOrEmpty(Field30(r,"Nick"))).GroupBy(r=>Field30(r,"Id")).Select(g=>g.First()).OrderByDescending(r=>Convert.ToInt64(r["At"])).ToArray();
  Obj server=null;var known=new System.Collections.Generic.HashSet<string>(StringComparer.Ordinal);string notice="";
  try{
   server=await SkirmishAsk31("skirmish_list31");
   if(!SkirmishOK31(server))throw new IOException("Serwer nie potwierdził odczytu.");
   known=KnownSkirmish31(server);
   bool sent=false;
   foreach(var r in own.Where(r=>!known.Contains(Field30(r,"Id"))).Take(8)){
    var record=PublicSkirmish31(r);record["Nick"]=nick30;
    var result=await SkirmishAsk31("skirmish_sync31",record);
    if(SkirmishOK31(result)){known.Add(Field30(r,"Id"));sent=true;}
    else notice="Część lokalnych wyników nadal oczekuje na zapis na serwerze.";
   }
   if(sent){
    server=await SkirmishAsk31("skirmish_list31");
    if(!SkirmishOK31(server))throw new IOException("Serwer nie potwierdził odczytu.");
    known=KnownSkirmish31(server);
   }
  }catch{notice="Nie można teraz zsynchronizować potyczek. Wyniki pozostają w zapisie lokalnym.";server=null;known.Clear();}
  if(server!=null)server.Remove("KnownIds");
  return new {Server=server,Pending=own.Where(r=>!known.Contains(Field30(r,"Id"))).Select(PublicSkirmish31).ToArray(),Unassigned=unassigned.Select(PublicSkirmish31).ToArray(),Notice=notice};
 }
 async Task SyncAfterSolo31(){
  if(String.IsNullOrEmpty(token30)||String.IsNullOrEmpty(nick30)||!File.Exists(SkirmishPath31))return;
  try{await ProfileSkirmishes31();}catch{} // disk remains authoritative, retry at profile.
 }
 static void AssignSkirmishFile31(string path,string id,string nick){
  if(!System.Text.RegularExpressions.Regex.IsMatch(id??"","^[a-f0-9]{32}$")||!System.Text.RegularExpressions.Regex.IsMatch(nick??"","^[A-Za-z][A-Za-z0-9_]{2,15}$"))throw new IOException("Nieprawidłowy wynik lub konto.");
  var rows=ReadSkirmishFile31(path);
  var matches=rows.Where(r=>r!=null&&Field30(r,"Id")==id).ToArray();
  if(matches.Length!=1||!ValidSkirmishLocal31(matches[0])||!String.IsNullOrEmpty(Field30(matches[0],"Nick")))throw new IOException("Wynik został już przypisany lub jest niedostępny.");
  matches[0]["Nick"]=nick;
  string tmp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
  try{
   byte[] data=Utf30.GetBytes(Serializer30().Serialize(rows));
   using(var file=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){file.Write(data,0,data.Length);file.Flush(true);}
   File.Replace(tmp,path,null);
  }finally{if(File.Exists(tmp))File.Delete(tmp);}
 }
 internal static int TestSkirmishAssignment31(){
  string dir=Path.Combine(Path.GetTempPath(),"OT-skirmish-test-"+Guid.NewGuid().ToString("N"));
  try{
   Directory.CreateDirectory(dir);string path=Path.Combine(dir,"solo-skirmish31.json");
   string id=new string('a',32),other=new string('b',32);
   long at=(long)(DateTime.UtcNow-new DateTime(1970,1,1,0,0,0,DateTimeKind.Utc)).TotalSeconds;
   Obj a=new Obj{{"Id",id},{"At",at},{"Won",true},{"Civ",4},{"Mode","deathmatch"},{"Ticks",20000},{"Title","Test"},{"Side",128},{"Difficulty",2},{"Cheats",false}};
   Obj b=new Obj(a);b["Id"]=other;b["Nick"]="Other";
   File.WriteAllText(path,Serializer30().Serialize(new[]{a,b}),Utf30);
   AssignSkirmishFile31(path,id,"Synthetic");
   var rows=ReadSkirmishFile31(path);
   if(rows.Length!=2||Field30(rows[0],"Nick")!="Synthetic"||Field30(rows[1],"Nick")!="Other"||!ValidSkirmishLocal31(rows[0]))return 41;
   try{AssignSkirmishFile31(path,id,"Different");return 42;}catch(IOException){}
   try{AssignSkirmishFile31(path,other,"Synthetic");return 43;}catch(IOException){}
   var safe=PublicSkirmish31(rows[0]);if(safe.ContainsKey("Nick")||safe.ContainsKey("Session")||safe.ContainsKey("Password"))return 44;
   return 0;
  }catch{return 45;}
  finally{try{if(Directory.Exists(dir))Directory.Delete(dir,true);}catch{}}
 }
 async Task<object> ClaimSkirmish31(Obj q,Form window){
  if(String.IsNullOrEmpty(token30)||String.IsNullOrEmpty(nick30))throw new IOException("Zaloguj się.");
  string id=Field30(q,"Id");
  if(!System.Text.RegularExpressions.Regex.IsMatch(id,"^[a-f0-9]{32}$"))throw new IOException("Nieprawidłowy wynik.");
  if(MessageBox.Show(window,"Przypisać tę niezweryfikowaną potyczkę do konta "+nick30+"? Nie będzie można przypisać jej ponownie.","OpenTzar – przypisanie potyczki",MessageBoxButtons.YesNo,MessageBoxIcon.Question)!=DialogResult.Yes)return await ProfileSkirmishes31();
  using(var guard=new FileStream(Path.Combine(SkirmishRoot31,"solo-launch.lock"),FileMode.OpenOrCreate,FileAccess.ReadWrite,FileShare.None)){
   // Also share the engine writer's OS file-lock, in case a standalone game bypassed the launcher.
   using(var historyLock=new FileStream(Path.Combine(Path.GetDirectoryName(SkirmishPath31),"solo-skirmish31.lock"),FileMode.OpenOrCreate,FileAccess.ReadWrite,FileShare.ReadWrite)){
    historyLock.Lock(0,1);try{AssignSkirmishFile31(SkirmishPath31,id,nick30);}finally{historyLock.Unlock(0,1);}
   }
  }
  return await ProfileSkirmishes31();
 }
 async Task<object> Command30(Obj q,Form window){
  string op=Field30(q,"Action");
  if(op=="init"){await RestoreRemember31();return new {Nick=nick30,Local=String.IsNullOrEmpty(Host30)||Twin35,Game=Original(prefs.path),Test=smoke30,Pair=Twin35,Seat=Seat35,Profile=Profile42(),PublicBeta=Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1",LoginNotice=loginNotice31};}
  if(op=="close"){window.Close();return true;}
  if(op=="avatarPick"){
   if(String.IsNullOrEmpty(token30))throw new IOException("Zaloguj się.");
   return AvatarPick43(window);
  }
  if(op=="cancel"){End30(client30);return true;}
  if(op=="mail"&&(String.IsNullOrEmpty(Host30)||Twin35)){
   var path=Path.Combine(Twin35?Path.GetDirectoryName(CA30):Data30,"skrzynka-testowa.txt");
   if(!File.Exists(path))throw new IOException("Skrzynka jest pusta.");
   foreach(var row in File.ReadLines(path).Reverse()){
    var mail=Json.Deserialize<string[]>(row);
    if(mail[0]==Field30(q,"Email").ToLowerInvariant()&&mail[1]==Field30(q,"Op"))return mail[2];
   }
   throw new IOException("Brak kodu dla tego adresu testowego.");
  }
  if(op=="check"){CheckGame30();return true;}
  if(op=="skirmish_profile31")return await ProfileSkirmishes31();
  if(op=="skirmish_claim31")return await ClaimSkirmish31(q,window);
  if(op=="local"){
   var rows=await Task.Run(()=>Local30());
   foreach(var r in rows)r.Remove("Proof");
   return rows;
  }
  var allowed=" capabilities verify forgot register reset login logout rooms create enter leave ready chat invite poll change hall tv21 stats history contacts friend ignore portrait avatar_get avatar_put avatar_clear profile glory recent postmatch cases mine appeal report praise overall records catalog board join back spectate watch submit solo presence users31 public_profile31 friend_request31 friend_accept31 friend_decline31 friend_cancel31 friend_remove31 dm_read31 dm_send31 match_invites31 match_decline31 ";
  if(op==""||op.Contains(" ")||!allowed.Contains(" "+op+" "))throw new InvalidOperationException();
  if(op=="solo"||op=="join"||op=="back"||op=="watch"||op=="spectate"){
   if(op!="solo"){q["Nick"]=nick30;q["Session"]=token30;}
   window.WindowState=FormWindowState.Minimized;
   try{
    int code=await Play30(op=="solo"?null:Json.Serialize(q));
    if(op=="solo"&&(code==0||code==42))await SyncAfterSolo31();
    if(op=="solo"&&code==PortalHandoff31)return new {OpenLobby=true};
    if(code!=0)throw new IOException(code==31?"Nie udało się wejść do gry. Sprawdź pokój i sesję.":"Gra została przerwana ("+code+").");
    return true;
   }finally{window.WindowState=FormWindowState.Normal;window.Bounds=Screen.FromControl(this).Bounds;window.Activate();}
  }
  if(op=="ready")CheckGame30();
  q.Remove("Session");q.Remove("RememberToken");
  if(op=="logout")return await LogoutRemember31();
  if(!(" capabilities verify forgot register reset login ".Contains(" "+op+" "))){
   if(String.IsNullOrEmpty(token30))throw new IOException("Zaloguj się.");
   q["Nick"]=nick30;q["Session"]=token30;
  }
  byte[] proof=null;
  if(op=="submit"){
   var rows=await Task.Run(()=>Local30());
   var r=rows[Convert.ToInt32(q["Index"])];
   if(Field30(r,"Digest")!=Field30(q,"Digest")||!r.ContainsKey("Proof"))throw new IOException("Brak zgodnej powtórki.");
   proof=Utf30.GetBytes(Serializer30().Serialize(r["Proof"]));r.Remove("Proof");
   if(proof.Length>2000000)throw new IOException("Za duża powtórka.");
   q.Remove("Digest");q.Remove("Index");q["Run"]=r;q["Bytes"]=proof.Length;
  }
  q["Build"]=Build42;q["Profile"]=Profile42();
  if(op=="login")return await LoginRemember31(q);
  var data=Json.Serialize(q);
  return await Task.Run(()=>Ask30(data,proof));
 }
 void Open30(bool tv,string page="lobby"){
  if(tv)page="tv";
  try{
   Connect30();
   using(var window=new Form{Text="OpenTzar • "+(page=="tv"?"TV Tzar":page=="rank"?"Rankingi":"Multiplayer"),StartPosition=FormStartPosition.CenterScreen,BackColor=Color.Black,MinimumSize=new Size(780,600),Icon=Icon}){
    var area=Screen.FromControl(this).Bounds;
    window.MinimumSize=Size.Empty;window.FormBorderStyle=FormBorderStyle.None;
    window.StartPosition=FormStartPosition.Manual;window.Bounds=area;

    var web=new WebView2{Dock=DockStyle.Fill,DefaultBackgroundColor=Color.Black};
    window.Controls.Add(web);
    window.FormClosing+=(s,e)=>{if(Active30(client30))e.Cancel=true;};
    window.Shown+=async(s,e)=>{
     try{
      var env=await CoreWebView2Environment.CreateAsync(null,Path.Combine(Root,"WebV6"));
      await web.EnsureCoreWebView2Async(env);
      var core=web.CoreWebView2;
      core.Settings.AreDevToolsEnabled=false;core.Settings.AreDefaultContextMenusEnabled=false;
      core.Settings.IsPasswordAutosaveEnabled=false;core.Settings.IsGeneralAutofillEnabled=false;
      core.Settings.AreBrowserAcceleratorKeysEnabled=false;
      core.SetVirtualHostNameToFolderMapping("v6.invalid",Path.Combine(AppDir,"ui"),CoreWebView2HostResourceAccessKind.DenyCors);
      string url=Origin30+"index.html#"+page;
      core.NavigationStarting+=(o,a)=>{if(a.Uri!=url)a.Cancel=true;};
      core.NewWindowRequested+=(o,a)=>{a.Handled=true;};
      core.WebMessageReceived+=async(o,a)=>{
       if(new Uri(a.Source).GetLeftPart(UriPartial.Path)!=Origin30+"index.html")return;
       int id=-1;
       try{
        var req=Json.Deserialize<Obj>(a.WebMessageAsJson);id=Convert.ToInt32(req["id"]);req.Remove("id");
        if(smoke30&&Field30(req,"Action")=="failed"){File.WriteAllText("FAIL30.txt",Field30(req,"Info"));window.Close();return;}
        if(smoke30&&Field30(req,"Action")=="passed"){
         using(var stream=File.Create("FINAL-RC1.png"))await core.CapturePreviewAsync(CoreWebView2CapturePreviewImageFormat.Png,stream);
         File.WriteAllText("PASS30.txt","WebView2 + TLS OK");window.Close();return;
        }
        var result=await Command30(req,window);
        if(!web.IsDisposed)core.PostWebMessageAsJson(Json.Serialize(new {id=id,value=result}));
       }catch(Exception ex){
        if(!web.IsDisposed)core.PostWebMessageAsJson(Json.Serialize(new {id=id,error=ex.Message}));
        if(smoke30)File.WriteAllText("FAIL30.txt",ex.Message);
       }
      };
      core.Navigate(url);
     }catch(Exception ex){if(smoke30)File.WriteAllText("FAIL30.txt",ex.ToString());else MessageBox.Show(ex.Message);window.Close();}
    };
    Hide();window.ShowDialog();
   }
  }catch(Exception ex){if(smoke30)File.WriteAllText("FAIL30.txt",ex.ToString());else MessageBox.Show(ex.Message);}
  finally{if(smoke30||Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1")Close();else{Show();Activate();}}
 }
}
