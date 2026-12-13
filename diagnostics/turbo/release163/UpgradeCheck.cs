using System;
using System.IO;
using System.Reflection;
using System.Diagnostics;
using System.Windows.Forms;

// Run on a fresh Windows CI machine only. Exercise the real launcher methods
// in both assemblies, using the profile of the disposable runner.
class UpgradeCheck {
    static Type launcher;
    const BindingFlags Static = BindingFlags.Static | BindingFlags.NonPublic;
    static object Call(string method, params object[] args) {
        return launcher.GetMethod(method,Static).Invoke(null,args);
    }
    static string Folder(string name) { return (string)launcher.GetField(name,Static).GetValue(null); }
    static void Check(bool result, string reason) { if (!result) throw new IOException(reason); }
    [STAThread] static int Main(string[] args) {
        try {
            Check(Environment.GetEnvironmentVariable("RUNNER_ENVIRONMENT")=="github-hosted","Requires disposable hosted Windows agent");
            System.Net.ServicePointManager.SecurityProtocol=System.Net.SecurityProtocolType.Tls12;
            launcher=Assembly.LoadFrom(Path.GetFullPath(args[0])).GetType("StoneLauncher",true);
            var app=Call("ParseLauncher",File.ReadAllText("app/launcher.json"));
            Call("VerifyLauncherFiles",Path.GetFullPath("current"),app);
            if(args[1]=="live") {
                Call("ConfirmPublishedRelease",app);
                Application.EnableVisualStyles();
                string installed=Folder("Game");
                Check(!Directory.Exists(Folder("Root")),"Live test requires a fresh runner");
                Directory.CreateDirectory(Folder("Root"));
                const BindingFlags Instance = BindingFlags.NonPublic|BindingFlags.Instance;
                using(var form=(Form)Activator.CreateInstance(launcher,Instance,null,new object[]{true},null)){
                    launcher.GetMethod("Check",Instance).Invoke(form,null);
                    launcher.GetMethod("Install",Instance).Invoke(form,new object[]{false});
                    var liveGame=Call("Parse",File.ReadAllText("update.json"));
                    Call("Verify",installed,liveGame);
                    Check((bool)Call("HasNativeEditor",liveGame),"Missing editor");
                    Check((bool)Call("SupportsFormations",liveGame),"Missing mods");
                }
                Console.WriteLine("Live release metadata, full public install via launcher 0.19 and file hashes accepted");
                return 0;
            }
            Application.EnableVisualStyles();
            string root=Folder("Root"), game=Folder("Game"), stage=Folder("Stage");
            Check(!Directory.Exists(root),"Refuse to replace an existing player folder");
            string previous=File.ReadAllText("game/previous.json");
            string update=File.ReadAllText("game/channel/update.json");
            var old=Call("Parse",previous);
            var next=Call("Parse",update);
            Directory.CreateDirectory(root);
            string save=Path.Combine(Folder("UserData"),"saves","probe.rtz");
            Directory.CreateDirectory(Path.GetDirectoryName(save));
            File.WriteAllText(save,"preserve");
            string state=(string)launcher.GetField("State",Static).GetRawConstantValue();
            Call("Extract","baseline.zip",game,old);
            File.WriteAllText(Path.Combine(game,state),previous);
            Call("Verify",game,old);
            Call("BackupCurrent");
            Call("CopyDir",game,stage);
            string delta=Directory.GetFiles("game/channel","delta-*.zip")[0];
            Call("Extract",delta,stage,next);
            Call("Verify",stage,next);
            File.WriteAllText(Path.Combine(stage,state),update);
            Call("SwapStage");
            Call("Verify",game,next);
            Check((bool)Call("HasNativeEditor",next),"Missing editor");
            Check((bool)Call("SupportsFormations",next),"Missing mods");
            var exe=Path.Combine(game,"OpenTzar.exe");
            var info=new ProcessStartInfo(exe,"--ot-check-assets"){WorkingDirectory=game,UseShellExecute=false};
            if(args[1]=="new") {
                string[] choices={"auto","vulkan","opengl"};
                for(int i=0;i<choices.Length;i++){
                    Call("SetRenderer",info,next,i);
                    Check(info.EnvironmentVariables["OT_RENDERER"]==choices[i],"Renderer selection failed");
                }
                Call("SetGameModEnvironment",info,next,true,true);
                Check(info.EnvironmentVariables["OT_PF_MOD"]=="1" && info.EnvironmentVariables["OT_FORMATIONS"]=="1","Mods missing");
                Call("SetGameModEnvironment",info,next,false,false);
                Check(info.EnvironmentVariables["OT_PF_MOD"]=="0" && info.EnvironmentVariables["OT_FORMATIONS"]=="0","Mods not disabled");
            }
            using(var p=Process.Start(info)) {
                Check(p!=null&&p.WaitForExit(60000)&&p.ExitCode==0,"Installed game assets");
            }
            using(var f=(Form)Activator.CreateInstance(launcher,BindingFlags.NonPublic|BindingFlags.Instance,null,new object[]{true},null)){
                launcher.GetMethod("Restore",BindingFlags.NonPublic|BindingFlags.Instance).Invoke(f,null);
            }
            Call("Verify",game,old);
            Check(File.Exists(Path.Combine(game,"libEGL.dll"))&&File.Exists(Path.Combine(game,"libGLESv2.dll")),"Rollback lost public Legacy files");
            Check(File.ReadAllText(save)=="preserve","UserData changed");
            Console.WriteLine("Verified previous install, delta, editor, mods, asset check, restore and saved data for "+args[1]);
            Directory.Delete(root,true);
            return 0;
        }catch(Exception e){Console.Error.WriteLine(e);return 1;}
    }
}
