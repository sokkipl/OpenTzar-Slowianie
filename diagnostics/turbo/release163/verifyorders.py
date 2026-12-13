from compare163 import run,Path,cases
import re
reference,x=run(4,'game163')
audit,y=run(4,'audit163')
assert reference==audit, "Unexpected target order or different state"
print("MATCH final state and minute samples",audit[1])
t=Path("verify163-4-audit163.log").read_text()
print(re.findall(r'AUDIT lists=\d+ places=\d+',t)[-1])
