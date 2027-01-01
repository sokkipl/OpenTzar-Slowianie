$ErrorActionPreference='Stop'
$base=Join-Path $env:LOCALAPPDATA 'OpenTzar\MultiRC1BetaSetup'
$state=Get-Content -LiteralPath (Join-Path $base 'ready.json') -Raw | ConvertFrom-Json
$cert=Join-Path $state.run 'cert.pem'
if(!(Test-Path -LiteralPath $cert -PathType Leaf)){throw 'Brak publicznego certyfikatu z instalacji.'}
Copy-Item -LiteralPath $cert -Destination (Join-Path $PSScriptRoot 'cert.pem') -Force
Write-Host 'cert.pem zapisany w tym folderze. To publiczny certyfikat, mozna go przekazac testerowi. Nie wysylaj smoke-accounts.json ani oba konta.'
