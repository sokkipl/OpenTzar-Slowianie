// Replacement from the 0.27 launcher comment through (excluding) static readonly Color Ink.
// Manifest is embedded only in a trusted, signed Launcher. No runtime manifest or signer pin fetch.
 RectangleF MultiplayerPendingBounds(){return L(626,576,400,40);}
 void PaintMultiplayerPending(Graphics g){
  ActionButton(g,626,576,400,40,"MULTIPLAYER – BETA",20,RunMultiBeta);
 }
 public class BetaRelease {public string url,sha256,payloadId,publisherCertSha256,productCode;public Dictionary<string,string> files;}
 static void BetaPath(string n){
  Safe(Game,n);
  if(n.Length>240||n.Any(c=>c<32||c=='*'||c=='?'||c=='"'||c=='<'||c=='>'||c=='|'||Char.IsSurrogate(c)))throw new IOException("Nieprawidłowa ścieżka beta.");
  var parts=n.Split('/');
  foreach(var p in parts){
   var d=p.Split('.')[0].ToUpperInvariant();
   if(d=="CON"||d=="PRN"||d=="AUX"||d=="NUL"||(d.Length==4&&(d.StartsWith("COM")||d.StartsWith("LPT"))&&d[3]>='1'&&d[3]<='9'))
    throw new IOException("Niedozwolona nazwa urządzenia.");
  }
  var name=parts.Last().ToLowerInvariant();
  var ext=Path.GetExtension(name);
  if(new[]{"server.exe","verify13.exe","accounts11.json","smoke-accounts.json","known_hosts","ready.json","source13.txt"}.Contains(name)
   ||new[]{".pem",".key",".pfx",".p12",".snk",".wdt",".wdk",".cmd",".bat",".ps1",".vbs",".scr",".msi",".py"}.Contains(ext)
   ||parts.Any(x=>new[]{"src","tests","local-test","local_tests","test","test-fixture"}.Contains(x.ToLowerInvariant()))
   ||new[]{"start_vps","test_","smoke_","localtest","local-test"}.Any(x=>name.StartsWith(x,StringComparison.Ordinal)))
    throw new IOException("Niedozwolony składnik klienta: "+n);
 }
 static string BetaDigest(byte[] bytes){
  using(var sha=SHA256.Create())return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-","").ToLowerInvariant();
 }
 static string BetaPayloadId(Dictionary<string,string> files){
  var s=new System.Text.StringBuilder();
  foreach(var kv in files.OrderBy(kv=>kv.Key,StringComparer.Ordinal))s.Append(kv.Value).Append(' ').Append(kv.Key).Append('\n');
  return BetaDigest(new System.Text.UTF8Encoding(false,true).GetBytes(s.ToString()));
 }
 static BetaRelease ReadBeta(){
  using(var stream=typeof(StoneLauncher).Assembly.GetManifestResourceStream("multi.beta")){
   if(stream==null)throw new IOException("Brak manifestu wersji beta.");
   using(var reader=new StreamReader(stream)){
    var m=Json.Deserialize<BetaRelease>(reader.ReadToEnd());Guid product;
    if(m==null||!HashOK(m.payloadId)||!HashOK(m.sha256)||!HashOK(m.publisherCertSha256)
     ||!Guid.TryParse(m.productCode,out product)||product==Guid.Empty
     ||m.url!=Prefix+"multi-beta-public-channel/OpenTzar_MULTI_BETA_"+m.payloadId+".msi"
     ||m.files==null||m.files.Count<1||m.files.Count>1600||!m.files.ContainsKey("OpenTzar-FINAL-RC1.exe"))
     throw new IOException("Nieprawidłowy manifest MSI beta.");
    var keys=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    foreach(var kv in m.files){BetaPath(kv.Key);if(!HashOK(kv.Value)||kv.Value!=kv.Value.ToLowerInvariant()||!keys.Add(kv.Key))throw new IOException("Nieprawidłowy plik beta.");}
    if(BetaPayloadId(m.files)!=m.payloadId)throw new IOException("Niezgodny identyfikator zawartości beta.");
    return m;
   }
  }
 }
 static bool BetaNoReparse(string p){
  var f=File.GetAttributes(p);return (f&FileAttributes.ReparsePoint)==0;
 }
 [DllImport("msi.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int MsiQueryProductStateW(string product);
 static bool VerifiedBeta(string dir,BetaRelease m){
  Guid product;
  if(!Guid.TryParse(m.productCode,out product)||MsiQueryProductStateW(product.ToString("B"))!=5||!Directory.Exists(dir))return false;
  try{
   string p=dir;
   while(!String.Equals(p,Root,StringComparison.OrdinalIgnoreCase)){
    if(!BetaNoReparse(p))return false;p=Path.GetDirectoryName(p);
    if(String.IsNullOrEmpty(p))return false;
   }
   if(!BetaNoReparse(Root))return false;
   var pending=new Stack<string>();pending.Push(dir);
   var seen=new HashSet<string>(StringComparer.Ordinal);
   while(pending.Count>0){
    var d=pending.Pop();
    foreach(var item in Directory.GetFileSystemEntries(d)){
     if(!BetaNoReparse(item))return false;
     if(Directory.Exists(item)){pending.Push(item);continue;}
     string n=item.Substring(dir.Length+1).Replace('\\','/');
     if(!m.files.ContainsKey(n)||!seen.Add(n)||!Match(item,m.files[n]))return false;
    }
   }
   return seen.Count==m.files.Count;
  }catch{return false;}
 }
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
 struct BetaTrustFile {public uint cbStruct;[MarshalAs(UnmanagedType.LPWStr)]public string path;public IntPtr hFile,knownSubject;}
 [StructLayout(LayoutKind.Sequential)]
 struct BetaTrustData {
  public uint cbStruct;public IntPtr pPolicy,pClient;public uint ui,revocation,choice;
  public IntPtr pFile;public uint stateAction;public IntPtr stateData,url;
  public uint flags,uiContext;public IntPtr signatureSettings;
 }
 [StructLayout(LayoutKind.Sequential)]
 struct BetaProviderCertPrefix {public uint cbStruct;public IntPtr pCert;}
 [DllImport("wintrust.dll",ExactSpelling=true,PreserveSig=true)]
 static extern int WinVerifyTrust(IntPtr hwnd,ref Guid action,ref BetaTrustData data);
 [DllImport("wintrust.dll",ExactSpelling=true)]
 static extern IntPtr WTHelperProvDataFromStateData(IntPtr state);
 [DllImport("wintrust.dll",ExactSpelling=true)]
 static extern IntPtr WTHelperGetProvSignerFromChain(IntPtr data,uint signer,[MarshalAs(UnmanagedType.Bool)]bool counter,uint counterIndex);
 [DllImport("wintrust.dll",ExactSpelling=true)]
 static extern IntPtr WTHelperGetProvCertFromChain(IntPtr signer,uint index);
 static void VerifyBetaPublisher(string path,string pin){
  // Windows Authenticode generic verify; online revocation checks, default policy, primary signer.
  var f=new BetaTrustFile{cbStruct=(uint)Marshal.SizeOf(typeof(BetaTrustFile)),path=path};
  IntPtr fp=Marshal.AllocHGlobal(Marshal.SizeOf(typeof(BetaTrustFile)));
  bool marshaled=false;
  var action=new Guid("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");
  var d=new BetaTrustData{cbStruct=(uint)Marshal.SizeOf(typeof(BetaTrustData)),ui=2,revocation=1,choice=1,pFile=fp,stateAction=1,flags=0x80|0x2000,uiContext=0};
  try{
   Marshal.StructureToPtr(f,fp,false);marshaled=true;
   // Non-interactive cryptographic preflight only; user's actual Windows AES and MSI UI are not suppressed.
   int rc=WinVerifyTrust(new IntPtr(-1),ref action,ref d);
   if(rc!=0)throw new IOException("MSI beta nie ma zaufanego podpisu (WinTrust 0x"+rc.ToString("X8")+").");
   var prov=WTHelperProvDataFromStateData(d.stateData);
   IntPtr signer=prov==IntPtr.Zero?IntPtr.Zero:WTHelperGetProvSignerFromChain(prov,0,false,0);
   IntPtr cp=signer==IntPtr.Zero?IntPtr.Zero:WTHelperGetProvCertFromChain(signer,0);
   if(cp==IntPtr.Zero)throw new IOException("Brak potwierdzonego podpisującego MSI.");
   var prefix=(BetaProviderCertPrefix)Marshal.PtrToStructure(cp,typeof(BetaProviderCertPrefix));
   if(prefix.pCert==IntPtr.Zero)throw new IOException("Brak certyfikatu podpisującego MSI.");
   using(var cert=new System.Security.Cryptography.X509Certificates.X509Certificate2(prefix.pCert)){
    if(!String.Equals(BetaDigest(cert.RawData),pin,StringComparison.OrdinalIgnoreCase))throw new IOException("Podpis MSI nie należy do zatwierdzonego wydawcy.");
   }
  }finally{
   try{if(d.stateData!=IntPtr.Zero){d.stateAction=2;WinVerifyTrust(new IntPtr(-1),ref action,ref d);}}
   finally{if(marshaled)Marshal.DestroyStructure(fp,typeof(BetaTrustFile));Marshal.FreeHGlobal(fp);}
  }
 }
 Process multiBetaProcess;
 void LaunchMultiBeta(){
  if(multiBetaProcess!=null&&!multiBetaProcess.HasExited)throw new IOException("Multiplayer jest już uruchomiony.");
  var m=ReadBeta();
  string parent=Path.Combine(Root,"MultiBeta"),dir=Path.Combine(parent,m.payloadId);
  Directory.CreateDirectory(parent);
  if(!BetaNoReparse(Root)||!BetaNoReparse(parent))throw new IOException("Niedozwolony katalog beta.");
  if(!VerifiedBeta(dir,m)){
   string stage=Path.Combine(parent,"stage-"+Guid.NewGuid().ToString("N"));
   Directory.CreateDirectory(stage);
   string msi=Path.Combine(stage,"OpenTzar_MULTI_BETA_"+m.payloadId+".msi");
   try{
    Say("Pobieranie podpisanego instalatora multiplayer beta...");
    using(var c=Client())c.DownloadFile(m.url,msi);
    if(!Match(msi,m.sha256))throw new IOException("Nieprawidłowa suma MSI beta.");
    VerifyBetaPublisher(msi,m.publisherCertSha256);
    // Keep the exact existing Windows Attachment Services CheckPolicy / Prompt / Save path.
    CheckDownloaded(msi,m.url);
    // Lock against modification until Windows Installer finishes.
    using(var hold=new FileStream(msi,FileMode.Open,FileAccess.Read,FileShare.Read)){
     if(!Match(msi,m.sha256))throw new IOException("Plik MSI zmieniono po kontroli Windows.");
     VerifyBetaPublisher(msi,m.publisherCertSha256);
     var pi=new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,"msiexec.exe"),"/i \""+msi+"\" /norestart"){UseShellExecute=true,WorkingDirectory=stage};
     Say("Zatwierdź standardowy instalator Windows.");
     using(var proc=Process.Start(pi)){
      if(proc==null)throw new IOException("Nie udało się uruchomić Instalatora Windows.");
      proc.WaitForExit();
      if(proc.ExitCode!=0)throw new IOException("Instalator Windows nie zakończył instalacji (kod "+proc.ExitCode+"). Poprzednia wersja pozostaje bez zmian.");
     }
    }
    if(!VerifiedBeta(dir,m))throw new IOException("Instalacja beta nie odpowiada manifestowi; nic nie zostanie uruchomione.");
   }finally{
    try{if(File.Exists(msi))File.Delete(msi);if(Directory.Exists(stage))Directory.Delete(stage,false);}catch(IOException){}catch(UnauthorizedAccessException){}
   }
  }
  var p=new ProcessStartInfo(Safe(dir,"OpenTzar-FINAL-RC1.exe"),"--public"){UseShellExecute=false,WorkingDirectory=dir};
  if(Original(prefs.path))p.EnvironmentVariables["OT13_SOURCE"]=Path.GetFullPath(prefs.path);
  else p.EnvironmentVariables.Remove("OT13_SOURCE");
  multiBetaProcess=Process.Start(p);
  Say("Multiplayer beta uruchomiony. Użyj konta testowego.");
 }
 async void RunMultiBeta(){await Job(LaunchMultiBeta);}
