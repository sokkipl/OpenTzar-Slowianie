$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$OutputEncoding = New-Object Text.UTF8Encoding($false)
$server = Read-Host 'Serwer TLS (host:port, Enter = 127.0.0.1:18762)'
$opts = @()
if (!$server) {
    $server = '127.0.0.1:18762'
    $opts = @('-ca','cert.pem')
}
if ($server -notmatch '^[a-zA-Z0-9.-]+:[0-9]{1,5}$') { throw 'Bledny adres' }
Write-Host "TEST10 | $server | Uzywaj osobnego hasla testowego"
$act = Read-Host '1 Rejestracja   2 Gra   3 Powrot   4 TOP 100'
$a = @{Action=@{'1'='register';'2'='join';'3'='back';'4'='board'}[$act]}
if (!$a.Action) { throw 'Bledna opcja' }
$a.Nick = Read-Host 'Nick 3-16 znakow, litery A-Z, cyfry i _, zacznij litera'
if ($act -in '2','3') {
    $a.Size = [int](Read-Host 'Liczba graczy w druzynie (1-4)')
    if ($a.Size -lt 1 -or $a.Size -gt 4) { throw 'Zly rozmiar' }
    if ($act -eq '2') {
        $mode = Read-Host '1 Zwykly   2 Ranking   3 Zapros znajomych   4 Mam kod'
        $a.Mode = 'normal'
        switch ($mode) {
            '1' {}
            '2' {$a.Mode = 'ranked'}
            '3' {$a.Room = [guid]::NewGuid().ToString('N'); Write-Host "Przekaz znajomym kod $($a.Room)"}
            '4' {$a.Room = Read-Host 'Kod'}
            default {throw 'Bledny tryb'}
        }
        if ($a.Mode -eq 'normal') {$a.Team = [int](Read-Host '0 Auto   1 Druzyna A   2 Druzyna B')}
        $a.Civ = [int](Read-Host '0 Losowa   1 Europa   2 Arabia   3 Azja   4 Slowianie')
    }
    Add-Type -AssemblyName System.Windows.Forms
    $dialog = New-Object Windows.Forms.FolderBrowserDialog
    $dialog.Description = 'Wybierz folder gry Tzar zawierajacy Packs lub DATA'
    if ($dialog.ShowDialog() -ne 'OK') {exit}
    $opts += @('-source',$dialog.SelectedPath)
    Write-Host "W menu Multiplayer kliknij $($a.Size)v$($a.Size) Online."
}
$secret = Read-Host 'Haslo (min. 15 znakow)' -AsSecureString
try {
    $a.Password = [System.Net.NetworkCredential]::new('', $secret).Password
    $a | ConvertTo-Json -Compress | & .\server.exe -client $server @opts
} finally {
    $a.Remove('Password')
    $secret.Dispose()
}
