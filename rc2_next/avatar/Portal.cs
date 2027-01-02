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
  CheckGame30();Directory.CreateDirectory(Data30);SaveGameSettings();
  string src=Path.GetFullPath(prefs.path).TrimEnd('\\');
  var p=Program30("OpenTzar.exe","--root \""+UserData+"\" --source \""+src+"\" --skip-intro");
  p.WorkingDirectory=Game;p.CreateNoWindow=false;
  if(request!=null){SetNetworkMods42(p);}
  else {SetGameModEnvironment(p,local,PfOn(),ModOn(FormationsId),ModOn(GateId),ModOn(ModesId),ModOn(CannonId),ModOn(IronId),ModOn(SiegeId));SetRenderer(p,local,prefs.renderer);}
  p.EnvironmentVariables.Remove("OT_LAUNCH30");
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
  var path=Path.Combine(UserData,"solo12.json");
  if(!File.Exists(path))return new Obj[0];
  return Serializer30().Deserialize<Obj[]>(File.ReadAllText(path));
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
 async Task<object> Command30(Obj q,Form window){
  string op=Field30(q,"Action");
  if(op=="init")return new {Nick=nick30,Local=String.IsNullOrEmpty(Host30)||Twin35,Game=Original(prefs.path),Test=smoke30,Pair=Twin35,Seat=Seat35,Profile=Profile42(),PublicBeta=Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"};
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
  if(op=="local"){
   var rows=await Task.Run(()=>Local30());
   foreach(var r in rows)r.Remove("Proof");
   return rows;
  }
  var allowed=" capabilities verify forgot register reset login logout rooms create enter leave ready chat invite poll change hall tv21 stats history contacts friend ignore portrait avatar_get avatar_put avatar_clear profile glory recent postmatch cases mine appeal report praise overall records catalog board join back spectate watch submit solo ";
  if(op==""||op.Contains(" ")||!allowed.Contains(" "+op+" "))throw new InvalidOperationException();
  if(op=="solo"||op=="join"||op=="back"||op=="watch"||op=="spectate"){
   if(op!="solo"){q["Nick"]=nick30;q["Session"]=token30;}
   window.WindowState=FormWindowState.Minimized;
   try{
    int code=await Play30(op=="solo"?null:Json.Serialize(q));
    if(code!=0)throw new IOException(code==31?"Nie udało się wejść do gry. Sprawdź pokój i sesję.":"Gra została przerwana ("+code+").");
    return true;
   }finally{window.WindowState=FormWindowState.Normal;window.Activate();}
  }
  if(op=="ready")CheckGame30();
  q.Remove("Session");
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
  var data=Json.Serialize(q);
  object result=await Task.Run(()=>Ask30(data,proof));
  if(op=="login"){
   token30=(string)((Obj)result)["Session"];nick30=Field30(q,"Nick");return new {Nick=nick30};
  }
  if(op=="logout"){nick30=null;token30=null;}
  return result;
 }
 void Open30(bool tv,string page="lobby"){
  if(tv)page="tv";
  try{
   Connect30();
   using(var window=new Form{Text="OpenTzar FINAL-RC1   •   "+(Seat35==3?"TV Tzar":"Gracz "+Seat35),StartPosition=FormStartPosition.CenterScreen,BackColor=Color.Black,MinimumSize=new Size(780,600),Icon=Icon}){
    var area=Screen.FromControl(this).WorkingArea;
    window.ClientSize=new Size(Math.Min(1110,area.Width-32),Math.Min(1008,area.Height-65));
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
  finally{if(smoke30)Close();else{Show();Activate();}}
 }
}
