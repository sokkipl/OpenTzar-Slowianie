using System;
using System.Windows.Forms;
class Pair35 {
 [STAThread] public static int Main(string[] args){
  if(args.Length==1&&args[0]=="--selftest-skirmish-assignment")return StoneLauncher.TestSkirmishAssignment31();
  if(args.Length==1&&args[0]=="--selftest-remember-dpapi")return StoneLauncher.TestRememberDPAPI31();
  if(args.Length==1&&args[0]=="--selftest-shared-solo")return StoneLauncher.SelfTestSolo31();
  if(Array.IndexOf(args,"--seat")>=0){
   if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")return 1;
   StoneLauncher.Main(args);return 0;
  }
  return PublicBeta.Run(args);
 }
}
