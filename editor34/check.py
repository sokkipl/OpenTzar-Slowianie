from pathlib import Path
import hashlib
here=Path(__file__).parent
p=Path("build-editor/src/src/frontend/editor/native_dialog.rs")
source=p.read_bytes().replace(b"\r\n",b"\n")
assert hashlib.sha256(source).hexdigest()=="137eb7f5ef38d0c227055e84b31de49d3da9f14df8f0831ef58c082a27b65da2"
anchor=b"    let result=unsafe{DialogBoxIndirectParamW(GetModuleHandleW(null_mut()),words.as_ptr().cast(),parent,callback,"
assert source.count(anchor)==1
def rust(name):
    return (here/name).read_bytes().replace(b"\r\n",b"\n")
p.write_bytes(source.replace(anchor,rust("check.rs")+anchor)+rust("dialogs.rs"))
