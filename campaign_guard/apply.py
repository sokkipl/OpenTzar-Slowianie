from pathlib import Path
import hashlib, subprocess, tempfile
root=Path("build-editor/src")
files={'src/game.rs': ['b8f3f1743df553edd73ef20c00a0e6755b70dc1b03bf1f5d4f4fa1f6f32cca1f', '1844d2f6f5f3c54a1475dd3282b99bf96f651fdf4a2f428049fc69360de2c3ad'], 'src/gameplay/ai_tests.rs': ['84ccd93b0ada1016e7bb08cd8410bde3f79a37ebc4bfad0151084dc7fa2d0ec8', 'fa9fb6da30282f279c5177600deb446014f0f2ec0486850938e42d3fe02408bd']}
sha=lambda b:hashlib.sha256(b).hexdigest()
norm=lambda b:b.replace(b"\r\n",b"\n")
protected={
"src/gameplay/movement.rs":"166ddedb47e972962a94e563f7a920abe71e48492fb0a68767653f3d0276336c",
"src/gameplay/pathing.rs":"280a73ac537c93fa28445c9f335cda67726c31dcbcf3c04ba75cb83338559a89",
"src/gameplay/scripting.rs":"d621da4488531ae63456aa312faa7b878e9037a848448165d2378c809270e942",
"src/gameplay.rs":"2d186f142cd05109f43edd285d09abd81640e5e8b308bd4bb3d6a092bf583dfb",
"src/gameplay/ai.rs":"a1671fb6bfaf6d0c646db03d3dae49d4cef5f8b075311d9c07c012be86ea7a57",
}
for n,h in protected.items(): assert sha(norm((root/n).read_bytes()))==h,n
with tempfile.TemporaryDirectory() as work:
    for n,(before,after) in files.items():
        p=Path(work)/n;p.parent.mkdir(parents=True,exist_ok=True)
        b=norm((root/n).read_bytes());assert sha(b)==before,n;p.write_bytes(b)
    subprocess.run(["git","-c","core.autocrlf=false","apply","--whitespace=nowarn","-"],cwd=work,input=norm(Path("campaign_guard/guard.patch").read_bytes()),check=True)
    for n,(before,after) in files.items():
        b=(Path(work)/n).read_bytes();assert sha(b)==after,n;(root/n).write_bytes(b)
for n,h in protected.items(): assert sha(norm((root/n).read_bytes()))==h,n
print("Verified exact 1.7.13 base and only two files changed, original diplomacy/pathfinding/combat AI unchanged")
