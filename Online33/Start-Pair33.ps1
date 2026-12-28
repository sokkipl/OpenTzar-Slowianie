# Run from a locally built TEST33 package. Both windows use this computer only.
[CmdletBinding()]
param([Parameter(Mandatory,ParameterSetName="Play")][string]$Tzar,[Parameter(Mandatory,ParameterSetName="Lobby")][switch]$LobbyOnly,[string]$Package=(Join-Path $PSScriptRoot '..\package'))
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath $Package).Path
if(!$LobbyOnly){
$src=(Resolve-Path -LiteralPath $Tzar).Path
foreach($file in 'Tzar.exe','data.wdt','images.wdt','terrains.wdt','local.wdt'){
 if(!(Test-Path -LiteralPath (Join-Path $src $file) -PathType Leaf)){throw "Brak $file w katalogu gry"}
}
}
$required=@('OpenTzar-TEST33.exe','server.exe','ui\portal.js')
if(!$LobbyOnly){$required+=@('verify13.exe','retzar.exe')}
foreach($file in $required){
 if(!(Test-Path -LiteralPath (Join-Path $root $file) -PathType Leaf)){throw "Brak $file w paczce TEST33"}
}
$dir=Join-Path $env:LOCALAPPDATA ('OpenTzar\Pair33\'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $dir -Force | Out-Null
function Start-TzarSeat([string]$name,[string]$arg,[string]$seat){
 $cfg=New-Object Diagnostics.ProcessStartInfo
 $cfg.FileName=Join-Path $root $name
 $cfg.WorkingDirectory=$dir
 if($seat -ne '0'){
  $seatDir=Join-Path $dir $seat
  New-Item -ItemType Directory -Path $seatDir | Out-Null
  $cfg.WorkingDirectory=$seatDir
 }
 $cfg.UseShellExecute=$false
 $cfg.Arguments=$arg
 if(!$LobbyOnly){$cfg.EnvironmentVariables['OT13_SOURCE']=$src}
 $cfg.EnvironmentVariables['OT11_HOST']='127.0.0.1:18762'
 $cfg.EnvironmentVariables['OT11_CA']=Join-Path $dir 'cert.pem'
 $cfg.EnvironmentVariables['OT33_PAIR']='1'
 $cfg.EnvironmentVariables['OT33_SEAT']=$seat
 return [Diagnostics.Process]::Start($cfg)
}
$service=Start-TzarSeat 'server.exe' '-local10' '0'
try {
 for($i=0;$i -lt 100 -and !(Test-Path (Join-Path $dir 'cert.pem'));$i++){Start-Sleep -Milliseconds 100}
 Start-Sleep -Milliseconds 500
 if($service.HasExited -or !(Test-Path (Join-Path $dir 'cert.pem'))){throw 'Serwer niedostepny. Sprawdz port 18762.'}
 if($LobbyOnly){
  $a=Start-TzarSeat 'OpenTzar-TEST33.exe' '--smoke30' '1'
  Start-Sleep 3
  $b=Start-TzarSeat 'OpenTzar-TEST33.exe' '--smoke30' '2'
  foreach($app in @($a,$b)){if(!$app.WaitForExit(90000)){$app.Kill()}}
  foreach($seat in '1','2'){
   $path=Join-Path $dir $seat
   if(Test-Path (Join-Path $path 'FAIL30.txt')){throw (Get-Content (Join-Path $path 'FAIL30.txt') -Raw)}
   if(!(Test-Path (Join-Path $path 'PASS30.txt'))){throw "Missing result from $seat"}
  }
  Write-Host 'PAIR33 PASS: 2 sessions, one room, Polish messages both ways'
  return
 }
 Write-Host 'W obu oknach wskaz folder Tzara. Uzyj dwoch roznych kont .test. Utworz pokoj 1v1, dolacz i potwierdz gotowosc.'
 $a=Start-TzarSeat 'OpenTzar-TEST33.exe' '' '1'
 $b=Start-TzarSeat 'OpenTzar-TEST33.exe' '' '2'
 $a.WaitForExit()
 $b.WaitForExit()
} finally {
 if(!$service.HasExited){$service.Kill();$service.WaitForExit()}
 Write-Host "Lokalny katalog tej sesji: $dir"
}
