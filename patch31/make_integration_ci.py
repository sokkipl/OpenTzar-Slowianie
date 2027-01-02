from pathlib import Path
import sys
aid=sys.argv[1] if len(sys.argv)>1 else 'ENGINE_ARTIFACT_ID'
digest=sys.argv[2] if len(sys.argv)>2 else 'ENGINE_ARTIFACT_SHA'
q=Path('patch31/union30-final.yml').read_text()
q=q.replace('name: QA unified launcher 0.30 and exact RC2.3 client','name: QA 0.31 shared game, fullscreen and social portal (no publication)').replace('review/unified-030-qa','review/unified-031-integration-qa').replace("paths: ['union30/**', '.github/workflows/unified-030-qa.yml']","paths: ['patch31/**', '.github/workflows/unified-031-integration-qa.yml']").replace('timeout-minutes: 35','timeout-minutes: 45')
q=q.replace('18479194378','18483386813').replace('python union30/repack.py','python patch31/repack31.py').replace('RC2.3 MSI and copy exact installed payload','0.30 MSI and copy exact installed payload').replace('RC2.3 artifact identity failed','0.30 artifact identity failed')
a=q.index('      - name: Compile only the managed');b=q.index('      - name: Audit production MSI source',a)
q=q[:a]+f'''      - name: Integrate exactly the reviewed new engine, launcher and portal
        shell: pwsh
        env:
          GH_TOKEN: ${{{{ github.token }}}}
        run: |
          $ErrorActionPreference='Stop'
          cmd /c "gh api repos/sokkipl/OpenTzar-Slowianie/actions/artifacts/{aid}/zip > engine-reviewed.zip"
          if($LASTEXITCODE){{throw 'Reviewed new engine unavailable'}}
          if((Get-FileHash engine-reviewed.zip).Hash.ToLowerInvariant() -ne '{digest}'){{throw 'Reviewed engine archive mismatch'}}
          Expand-Archive engine-reviewed.zip candidate-engine
          python patch31/repack31.py engine
          if($LASTEXITCODE){{throw 'Engine identity check failed'}}
          gh release download wmp-public-1-7-28 -p OpenTzar_WMP_1_7_28_Windows_x64.zip -O public1728.zip
          if($LASTEXITCODE){{throw 'Public base missing'}}
          python patch31/single_package.py
          if($LASTEXITCODE){{throw 'Shared game package failed'}}
          Copy-Item patch31/portal.js,patch31/v6.js,patch31/style.css,patch31/index.html package/ui/
          Add-Content -Encoding utf8 package/ui/style.css (Get-Content patch31/viewport.css -Raw)
          $csc="$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe"
          & $csc /nologo /target:exe /main:Pair35 /platform:x64 /optimize+ /codepage:65001 /out:package\\OpenTzar-FINAL-RC2.exe /resource:approved-launcher\\launcher\\stone\\neutral-stone.jpg,neutral.stone /resource:approved-launcher\\launcher\\stone\\launcher09-art.jpg,launcher.footer /reference:System.dll /reference:System.Core.dll /reference:System.Drawing.dll /reference:System.Windows.Forms.dll /reference:System.Web.Extensions.dll /reference:System.IO.Compression.dll /reference:System.IO.Compression.FileSystem.dll /reference:System.Security.dll /reference:package\\Microsoft.Web.WebView2.Core.dll /reference:package\\Microsoft.Web.WebView2.WinForms.dll patch31\\Stone31.cs patch31\\Portal31.cs patch31\\Pair.cs patch31\\PublicBeta.cs patch31\\NativeDirect.cs patch31\\Solo31.shared.cs
          if($LASTEXITCODE){{throw 'Managed bridge compilation failed'}}
          python patch31/repack31.py verify
          if($LASTEXITCODE){{throw 'Unexpected payload change'}}
      - name: Verify the browser portal and functionality before packing
        shell: pwsh
        run: |
          node --check package/ui/portal.js
          if($LASTEXITCODE){{throw 'Portal script invalid'}}
          node --check package/ui/v6.js
          if($LASTEXITCODE){{throw 'Portal UI script invalid'}}
          node rc22/avatar_ui_test.cjs
          if($LASTEXITCODE){{throw 'Avatar UI regression'}}
          npm install --no-save playwright@1.62.1
          if($LASTEXITCODE){{throw 'Browser test dependency failed'}}
          $env:OT_CHROMIUM=Join-Path $env:ProgramFiles 'Google/Chrome/Application/chrome.exe'
          if(!(Test-Path $env:OT_CHROMIUM)){{Remove-Item Env:OT_CHROMIUM;npx playwright install chromium;if($LASTEXITCODE){{throw 'Browser runtime unavailable'}}}}
          New-Item -ItemType Directory -Force portal-screens | Out-Null
          $env:OT_SCREENSHOT_DIR=(Resolve-Path portal-screens).Path
          node rc23/portal_dom_test.cjs package/ui
          if($LASTEXITCODE){{throw 'Full portal browser regression'}}
          # Added social and persistent-session tests are run against the same UI.
          node patch31/social_ui_test.cjs package/ui
          if($LASTEXITCODE){{throw 'Social UI regression'}}
'''+q[b:]
q=q.replace('--version 0.30.0','--version 0.31.0')
q=q.replace('Copy-Item Candidate.msi $scanRoot','Copy-Item Candidate.msi $scanRoot\n          Copy-Item OpenTzar_WMP_1_7_29_Windows_x64.zip $scanRoot\n          Copy-Item delta-WMP-1.7.28-to-WMP-1.7.29-*.zip $scanRoot')
q=q.replace("          if($routes.ExitCode){throw 'Direct portal routes failed'}","""          if($routes.ExitCode){throw 'Direct portal routes failed'}
          $solo=Start-Process -FilePath (Join-Path $dest 'OpenTzar-FINAL-RC2.exe') -ArgumentList '--selftest-shared-solo' -WorkingDirectory $dest -Wait -PassThru
          if($solo.ExitCode){throw 'Portal shared solo command test failed'}
          $remember=Start-Process -FilePath (Join-Path $dest 'OpenTzar-FINAL-RC2.exe') -ArgumentList '--selftest-remember-dpapi' -WorkingDirectory $dest -Wait -PassThru
          if($remember.ExitCode){throw 'Windows DPAPI self-test failed'}""")
