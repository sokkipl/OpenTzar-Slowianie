from pathlib import Path
import hashlib,zipfile,json,sys
root=Path.cwd()
sha=lambda b:hashlib.sha256(b).hexdigest()
zpath=root/'rc2/qa-source.zip'
assert sha(zpath.read_bytes())=='509a97d0dff1d3a2903426a325d9b0516e68f1f3203c0a51803282a1178dfed0'
src=root/'route-source';src.mkdir(exist_ok=True)
def patch(s,a,b):
 assert s.count(a)==1,(a[:150],s.count(a));return s.replace(a,b)
with zipfile.ZipFile(zpath) as z:
 for name,digest in {'Stone.cs':'484e238d0938aba49462632655e98796abaff4840096c62557a2f4d60282ab93','PublicBeta.cs':'defb8753a055a9168b6e570129d30c456ea3a7660579c75be047b46d1e2bbae9','Pair.cs':'0cc3dba841b6313467f691cfcc8fa8fcaa18672411c60efbc2c9c20c57fa7474','NativeDirect.cs':'c95ee5ac952270232729285f456f20c9658eb5e0bfed972008b7522e0a5bd677'}.items():
  b=z.read('launcher/'+name);assert sha(b)==digest
  (src/name).write_bytes(b)
p=src/'Stone.cs';s=p.read_text(encoding='utf-8-sig').replace('ProfilesRC2Test','ProfilesRC1').replace('0.29 TEST','0.30')
s=patch(s,'  Shown+=(s,e)=>{if(Environment.GetEnvironmentVariable("OT33_PAIR")=="1"||smoke30||Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1")Open30(Seat35==3);};','''  if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"){Opacity=0;ShowInTaskbar=false;}
  Shown+=(s,e)=>{
   if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"){
    Open30(false,PublicBeta.RouteFromEnvironment());return;
   }
   if(Environment.GetEnvironmentVariable("OT33_PAIR")=="1"||smoke30)Open30(Seat35==3);
  };''')
p.write_text(s,encoding='utf-8-sig')
p=src/'PublicBeta.cs';s=p.read_text(encoding='utf-8-sig').replace('MultiPublicBetaRC2Test','MultiPublicBeta')
s=patch(s,'static class PublicBeta {','''static class PublicBeta {
 public static string ValidateRoute(string route){
  if(route=="lobby"||route=="tv"||route=="rank")return route;
  throw new ArgumentException("Nieznana zakładka multiplayer.");
 }
 public static string RouteFromEnvironment(){return ValidateRoute(Environment.GetEnvironmentVariable("OT_PUBLIC_PORTAL")??"lobby");}
 public static string Route(string[] args){
  string route="lobby";bool found=false;
  foreach(string a in args){
   if(a=="--public")continue;
   if(a.StartsWith("--portal=",StringComparison.Ordinal)&&!found){route=ValidateRoute(a.Substring(9));found=true;continue;}
   throw new ArgumentException("Nieprawidłowy parametr uruchomienia.");
  }
  return route;
 }
 static int TestRoutes(){
  if(Route(new[]{"--public"})!="lobby")return 11;
  foreach(string r in new[]{"lobby","tv","rank"})if(Route(new[]{"--public","--portal="+r})!=r)return 12;
  foreach(string[] bad in new[]{new[]{"--public","--portal=x"},new[]{"--public","--portal=tv","--portal=rank"},new[]{"--public","--bad"}}){
   try{Route(bad);return 13;}catch(ArgumentException){}
  }
  return 0;
 }''')
s=patch(s,'   Application.EnableVisualStyles();','''   if(Array.IndexOf(args,"--selftest-direct-routes")>=0)return TestRoutes();
   string route=Route(args);
   Application.EnableVisualStyles();''')
s=patch(s,'   Environment.SetEnvironmentVariable("OT_PUBLIC_BETA","1");','''   Environment.SetEnvironmentVariable("OT_PUBLIC_BETA","1");
   Environment.SetEnvironmentVariable("OT_PUBLIC_PORTAL",route);''')
s=patch(s,'UseShellExecute=false,WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory','UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=AppDomain.CurrentDomain.BaseDirectory')
p.write_text(s,encoding='utf-8-sig')
p0=root/'rc2_next/avatar/Portal.cs';b=p0.read_bytes().replace(b'\r\n',b'\n');assert sha(b)=='75048a647111f936304847410c46ad434a140cef02de71d50672d45c7ec3758d'
s=b.decode('utf-8-sig')
s=patch(s,'finally{if(smoke30)Close();else{Show();Activate();}}','finally{if(smoke30||Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1")Close();else{Show();Activate();}}')
s=patch(s,'Text="OpenTzar FINAL-RC1   •   "+(Seat35==3?"TV Tzar":"Gracz "+Seat35)','Text="OpenTzar • "+(page=="tv"?"TV Tzar":page=="rank"?"Rankingi":"Multiplayer")')
(src/'Portal.cs').write_text(s,encoding='utf-8-sig')
print('Exact RC2.3 managed sources; direct portal routes allowlisted; old secondary launcher never visible and closes on return.')
