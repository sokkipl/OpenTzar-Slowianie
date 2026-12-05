param(
    [string]$OnLog = (Join-Path $PSScriptRoot 'PATHFINDING_PERF_ON.log'),
    [string]$OffLog = (Join-Path $PSScriptRoot 'PATHFINDING_PERF_OFF.log')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Read-Orders([string]$Log, [string]$Mode) {
    if (-not (Test-Path -LiteralPath $Log -PathType Leaf)) {
        throw "Brak pliku: $Log"
    }
    $rows = @(Import-Csv -LiteralPath $Log)
    if ($rows.Count -eq 0) {
        Write-Warning "Log $Mode nie zawiera zadnego rozkazu ruchu."
        return
    }
    $required = @('event','mode','order','units','elapsed_ms','order_us',
        'assign_count','assign_sum_us','assign_max_us',
        'route_count','route_sum_us','route_max_us','frame_count',
        'frame_avg_us','frame_max_us','frame_over_33','frame_over_50','frame_coverage_ms')
    foreach ($field in $required) {
        if ($field -notin $rows[0].PSObject.Properties.Name) {
            throw "Log $Mode ma inny format: brakuje kolumny $field."
        }
    }
    if (@($rows | Where-Object { $_.mode -ne $Mode }).Count -ne 0) {
        throw "Log $Mode nie odpowiada wlasciwemu trybowi."
    }
    foreach ($group in ($rows | Group-Object -Property order)) {
        $series = @($group.Group)
        if (@($series | Where-Object { $_.event -eq 'ORDER' }).Count -gt 0) {
            $series[$series.Count - 1]
        }
    }
}

function Ms([double]$Us) {
    return ('{0:F2}' -f ($Us / 1000.0))
}

function SignedMs([double]$Us) {
    return ('{0:+0.00;-0.00;0.00}' -f ($Us / 1000.0))
}

function Compare-Order($Off, $On) {
    Write-Host ('  OFF #{0} / ON #{1}' -f $Off.order, $On.order)
    Write-Host ('    Przyjecie rozkazu: {0} -> {1} ms (ON minus OFF: {2} ms)' -f
        (Ms $Off.order_us), (Ms $On.order_us), (SignedMs ([double]$On.order_us - [double]$Off.order_us)))
    Write-Host ('    Przydzial: {0} -> {1} wywolan; lacznie {2} -> {3} ms; najdluzej {4} -> {5} ms' -f
        $Off.assign_count, $On.assign_count, (Ms $Off.assign_sum_us), (Ms $On.assign_sum_us),
        (Ms $Off.assign_max_us), (Ms $On.assign_max_us))
    Write-Host ('    Szukanie tras: {0} -> {1} wywolan; lacznie {2} -> {3} ms; najdluzej {4} -> {5} ms' -f
        $Off.route_count, $On.route_count, (Ms $Off.route_sum_us), (Ms $On.route_sum_us),
        (Ms $Off.route_max_us), (Ms $On.route_max_us))
    Write-Host ('    Okno obserwacji: OFF {0:F1} s / ON {1:F1} s' -f
        ([double]$Off.elapsed_ms / 1000), ([double]$On.elapsed_ms / 1000))
    if ([double]$Off.frame_count -eq 0 -or [double]$On.frame_count -eq 0) {
        Write-Warning 'Brak pomiaru odstepu klatek przynajmniej w jednym trybie.'
        return
    }
    Write-Host ('    Odstep klatek: srednio {0} -> {1} ms (roznica: {2} ms), maks. {3} -> {4} ms' -f
        (Ms $Off.frame_avg_us), (Ms $On.frame_avg_us), (SignedMs ([double]$On.frame_avg_us - [double]$Off.frame_avg_us)),
        (Ms $Off.frame_max_us), (Ms $On.frame_max_us))
    Write-Host ('    Klatki >33 ms: {0}/{1} -> {2}/{3}; >50 ms: {4} -> {5}' -f
        $Off.frame_over_33, $Off.frame_count, $On.frame_over_33, $On.frame_count, $Off.frame_over_50, $On.frame_over_50)
    if ([math]::Abs([double]$Off.frame_coverage_ms - [double]$On.frame_coverage_ms) -gt 2000) {
        Write-Warning 'Okna pomiaru klatek roznia sie o ponad 2 s. Nie porownuj bezposrednio sum i liczby wolnych klatek.'
    }
}

$on = @(Read-Orders $OnLog 'ON')
$off = @(Read-Orders $OffLog 'OFF')
$matched = 0
Write-Host 'OpenTzar: porownanie modulu pathfinding OFF -> ON'
Write-Host 'Parowane sa kolejne rozkazy o tej samej liczbie zaznaczonych jednostek.'
Write-Host 'Czas rozkazu obejmuje przydzial: nie dodawaj tych czasow. Odstep klatek to czas miedzy aktualizacjami gry.'
Write-Host 'Miarodajny test: ta sama mapa, punkt, grupa, kamera, predkosc gry i okno pomiaru.'
$sizes = @(($off + $on) | ForEach-Object { [int]$_.units } | Sort-Object -Unique)
foreach ($size in $sizes) {
    $left = @($off | Where-Object { [int]$_.units -eq $size } | Sort-Object { [long]$_.order })
    $right = @($on | Where-Object { [int]$_.units -eq $size } | Sort-Object { [long]$_.order })
    $pairs = [math]::Min($left.Count, $right.Count)
    Write-Host ('{0} jednostek: {1} rozkazow OFF, {2} ON, pary: {3}' -f $size, $left.Count, $right.Count, $pairs)
    if ($left.Count -ne $right.Count) {
        Write-Warning "Czesc rozkazow dla $size jednostek nie ma pary."
    }
    for ($i = 0; $i -lt $pairs; $i++) {
        Compare-Order $left[$i] $right[$i]
        $matched += 1
    }
}
if ($matched -eq 0) {
    Write-Warning 'Brak dopasowanych rozkazow. Powtorz identyczny rozkaz w obu trybach.'
}
