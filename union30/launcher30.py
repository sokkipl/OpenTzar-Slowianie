from pathlib import Path
import sys,hashlib,json
# The previous, reviewed generator pins all MSI files and rejects extra executable content.
sys.argv=[sys.argv[0],sys.argv[1],sys.argv[2]]
exec(compile(Path('union30/launcher29_base.py').read_text(encoding='utf-8'), 'launcher29.py','exec'))
p=Path('Launcher29.cs');s=p.read_text(encoding='utf-8-sig')
def e(a,b):
 global s
 assert s.count(a)==1,(a[:100],s.count(a));s=s.replace(a,b)
e('const string LauncherVersion="0.29";','const string LauncherVersion="0.30";')
e('string newer=Path.Combine(probe,"0.30","OpenTzarLauncher.exe");','string newer=Path.Combine(probe,"0.31","OpenTzarLauncher.exe");')
e('IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.30")','IsNewerInstalledShortcut(Path.GetFullPath(newer),probe,"0.31")')
e('form.launcherRemote=new LauncherRelease{version="0.30"};','form.launcherRemote=new LauncherRelease{version="0.31"};')
e('multi-beta-v0.29-open/OpenTzar_Multiplayer_Beta_0.29_Windows_x64.msi','multi-beta-v0.30-unified/OpenTzar_Multiplayer_Beta_0.30_Windows_x64.msi')
e('RectangleF MultiplayerPendingBounds(){return L(626,576,400,40);}','''RectangleF[] MultiplayerBounds(){return new[]{L(418,508,258,54),L(692,508,258,54),L(966,508,258,54)};}
 static readonly string[] PortalNames={"MULTIPLAYER","TV TZAR","RANKINGI"};
 static readonly string[] PortalPages={"lobby","tv","rank"};
 static string PortalArgs(string page){
  if(!PortalPages.Contains(page))throw new ArgumentException("Nieznana zakładka multiplayer.");
  return "--public --portal="+page;
 }
 Action<string> previewPortalRoute;''')
e('  ActionButton(g,626,576,400,40,"MULTIPLAYER – BETA",20,RunMultiBeta);','''  for(int i=0;i<PortalNames.Length;i++){
   string page=PortalPages[i];
   ActionButton(g,418+i*274,508,258,54,PortalNames[i],22,()=>RunMultiBeta(page),i==0);
  }''')
e('void LaunchMultiBeta(){','void LaunchMultiBeta(string page){')
e('Pobierz instalator beta 0.29 w przeglądarce. Po instalacji kliknij MULTIPLAYER – BETA ponownie.','Pobierz instalator beta 0.30 w przeglądarce. Po instalacji wybierz ponownie zakładkę multiplayer.')
e('new ProcessStartInfo(exe,"--public"){UseShellExecute=false,WorkingDirectory=dir}','new ProcessStartInfo(exe,PortalArgs(page)){UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=dir}')
e('Multiplayer beta 0.29 uruchomiony. Zaloguj się lub utwórz konto.','Multiplayer uruchomiony. Zaloguj się lub utwórz konto.')
e('async void RunMultiBeta(){await Job(LaunchMultiBeta);}','''async void RunMultiBeta(string page){
  if(previewLayout&&previewPortalRoute!=null){previewPortalRoute(page);return;}
  await Job(()=>LaunchMultiBeta(page));
 }''')
e('''   string[] titles={"Wersja gry","Gra bazowa","Gotowość"};
   string[] values={installed?Display(local):"Do zainstalowania",original?"Oryginalny Tzar wykryty":"Nie znaleziono Tzar.exe",installed&&original?"Gra gotowa do uruchomienia":"Wymaga instalacji lub ścieżki"};
   for(int i=0;i<titles.Length;i++){var x=406+i*275;PaintText(g,L(x,500,275,33),titles[i],23,true,Ink);P(g,x,536,275,34,values[i],18,true);}
   PaintMultiplayerPending(g);''','''   PaintMultiplayerPending(g);
   P(g,425,570,795,35,(installed?Display(local):"Do zainstalowania")+"  •  "+(original?"Oryginalny Tzar wykryty":"Wskaż oryginalnego Tzara"),20,true);''')
# Letterbox at all aspect ratios; same mapping used by paint, input and real path text box.
e('float Sx{get{return ClientSize.Width/1088f;}}float Sy{get{return ClientSize.Height/(float)CanvasHeight;}}','''float Sx{get{return Math.Max(0.01f,Math.Min(ClientSize.Width/1088f,ClientSize.Height/(float)CanvasHeight));}}float Sy{get{return Sx;}}
 float Ox{get{return (ClientSize.Width-1088f*Sx)/2;}}float Oy{get{return (ClientSize.Height-CanvasHeight*Sy)/2;}}''')
e('pathBox.Bounds=new Rectangle((int)((r.X-280)*Sx),(int)(r.Y*Sy),(int)(r.Width*Sx),(int)(r.Height*Sy))','pathBox.Bounds=new Rectangle((int)(Ox+(r.X-280)*Sx),(int)(Oy+r.Y*Sy),(int)(r.Width*Sx),(int)(r.Height*Sy))')
e('g.ScaleTransform(Sx,Sy);g.TranslateTransform(-280,0);','g.ResetTransform();g.ResetClip();g.Clear(Color.Black);g.SetClip(new RectangleF(Ox,Oy,1088*Sx,CanvasHeight*Sy));g.TranslateTransform(Ox,Oy);g.ScaleTransform(Sx,Sy);g.TranslateTransform(-280,0);')
e('return new PointF(p.X/Sx+280,p.Y/Sy);','return new PointF((p.X-Ox)/Sx+280,(p.Y-Oy)/Sy);')
e('foreach(var width in new[]{720,960})','foreach(var width in new[]{720,960,1920})')
e('''       var pending=form.MultiplayerPendingBounds();
       var multi=form.hits.Single(h=>h.name=="MULTIPLAYER – BETA");
       if(!form.L(400,494,846,855-494).Contains(pending)||multi.r!=pending||form.hits.Any(h=>h!=multi&&h.r.IntersectsWith(pending)))
        throw new IOException("Multiplayer action overlaps another control or is missing");
       ReadBeta();''','''       var bounds=form.MultiplayerBounds();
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
       ReadBeta();''')
e('int height=width*3/4;','int height=width==1920?1080:width*3/4;')
e('if(width==960)bmp.Save(Path.Combine(folder,"launcher-page-"+page+".png"),System.Drawing.Imaging.ImageFormat.Png);','if(width==960)bmp.Save(Path.Combine(folder,"launcher-page-"+page+".png"),System.Drawing.Imaging.ImageFormat.Png);if(width==1920&&page==0)bmp.Save(Path.Combine(folder,"launcher-wide.png"),System.Drawing.Imaging.ImageFormat.Png);')
e('for(int y=508;y<=546;y++)for(int x=184;x<=770;x++)','for(int y=(int)(form.Oy+704*form.Sy);y<=(int)(form.Oy+755*form.Sy);y++)for(int x=(int)(form.Ox+(488-280)*form.Sx);x<=(int)(form.Ox+(1154-280)*form.Sx);x++)')
Path('Launcher30.cs').write_text(s,encoding='utf-8-sig')
print('Launcher 0.30: three direct portal buttons and uniform aspect ratio with corresponding hit-test coordinates.')
