$ErrorActionPreference='Stop'
python Online30/patch.py stable/diagnostics/editor-public/StoneLauncher018.cs
if($LASTEXITCODE){throw '0.18 patch'}
nuget install Microsoft.Web.WebView2 -Version 1.0.2903.40 -OutputDirectory deps -Source https://api.nuget.org/v3/index.json -NonInteractive -ExcludeVersion
if($LASTEXITCODE){throw 'WebView2'}
$lib='deps/Microsoft.Web.WebView2/lib/net462'
New-Item -ItemType Directory -Force package/ui | Out-Null
Copy-Item "$lib/Microsoft.Web.WebView2.Core.dll","$lib/Microsoft.Web.WebView2.WinForms.dll","deps/Microsoft.Web.WebView2/runtimes/win-x64/native/WebView2Loader.dll" package/
Copy-Item launcher/stone/skin package/ -Recurse
Copy-Item launcher/stone/skin/play.png package/ui/skin.png
Copy-Item launcher/stone/neutral-stone.jpg package/ui/stone.jpg
Copy-Item Online30/index.html,Online30/style.css,Online30/v6.js,Online30/portal.js package/ui/
Copy-Item Online30/README.md package/
Copy-Item deps/Microsoft.Web.WebView2/LICENSE* package/
$csc="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $csc /resource:launcher\stone\neutral-stone.jpg,neutral.stone /resource:launcher\stone\launcher09-art.jpg,launcher.footer /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /out:package\OpenTzar-TEST30.exe /reference:System.dll /reference:System.Core.dll /reference:System.Drawing.dll /reference:System.Windows.Forms.dll /reference:System.Web.Extensions.dll /reference:System.IO.Compression.dll /reference:System.IO.Compression.FileSystem.dll /reference:System.Security.dll /reference:package\Microsoft.Web.WebView2.Core.dll /reference:package\Microsoft.Web.WebView2.WinForms.dll Stone30.cs Online30\Portal.cs
if($LASTEXITCODE){throw 'Launcher compile failed'}
Push-Location Online03
go build -trimpath -o ../package/server.exe .
if($LASTEXITCODE){throw 'Server build failed'}
Pop-Location
