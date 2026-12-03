# Run only on a trusted Windows signing workstation, never on an untrusted
# public-repository self-hosted runner. This script does NOT publish anything.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$CandidateZip,
    [Parameter(Mandatory=$true)][string]$Version,
    [Parameter(Mandatory=$true)][string]$CertificateThumbprint,
    [Parameter(Mandatory=$true)][string]$OutputDirectory
)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security
Add-Type -AssemblyName System.IO.Compression.FileSystem
$v=[version]$Version
if ($v.ToString() -cne $Version -or $Version -notmatch '^[0-9]+\.[0-9]+(\.[0-9]+)?$') { throw 'Invalid version' }
$status=Get-MpComputerStatus
if (-not $status.AntivirusEnabled -or -not $status.RealTimeProtectionEnabled) { throw 'Microsoft Defender is not active. Stop.' }
Update-MpSignature
$thumb=$CertificateThumbprint.Replace(' ','').ToUpperInvariant()
if ($thumb -notmatch '^[A-F0-9]{40}$') { throw 'Invalid signing certificate thumbprint' }
$cert=Get-Item ("Cert:\CurrentUser\My\"+$thumb)
if (-not $cert.HasPrivateKey) { throw 'Signing certificate has no private key' }
$files=@('OpenTzarLauncher.exe','skin/play.png','skin/update.png','skin/settings.png','skin/about.png')
$src=(Resolve-Path -LiteralPath $CandidateZip).Path
$out=[IO.Path]::GetFullPath($OutputDirectory)
if (Test-Path -LiteralPath $out) { throw 'Use a new empty output directory' }
$stage=Join-Path ([IO.Path]::GetTempPath()) ('OpenTzarSigning-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null
$finished=$false
try {
    $started=Get-Date
    Start-MpScan -ScanType CustomScan -ScanPath $src
    if (-not (Test-Path -LiteralPath $src)) { throw 'Candidate blocked by Defender' }
    $archive=[IO.Compression.ZipFile]::OpenRead($src)
    try {
        $seen=@{}
        $total=0L
        foreach($entry in $archive.Entries) {
            if ([string]::IsNullOrEmpty($entry.Name)) { continue }
            $name=$entry.FullName.Replace('\','/')
            if ($files -cnotcontains $name -or $seen.ContainsKey($name) -or $entry.Length -gt 67108864) { throw "Unexpected archive entry: $name" }
            $total+=$entry.Length
            if ($total -gt 67108864) { throw 'Oversized archive' }
            $seen[$name]=$true
            $dst=Join-Path $stage $name
            New-Item -ItemType Directory -Force -Path (Split-Path -Parent $dst) | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$dst,$false)
        }
        if ($seen.Count -ne $files.Count) { throw 'Incomplete candidate' }
    } finally { $archive.Dispose() }
    Start-MpScan -ScanType CustomScan -ScanPath $stage
    $exe=Join-Path $stage 'OpenTzarLauncher.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw 'Candidate executable was blocked' }
    $signed=Set-AuthenticodeSignature -FilePath $exe -Certificate $cert -HashAlgorithm SHA256
    if ($signed.Status -ne 'Valid' -or $signed.SignerCertificate.Thumbprint -ne $thumb) { throw "Authenticode signing failed: $($signed.StatusMessage)" }
    New-Item -ItemType Directory -Path $out | Out-Null
    $zip=Join-Path $out "OpenTzar_Launcher_$Version.zip"
    Compress-Archive -Path "$stage\*" -DestinationPath $zip -CompressionLevel Optimal
    $hashes=[ordered]@{}
    foreach($name in $files){$hashes[$name]=(Get-FileHash -LiteralPath (Join-Path $stage $name) -Algorithm SHA256).Hash.ToLowerInvariant()}
    $manifest=[ordered]@{version=$Version;url="https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/launcher-v$Version/OpenTzar_Launcher_$Version.zip";sha256=(Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant();files=$hashes}
    $json=Join-Path $out 'launcher.json'
    [IO.File]::WriteAllText($json,($manifest | ConvertTo-Json -Depth 5),(New-Object System.Text.UTF8Encoding($false)))
    $content=[System.Security.Cryptography.Pkcs.ContentInfo]::new([IO.File]::ReadAllBytes($json))
    $cms=[System.Security.Cryptography.Pkcs.SignedCms]::new($content,$true)
    $signer=[System.Security.Cryptography.Pkcs.CmsSigner]::new($cert)
    $signer.DigestAlgorithm=[System.Security.Cryptography.Oid]::new('2.16.840.1.101.3.4.2.1')
    $cms.ComputeSignature($signer)
    [IO.File]::WriteAllBytes((Join-Path $out 'launcher.json.p7s'),$cms.Encode())
    $cms.CheckSignature($true)
    Start-MpScan -ScanType CustomScan -ScanPath $stage
    Start-MpScan -ScanType CustomScan -ScanPath $out
    $detections=@(Get-MpThreatDetection | Where-Object {$_.InitialDetectionTime -ge $started})
    if ($detections.Count -gt 0) { throw 'Defender reported a new detection during review. Stop and investigate.' }
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.sha256) { throw 'Package changed during review' }
    if ((Get-AuthenticodeSignature -LiteralPath $exe).Status -ne 'Valid') { throw 'Executable trust changed' }
    $finished=$true
    Write-Host "Prepared signed package for independent Microsoft analysis: $zip"
    Write-Host "SHA256: $($manifest.sha256)"
    Write-Host 'Do not publish before reviewing this exact signed package.'
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    if (-not $finished -and (Test-Path -LiteralPath $out)) { Write-Warning 'Output is NOT approved. Do not publish it.' }
}
