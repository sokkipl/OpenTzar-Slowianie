from pathlib import Path
import hashlib, subprocess, tempfile
root=Path("build-editor/src")
files={'src/frontend/editor.rs': ['57caf0c6cc3a8e445c9eab1554cd6313bcda21d893bf8ead438c913c6cd1b863', '3a0069dba568bd24555cd646e4a65c644f3df24b42411df28079db5ee42d7404'], 'src/world/editor_catalog/templates.rs': ['683b020110cac7d6f8098ec7aac419bcd10b1339b249e84e9234b1ce4b5233a0', 'dbe0324fa7e579902a13db486fb99c97869ba14e6060a885df0fb9d42c6a4b2e']}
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
    subprocess.run(["git","-c","core.autocrlf=false","apply","--whitespace=nowarn","-"],cwd=work,input=norm(Path("campaign_guard/items.patch").read_bytes()),check=True)
    for n,(before,after) in files.items():
        b=(Path(work)/n).read_bytes();assert sha(b)==after,n;(root/n).write_bytes(b)
for n,h in protected.items(): assert sha(norm((root/n).read_bytes()))==h,n
print("Verified catalogue only: labels and grouping; movement/pathfinding/combat AI unchanged")
