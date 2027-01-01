"""Replace only the beta installation block in generated 0.27+ launcher source.
Caller must update launcher version and release identifiers in its own reviewed generator.
"""
from pathlib import Path
import sys
p=Path(sys.argv[1])
s=p.read_text(encoding="utf-8-sig")
start=" // The stable game stays untouched. The public beta is a separately verified installation."
end=" static readonly Color Ink="
assert s.count(start)==1 and s.count(end)==1
a,b=s.index(start),s.index(end)
assert b>a and "void LaunchMultiBeta()" in s[a:b] and "CheckDownloaded(zip,m.url);" in s[a:b]
new=Path(__file__).with_name("launcher_msi_block.cs").read_text(encoding="utf-8")
out=s[:a]+new+s[b:]
assert out.count("void CheckDownloaded(")==1 # preserve AES implementation elsewhere.
assert out.count("void LaunchMultiBeta()")==1
p.write_text(out,encoding="utf-8-sig")