a=q.index('      - name: Pin current launcher and compile');b=q.index('      - name: Compile and test launcher candidate',a)
q=q[:a]+'''      - name: Pin current launcher and compile the unified source overlay
        shell: pwsh
        env:
          GH_TOKEN: ${{ github.token }}
        run: |
          $ErrorActionPreference='Stop'
          gh release download launcher-self-channel -p launcher.json -O previous-launcher.json
          if($LASTEXITCODE){throw 'Current channel missing'}
          $old=Get-Content previous-launcher.json -Raw | ConvertFrom-Json
          if($old.version -ne '0.30' -or $old.sha256 -ne '8be710c8ddfcfbe47e49805b574325ce9c77dfdbdef5e58323f479e1db589b75'){throw 'Unexpected current channel'}
          python patch31/pin_launcher.py
          if($LASTEXITCODE){throw 'Launcher source overlay failed'}
'''+q[b:]
q=q.replace("sourcePath='Launcher30.cs'","sourcePath='Launcher31.cs'").replace('if ($version -ne "0.30") { throw "Expected launcher 0.30" }','if ($version -ne "0.31") { throw "Expected launcher 0.31" }').replace('"$((Resolve-Path $sourcePath).Path)"','"$((Resolve-Path $sourcePath).Path)" patch31\\Solo31.shared.cs')
q=q.replace('OTLauncher030Review-','OTLauncher031Review-').replace('OpenTzar_Launcher_0.30.zip','OpenTzar_Launcher_0.31.zip')
q=q.replace("          if ($test.ExitCode -ne 0) { throw \"Launcher update security self-test failed: $($test.ExitCode)\" }","""          if ($test.ExitCode -ne 0) { throw "Launcher update security self-test failed: $($test.ExitCode)" }
          $test=Start-Process -FilePath (Resolve-Path output/OpenTzarLauncher.exe) -ArgumentList '--selftest-shared-solo' -Wait -PassThru
          if($test.ExitCode){throw 'Main launcher shared solo command test failed'}
          New-Item -ItemType Directory -Force public-review | Out-Null
          Copy-Item OpenTzar_WMP_1_7_29_Windows_x64.zip public-review/public.zip
          Copy-Item update.json public-review/public.json
          $test=Start-Process -FilePath (Resolve-Path output/OpenTzarLauncher.exe) -ArgumentList @('--verify-public',('"'+(Resolve-Path public-review).Path+'"')) -Wait -PassThru
          if($test.ExitCode){throw 'Shared singleplayer package failed actual launcher verification'}""")
