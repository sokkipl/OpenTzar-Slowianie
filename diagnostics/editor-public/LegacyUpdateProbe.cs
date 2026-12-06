using System;
using System.IO;
using System.Reflection;
using System.Windows.Forms;
using System.Diagnostics;
class LegacyUpdateProbe {
 [STAThread] static int Main(string[] args) {
  try {
   System.Net.ServicePointManager.SecurityProtocol=System.Net.SecurityProtocolType.Tls12;
   Application.EnableVisualStyles();
   if(args.Length==3&&args[0]=="--assert-version"){
    var binary=Assembly.LoadFrom(Path.GetFullPath(args[1])).GetType("StoneLauncher",true);
    var actual=(string)binary.GetField("LauncherVersion",BindingFlags.Static|BindingFlags.NonPublic).GetRawConstantValue();
    if(actual!=args[2])throw new IOException("Wrong executable version: "+actual+" != "+args[2]);
    Console.WriteLine("Verified embedded launcher version: "+actual);
    return 0;
   }
   if(args.Length==4&&args[0]=="--verify-release"){
    var runtime=Assembly.LoadFrom(Path.GetFullPath(args[1])).GetType("StoneLauncher",true);
    var stat=BindingFlags.Static|BindingFlags.NonPublic;
    var manifest=runtime.GetMethod("ParseLauncher",stat).Invoke(null,new object[]{File.ReadAllText(args[2])});
    var actual=(string)manifest.GetType().GetProperty("version").GetValue(manifest,null);
    if(actual!=args[3])throw new IOException("Unexpected verified channel version: "+actual);
    runtime.GetMethod("ConfirmPublishedRelease",stat).Invoke(null,new object[]{manifest});
    Console.WriteLine("Official 0.16 accepted official public manifest and confirmed GitHub metadata and digest for "+actual);
    return 0;
   }
   var source=Path.GetFullPath(args[0]); var root=Path.GetFullPath(args[1]);
   var flags=BindingFlags.Instance|BindingFlags.NonPublic|BindingFlags.Public;
   var type=Assembly.LoadFrom(source).GetType("StoneLauncher",true);
   using(var form=(Form)Activator.CreateInstance(type,flags,null,new object[]{true},null)){
    var handle=form.Handle;
    var pref=type.GetField("prefs",flags).GetValue(form);
    pref.GetType().GetProperty("launcherInstallRoot").SetValue(pref,root,null);
    type.GetMethod("DownloadLauncher",flags).Invoke(form,new object[]{"0.17"});
    // Re-run to cover an update already staged after an unrestarted download.
    type.GetMethod("DownloadLauncher",flags).Invoke(form,new object[]{"0.17"});
    var pending=(string)type.GetField("pendingLauncher",flags).GetValue(form);
    var expected=Path.Combine(root,"0.17","OpenTzarLauncher.exe");
    if(!String.Equals(expected,pending,StringComparison.OrdinalIgnoreCase)||!File.Exists(expected))
     throw new IOException("0.16 did not select installed 0.17");
    var file=FileVersionInfo.GetVersionInfo(expected);
    using(var p=Process.Start(new ProcessStartInfo(expected,"--selftest-launcher-update"){UseShellExecute=true,WorkingDirectory=Path.GetDirectoryName(expected)})){
     if(p==null||!p.WaitForExit(30000)||p.ExitCode!=0)
      throw new IOException("Installed launcher failed to start and pass self-test");
    }
   }
   Console.WriteLine("Official 0.16 downloaded and verified official 0.17 twice; 0.17 executed from the selected destination.");
   return 0;
  }catch(Exception e){Console.Error.WriteLine(e);return 1;}
 }
}
