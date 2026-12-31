from pathlib import Path
import hashlib,sys,shutil
root=Path(__file__).parent
src=Path(sys.argv[1])
s=src.read_text(encoding="utf-8-sig")
assert 'const string LauncherVersion="0.25"' in s
def edit(old,new):
 global s
 assert s.count(old)==1,old[:100]
 s=s.replace(old,new)
def cut(a,b,value):
 global s
 i=s.index(a);j=s.index(b,i)
 s=s[:i]+value+s[j:]
edit('class StoneLauncher : Form','partial class StoneLauncher : Form')
edit('"OpenTzar","Player"','"OpenTzar","ProfilesRC1",Environment.GetEnvironmentVariable("OT33_SEAT")??"0"')
edit('Game=Path.Combine(Root,"Game")','Game=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"Game")')
edit('else{Recover();MigrateUserData();prefs=LoadPrefs();local=ReadState(Game);modStates=ReadModStates(ModState);}','''else{Directory.CreateDirectory(Root);prefs=LoadPrefs();
    if(!String.IsNullOrEmpty(Environment.GetEnvironmentVariable("OT13_SOURCE")))prefs.path=Environment.GetEnvironmentVariable("OT13_SOURCE");
    prefs.automatic=false;prefs.desktopShortcut=false;prefs.channel="TESTOWY";
    local=ReadState(Game);modStates=ReadModStates(ModState);}''')
cut('  Shown+=async',' void ApplyWindowMode()', '''  Text="OpenTzar • FINAL RC1";status="FINAL RC1  •  WMP-1.7.28";
  Shown+=(s,e)=>{if(Environment.GetEnvironmentVariable("OT33_PAIR")=="1"||smoke30)Open30(Seat35==3);};
  FormClosing+=(s,e)=>{if(busy)e.Cancel=true;};
  FormClosed+=(s,e)=>Stop30();
 }
''')
edit('void Page(int p){if(busy)return;', 'void Page(int p){if(busy)return;if(p==1){Say("Izolowany FINAL RC1: automatyczne aktualizacje są wyłączone.");return;}')
# Keep the original mod/settings/editor/offline controls; only replace the three
# headings at the top of the Play panel by new direct navigation buttons.
cut('   string[] titles={"Wersja gry"','   if(installed)B(542,635', '''   ActionButton(g,418,508,258,54,"MULTIPLAYER",22,()=>Open30(false),true);
   ActionButton(g,692,508,258,54,"TV TZAR",22,()=>Open30(true));
   ActionButton(g,966,508,258,54,"RANKINGI",22,()=>Open30(false,"rank"));
   P(g,425,570,795,35,original?"FINAL RC1  •  profil serwera "+Profile42():"Wskaż oryginalnego Tzara w ustawieniach",20,true);
''')
# The previous test portal and current launcher run in a separate process
# per seat, hence no public mutex, shortcut or automatic update in this kit.
i=s.index(' [STAThread] public static void Main(string[] args)')
s=s[:i]+''' [STAThread] public static void Main(string[] args){
  ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
  smoke30=args.Contains("--smoke30");
  Application.Run(new StoneLauncher());
 }
}
'''
out=Path('package/src');out.mkdir(parents=True,exist_ok=True)
(out/'Stone.cs').write_text(s,encoding='utf-8-sig')
for name in ['Portal.cs','Pair.cs']:
 shutil.copyfile(root/name,out/name)
ui=Path('package/ui');ui.mkdir(parents=True,exist_ok=True)
for name in ['index.html','portal.js','style.css','v6.js']:
 shutil.copyfile(root/name,ui/name)
print("0.25 launcher source patched for FINAL RC1")
