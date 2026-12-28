"""Generate TEST30 from the pinned 0.18 source. No changes to the distribution tree."""
from pathlib import Path
import sys
s=Path(sys.argv[1]).read_text(encoding="utf-8-sig")
def cut(a,b,value):
 global s
 i=s.index(a);j=s.index(b,i)
 s=s[:i]+value+s[j:]
assert 'const string LauncherVersion="0.18"' in s
s=s.replace('class StoneLauncher : Form','partial class StoneLauncher : Form').replace('"OpenTzar","Player"','"OpenTzar","Player-TEST30"')
cut('  else{Recover();','  for(int i=0;i<skins.Length','''  else{Directory.CreateDirectory(Root);prefs=LoadPrefs();prefs.automatic=false;prefs.desktopShortcut=false;
    prefs.channel="TESTOWY";local=new ReleaseInfo{version="TEST30",channel="TESTOWY"};}
''')
cut('  Shown+=async',' void ApplyWindowMode()', '''  Text="OpenTzar • TEST30";status="TEST30   •   Środowisko testowe";
  Shown+=(s,e)=>{if(smoke30)Open30(false);};
  FormClosed+=(s,e)=>Stop30();
 }
''')
cut('   Add(r,()=>Page(page)','   if(page==tab)', '''   if(page==1||page==4){
    bool tv=page==4;CleanButton(g,r,tv?"TV TZAR":"MULTIPLAYER",22,false);Add(r,()=>Open30(tv),tv?"TV Tzar":"Multiplayer");continue;
   }
   Add(r,()=>Page(page),Tabs[page]);
''')
cut('   // Play action artwork','  }else if(tab==1)', '''   PaintText(g,L(412,496,821,39),"OTWÓRZ MULTIPLAYER",24,true,Ink);
   CleanButton(g,L(432,545,380,62),"LOBBY",25,true);B(432,545,380,62,()=>Open30(false),"Lobby");
   CleanButton(g,L(836,545,381,62),"TV TZAR",25,false);B(836,545,381,62,()=>Open30(true),"TV Tzar");
   B(542,635,567,64,()=>Offline30(false),"Uruchom grę");
   CleanButton(g,L(428,708,387,61),"USTAWIENIA",22,false);B(428,708,387,61,()=>Page(2),"Ustawienia");
   CleanButton(g,L(832,708,387,61),"RANKINGI",22,false);B(832,708,387,61,()=>Open30(false,"rank"),"Rankingi");
   FillOriginalStone(g,L(426,786,795,66));
   P(g,425,793,796,49,Original(prefs.path)?"TEST30   •   Zapis i konta testowe":"Wskaż folder oryginalnego Tzara w ustawieniach",20,true);
''')
cut('   MarkOriginalSwitch(g,867,606','   PaintText(g,L(797,695', '''   FillOriginalStone(g,L(845,600,380,87));P(g,845,605,380,70,"Wyłączone  •  TEST30",20,true);
''')
s=s[:s.index(' [STAThread] public static void Main')]+''' [STAThread] public static void Main(string[] args){
  Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
  smoke30=args.Contains("--smoke30");Application.Run(new StoneLauncher());
 }
}
'''
Path('Stone30.cs').write_text(s,encoding='utf-8-sig')
