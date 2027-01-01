using System;
using System.Windows.Forms;
class Pair35 {
 [STAThread] public static int Main(string[] args){
  if(Array.IndexOf(args,"--seat")>=0){
   if(Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")!="1")return 1;
   StoneLauncher.Main(args);return 0;
  }
  return PublicBeta.Run(args);
 }
}
