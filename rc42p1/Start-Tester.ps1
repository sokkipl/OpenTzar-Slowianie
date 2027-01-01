$ErrorActionPreference='Stop'
$cert=Join-Path $PSScriptRoot 'cert.pem'
if(!(Test-Path -LiteralPath $cert -PathType Leaf)){throw 'Brak cert.pem. Popros gospodarza o publiczny certyfikat serwera.'}
$pem=Get-Content -LiteralPath $cert -Raw
if($pem -notmatch '-----BEGIN CERTIFICATE-----([\s\S]+?)-----END CERTIFICATE-----'){throw 'Niepoprawny certyfikat.'}
$der=[Convert]::FromBase64String(($Matches[1] -replace '\s',''))
$sha=[System.Security.Cryptography.SHA256]::Create()
try{$fingerprint=([BitConverter]::ToString($sha.ComputeHash($der))).Replace('-','').ToLowerInvariant()}finally{$sha.Dispose()}
# Public TLS certificate fingerprint captured directly after VPS install.
if($fingerprint -cne 'b5c168d22ac428ff15c743b963511242d7872935a66f9b61945e27b2337bf800'){throw 'Certyfikat nie jest zgodny z serwerem OpenTzar.'}
Add-Type -AssemblyName System.Windows.Forms
$box=New-Object System.Windows.Forms.OpenFileDialog
$box.Title='Wskaz plik Tzar.exe z oryginalnej gry'
$box.Filter='Oryginalny Tzar|Tzar.exe'
$box.CheckFileExists=$true
if($box.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK){exit 0}
$logs=Join-Path $env:LOCALAPPDATA 'OpenTzar\MultiRC1BetaTester\logs'
New-Item -ItemType Directory -Force -Path $logs | Out-Null
$env:OT13_SOURCE=Split-Path -Parent $box.FileName
$env:OT11_HOST='89.25.136.208:18762'
$env:OT11_CA=$cert
$env:OT_MULTI_PROFILE='255'
$env:OT33_SEAT='4'
$env:OT35_RUN=$logs
Remove-Item Env:OT33_PAIR -ErrorAction SilentlyContinue
Set-Location -LiteralPath $PSScriptRoot
& (Join-Path $PSScriptRoot 'OpenTzar-FINAL-RC1.exe') --seat
if($LASTEXITCODE){exit $LASTEXITCODE}
