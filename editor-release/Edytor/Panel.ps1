$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
[Windows.Forms.Application]::EnableVisualStyles()
[Console]::OutputEncoding=New-Object Text.UTF8Encoding($false)
$base=Join-Path $env:LOCALAPPDATA 'OpenTzar\Edytor'
[void][IO.Directory]::CreateDirectory($base)
$classes=Get-Content -Encoding UTF8 -Raw -LiteralPath (Join-Path $PSScriptRoot Klasy.json)|ConvertFrom-Json
$script:path=$null
$script:state=@{Kingdoms=@{};Objects=@{}}
function msg($text){[void][Windows.Forms.MessageBox]::Show([string]$text,'OpenTzar')}
function action($b,$handler){$b.Add_Click({try{& $handler}catch{msg $_.Exception.Message}}.GetNewClosure())}
function button($text,$x,$y,$w){$b=New-Object Windows.Forms.Button;$b.Text=$text;$b.SetBounds($x,$y,$w,32);$form.Controls.Add($b);return $b}
function combo($x,$y,$w){$c=New-Object Windows.Forms.ComboBox;$c.DropDownStyle='DropDownList';$c.SetBounds($x,$y,$w,28);$form.Controls.Add($c);return $c}
function pick($filter){$d=New-Object Windows.Forms.OpenFileDialog;$d.Filter=$filter;if($d.ShowDialog() -eq 'OK'){return $d.FileName}}
function callcore($arguments){$r=& (Join-Path $PSScriptRoot Wmp.exe) @arguments 2>&1;if($LASTEXITCODE -ne 0){throw ($r -join ' ')};return $r}
function statepath {return "$script:path.otedit.json"}
function persist {if($script:path){$target=statepath;$tmp="$target.$([guid]::NewGuid()).tmp";[IO.File]::WriteAllText($tmp,($script:state|ConvertTo-Json -Depth 6));if([IO.File]::Exists($target)){[IO.File]::Replace($tmp,$target,"$tmp.bak");[IO.File]::Delete("$tmp.bak")}else{[IO.File]::Move($tmp,$target)}}}
function loadmap($path){
 $new=callcore @('inspect',$path,(Join-Path $PSScriptRoot Mods)) | ConvertFrom-Json
 if(@($new.Kingdoms|Where-Object Civ -gt 3).Count){throw 'Otwórz mapę roboczą projektu. Mapa z nacją moda jest eksportem do gry.'}
 $state=@{Kingdoms=@{};Objects=@{}};if(Test-Path -LiteralPath "$path.otedit.json"){$old=Get-Content -Raw -Encoding UTF8 -LiteralPath "$path.otedit.json"|ConvertFrom-Json;foreach($field in 'Kingdoms','Objects'){foreach($v in $old.$field.PSObject.Properties){$state[$field][$v.Name]=[int]$v.Value}}}
 $keys=@{};foreach($item in $new.Objects){$keys[$item.Key]=$true}
 $missing=@($state.Objects.Keys|Where-Object {!$keys.ContainsKey($_)})
 if($missing.Count){$answer=[Windows.Forms.MessageBox]::Show("Po zapisie w TzarEdit obiekty z przypisaniem zmieniły pozycję lub zniknęły. Liczba przypisań do usunięcia: $($missing.Count). Usunąć je i wczytać mapę?",'Zmiany na mapie','YesNo');if($answer -ne 'Yes'){return};foreach($k in $missing){$state.Objects.Remove($k)}}
 $script:path=$path;$script:view=$new;$script:state=$state;$form.Text="OpenTzar – $path";$king.Items.Clear();foreach($k in $new.Kingdoms){[void]$king.Items.Add("Gracz $($k.Id)  $($k.Name)")};$king.SelectedIndex=0;if($missing.Count){persist}
}
function refreshplayer {if($king.SelectedIndex -lt 0){return};$key=[string]($king.SelectedIndex+1);$civ.Items.Clear();[void]$civ.Items.Add('Nacja z TzarEdit');$idx=0;foreach($m in $script:view.Mods){$n=$civ.Items.Add($m.Name);if($script:state.Kingdoms[$key] -eq $m.Id){$idx=$n}};$civ.SelectedIndex=$idx
 $list.Items.Clear();$units.Items.Clear();if($idx -gt 0){$mod=$script:view.Mods[$idx-1];foreach($p in $mod.Extra.PSObject.Properties){[void]$units.Items.Add($p.Name)};if($units.Items.Count){$units.SelectedIndex=0}}
 $list.BeginUpdate();try{foreach($o in $script:view.Objects){if($o.Owner -ne [int]$key){continue};$it=New-Object Windows.Forms.ListViewItem([string]$o.Id);$it.Tag=$o;foreach($s in @("$($o.X), $($o.Y)",[string]$classes[$o.Class])){[void]$it.SubItems.Add($s)};$label='';if($idx -gt 0){$v=$script:state.Objects[$o.Key];if(!$v -and ($o.Civ -eq $script:view.Kingdoms[$king.SelectedIndex].Civ -or $o.Civ -eq 0)){$auto=$mod.Map.PSObject.Properties[[string]$o.Class];if($auto){$v=$auto.Value}};if($v){$label=($mod.Extra.PSObject.Properties|Where-Object Value -eq $v|Select-Object -First 1).Name}};[void]$it.SubItems.Add([string]$label);[void]$list.Items.Add($it)}}finally{$list.EndUpdate()}
}
$form=New-Object Windows.Forms.Form;$form.Text='OpenTzar – edytor map i modów';$form.ClientSize=New-Object Drawing.Size(772,508);$form.FormBorderStyle='FixedDialog';$form.MaximizeBox=$false;$form.StartPosition='CenterScreen'
$newBtn=button 'Nowy projekt z WMP' 10 10 165;$openBtn=button 'Otwórz projekt' 180 10 140;$native=button 'Uruchom TzarEdit' 325 10 150;$reload=button 'Wczytaj zapis edytora' 480 10 173
$king=combo 10 58 220;$civ=combo 238 58 220;$apply=button 'Ustaw nację gracza' 468 54 180
$list=New-Object Windows.Forms.ListView;$list.View='Details';$list.FullRowSelect=$true;$list.HideSelection=$false;$list.MultiSelect=$false;$list.SetBounds(10,100,750,302);foreach($column in @('ID','Pozycja','Klasa Tzara','Jednostka moda')){[void]$list.Columns.Add($column,175)};$form.Controls.Add($list)
$units=combo 10 417 220;$assign=button 'Przypisz do obiektu' 238 412 175;$reset=button 'Przywróć domyślną' 420 412 175;$save=button 'Eksportuj WMP do gry' 10 460 220
$civ.Add_SelectionChangeCommitted({$units.Items.Clear()})
$king.Add_SelectedIndexChanged({if($king.SelectedIndex -ge 0){refreshplayer}})
action $newBtn {$p=pick 'Mapa Tzara (*.wmp)|*.wmp';if($p){$dir=Join-Path $base ([guid]::NewGuid().ToString());[void][IO.Directory]::CreateDirectory($dir);$dest=Join-Path $dir ([IO.Path]::GetFileName($p));[IO.File]::Copy($p,$dest);loadmap $dest;persist;msg "Mapa robocza projektu znajduje się tutaj. Otworzysz ją przyciskiem Uruchom TzarEdit.`n$dest"}}
action $openBtn {$d=New-Object Windows.Forms.OpenFileDialog;$d.InitialDirectory=$base;$d.Filter='Projekt (*.otedit.json)|*.otedit.json';if($d.ShowDialog() -eq 'OK'){loadmap ($d.FileName -replace '\.otedit\.json$','')}}
action $reload {if($script:path){loadmap $script:path}}
action $native {if(!$script:path){throw 'Najpierw utwórz lub otwórz projekt.'};$cfg=Join-Path $base editor.txt;$exe=$null;if(Test-Path $cfg){$exe=[IO.File]::ReadAllText($cfg)};if(!$exe -or !(Test-Path -LiteralPath $exe)){foreach($root in @($env:ProgramFiles,${env:ProgramFiles(x86)},'C:\GOG Games')){if(!$root){continue};foreach($sub in 'GOG Galaxy\Games\Tzar\TzarEdit.exe','Tzar\TzarEdit.exe'){$candidate=Join-Path $root $sub;if(Test-Path $candidate){$exe=$candidate;break}}};if(!$exe -or !(Test-Path -LiteralPath $exe)){$exe=pick 'TzarEdit.exe|TzarEdit.exe'};if(!$exe){return};[IO.File]::WriteAllText($cfg,$exe)};[Windows.Forms.Clipboard]::SetText($script:path);Start-Process -FilePath $exe -WorkingDirectory ([IO.Path]::GetDirectoryName($exe)) -ArgumentList ('"'+$script:path+'"')}
action $apply {if(!$script:path){return};$key=[string]($king.SelectedIndex+1);$old=$script:state.Kingdoms[$key];$id=0;if($civ.SelectedIndex -gt 0){$id=$script:view.Mods[$civ.SelectedIndex-1].Id};if([int]$old -ne $id){foreach($k in @($script:state.Objects.Keys)){if($k.StartsWith("$key/")){$script:state.Objects.Remove($k)}}};if($id){$script:state.Kingdoms[$key]=$id}else{$script:state.Kingdoms.Remove($key)};persist;refreshplayer}
action $assign {if(!$list.SelectedItems.Count -or !$units.SelectedItem){return};$o=$list.SelectedItems[0].Tag;if($o.Class -gt 38 -and $o.Class -notin 110,112,119){throw 'Wybierz jednostkę lub zwierzę jako obiekt zastępczy.'};$mod=$script:view.Mods|Where-Object Id -eq $script:state.Kingdoms[[string]$o.Owner];$script:state.Objects[$o.Key]=[int]$mod.Extra.PSObject.Properties[[string]$units.SelectedItem].Value;persist;refreshplayer}
action $reset {if($list.SelectedItems.Count){$script:state.Objects.Remove($list.SelectedItems[0].Tag.Key);persist;refreshplayer}}
action $save {if(!$script:path){return};$d=New-Object Windows.Forms.SaveFileDialog;$d.Filter='Mapa do OpenTzar (*.wmp)|*.wmp';$d.FileName=([IO.Path]::GetFileNameWithoutExtension($script:path)+'_OpenTzar.wmp');if($d.ShowDialog() -eq 'OK'){if(Test-Path -LiteralPath $d.FileName){throw 'Wybierz nową nazwę dla eksportu.'};persist;callcore @('export',$script:path,(Join-Path $PSScriptRoot Mods),(statepath),$d.FileName);msg "Zapisano mapę do gry.`n$($d.FileName)"}}
[void]$form.ShowDialog()
