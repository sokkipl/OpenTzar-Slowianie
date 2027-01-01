using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
static class NativeDirect {
 const int MaxResponse=220000000;
 static readonly UTF8Encoding Utf=new UTF8Encoding(false,true);
 [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory|DllImportSearchPath.System32)]
 [DllImport("opentzar_direct_transport.dll",CallingConvention=CallingConvention.Cdecl)]
 static extern int otnet_probe();
 [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory|DllImportSearchPath.System32)]
 [DllImport("opentzar_direct_transport.dll",CallingConvention=CallingConvention.Cdecl)]
 static extern int otnet_query([In] byte[] input,UIntPtr inputLength,[In] byte[] proof,UIntPtr proofLength,out IntPtr output,out UIntPtr outputLength);
 [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory|DllImportSearchPath.System32)]
 [DllImport("opentzar_direct_transport.dll",CallingConvention=CallingConvention.Cdecl)]
 static extern void otnet_free(IntPtr output,UIntPtr outputLength);
 static IOException Error(int code){return new IOException(code==1?"Nieprawidłowe dane żądania.":"Nie udało się potwierdzić połączenia TLS z serwerem OpenTzar ("+code+").");}
 internal static void Probe(){int result=otnet_probe();if(result!=0)throw Error(result);}
 internal static string Query(string request,byte[] proof) {
  byte[] input=Utf.GetBytes(request);proof=proof??new byte[0];
  IntPtr output=IntPtr.Zero;UIntPtr n=UIntPtr.Zero;
  try {
   int result=otnet_query(input,new UIntPtr((uint)input.Length),proof,new UIntPtr((uint)proof.Length),out output,out n);
   if(result!=0)throw Error(result);
   ulong size=n.ToUInt64();
   if(output==IntPtr.Zero||size==0||size>MaxResponse)throw new IOException("Nieprawidłowa odpowiedź serwera.");
   byte[] response=new byte[(int)size];Marshal.Copy(output,response,0,response.Length);return Utf.GetString(response);
  } finally {if(output!=IntPtr.Zero)otnet_free(output,n);}
 }
}
