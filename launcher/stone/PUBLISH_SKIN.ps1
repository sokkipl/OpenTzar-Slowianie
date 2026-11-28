$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$repo='sokkipl/OpenTzar-Slowianie'
if (!(Get-Command gh -ErrorAction SilentlyContinue)) { throw 'Zainstaluj GitHub CLI (gh), zaloguj sie na konto wlasciciela repozytorium i uruchom skrypt ponownie.' }
gh auth status
if ($LASTEXITCODE -ne 0) { throw 'Najpierw zaloguj sie: gh auth login' }
function Api([string]$endpoint,[string]$method='GET',$data=$null) {
  if ($null -eq $data) { $s=gh api $endpoint -X $method }
  else {
    $tmp=[IO.Path]::GetTempFileName()
    try {
      [IO.File]::WriteAllText($tmp,($data|ConvertTo-Json -Depth 10 -Compress),[Text.UTF8Encoding]::new($false))
      $s=gh api $endpoint -X $method --input $tmp
    } finally { Remove-Item $tmp -ErrorAction SilentlyContinue }
  }
  if ($LASTEXITCODE -ne 0) { throw "GitHub API error: $endpoint" }
  return ($s|ConvertFrom-Json)
}
$names=@('play.png','update.png','mods.png','settings.png','about.png')
foreach($n in $names){if(!(Test-Path "skin/$n")){throw "Brak skin/$n"}}
$head=(Api "repos/$repo/git/ref/heads/main").object.sha
$base=(Api "repos/$repo/git/commits/$head").tree.sha
$expected=(gh api "repos/$repo/contents/launcher/stone/skin-sha256.json" --jq .content)
if ($LASTEXITCODE -ne 0) { throw 'Nie mozna pobrac wzorcowych sum kontrolnych.' }
$hashes=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String(($expected -join ''))) | ConvertFrom-Json
$entries=@()
foreach ($n in $names) {
  $path=(Resolve-Path "skin/$n").Path
  if ((Get-FileHash $path -Algorithm SHA256).Hash.ToLower() -ne $hashes.$n) { throw "Grafika niezgodna: $n" }
  $blob=Api "repos/$repo/git/blobs" 'POST' @{encoding='base64';content=[Convert]::ToBase64String([IO.File]::ReadAllBytes($path))}
  $entries+=@{path="launcher/stone/skin/$n";mode='100644';type='blob';sha=$blob.sha}
}
$tree=Api "repos/$repo/git/trees" 'POST' @{base_tree=$base;tree=$entries}
$commit=Api "repos/$repo/git/commits" 'POST' @{message='Add exact approved OpenTzar launcher artwork';tree=$tree.sha;parents=@($head)}
$now=(Api "repos/$repo/git/ref/heads/main").object.sha
if ($now -ne $head) { throw 'Repozytorium zmienilo sie w czasie operacji. Uruchom skrypt ponownie.' }
Api "repos/$repo/git/refs/heads/main" 'PATCH' @{sha=$commit.sha;force=$false} | Out-Null
Write-Host 'Grafiki przeslane bez zmian. GitHub Actions zbuduje kompletna paczke preview.'