if aid=='ENGINE_ARTIFACT_ID':
 a=q.index('          cmd /c "gh api repos/sokkipl/OpenTzar-Slowianie/actions/artifacts/ENGINE_ARTIFACT_ID')
 b=q.index('          Expand-Archive engine-reviewed.zip',a)
 q=q[:a]+'''          # Dependent job: wait for the already-running reviewed engine build.
          $ready=$false
          for($attempt=0;$attempt -lt 80;$attempt++){
            $r=gh api repos/sokkipl/OpenTzar-Slowianie/actions/runs/53345708167 | ConvertFrom-Json
            if($LASTEXITCODE -or $r.head_sha -ne 'f3ddfbeb8e13f57af0b6af0d182778f62ca5011f'){throw 'Engine run identity mismatch'}
            if($r.status -eq 'completed'){
              if($r.conclusion -ne 'success'){throw 'Reviewed engine build failed'}
              $ready=$true;break
            }
            Start-Sleep 15
          }
          if(!$ready){throw 'Reviewed engine build not complete in time'}
          $arts=gh api repos/sokkipl/OpenTzar-Slowianie/actions/runs/53345708167/artifacts | ConvertFrom-Json
          $a=@($arts.artifacts | Where-Object {$_.name -eq 'opentzar-031-engine-reviewed' -and !$_.expired})
          if($LASTEXITCODE -or $a.Count -ne 1 -or $a[0].digest -notmatch '^sha256:[0-9a-f]{64}$' -or $a[0].workflow_run.head_sha -ne 'f3ddfbeb8e13f57af0b6af0d182778f62ca5011f'){throw 'Reviewed engine artifact identity missing'}
          $id=$a[0].id;$hash=$a[0].digest.Substring(7)
          cmd /c "gh api repos/sokkipl/OpenTzar-Slowianie/actions/artifacts/$id/zip > engine-reviewed.zip"
          if($LASTEXITCODE){throw 'Reviewed engine unavailable'}
          if((Get-FileHash engine-reviewed.zip).Hash.ToLowerInvariant() -ne $hash){throw 'Reviewed engine archive mismatch'}
'''+q[b:]
q=q.replace("          node patch31/social_ui_test.cjs package/ui\n          if($LASTEXITCODE){throw 'Social UI regression'}",'''          foreach($w in @(1280,1920)){
            $env:OT_VIEWPORT_W=[string]$w;$env:OT_VIEWPORT_H=if($w -eq 1280){"720"}else{"1080"}
            node patch31/social_ui_test.cjs package/ui
            if($LASTEXITCODE){throw 'Social UI regression'}
          }
          Remove-Item Env:OT_VIEWPORT_W,Env:OT_VIEWPORT_H -ErrorAction SilentlyContinue''')
q=q.replace('name: unified030-reviewed','name: unified031-reviewed').replace('            build-editor/src/rc2-engine-tests.log','            candidate-engine/*.log\n            candidate-engine/engine.sha256\n            OpenTzar_WMP_1_7_29_Windows_x64.zip\n            delta-WMP-1.7.28-to-WMP-1.7.29-*.zip\n            update.json')
Path('patch31/integration-qa.yml').write_text(q)
