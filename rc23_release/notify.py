import json,os,urllib.request,urllib.error,base64,re,hashlib
from urllib.parse import urlsplit
repo=os.environ['GITHUB_REPOSITORY'];assert repo=='sokkipl/OpenTzar-Slowianie';token=os.environ['GH_TOKEN'];webhook=os.environ['DISCORD_WEBHOOK_URL'];u=urlsplit(webhook)
assert u.scheme=='https' and u.hostname in ('discord.com','discordapp.com') and re.fullmatch(r'/api/webhooks/[0-9]+/[A-Za-z0-9_.-]+',u.path) and not u.query and not u.fragment
headers={'Authorization':'Bearer '+token,'Accept':'application/vnd.github+json','X-GitHub-Api-Version':'2022-11-28','User-Agent':'OpenTzar-Release-Notifier'}
def api(path,method='GET',data=None,missing=False):
 try:
  with urllib.request.urlopen(urllib.request.Request('https://api.github.com/repos/'+repo+'/'+path,data=json.dumps(data).encode() if data is not None else None,headers=headers,method=method),timeout=25) as r:return json.load(r)
 except urllib.error.HTTPError as e:
  if missing and e.code==404:return None
  raise RuntimeError(f'GitHub API HTTP {e.code}') from None
state_branch='discord-notify-state'; path='contents/multi-beta-029-announced.json'; old=api(path+'?ref='+state_branch,missing=True)
if old:
 record=json.loads(base64.b64decode(old['content']));print('Already recorded announcement:',record.get('message_link'));raise SystemExit(0)
# Verify the actual public assets and live manifest, not just publish-job status.
base='https://github.com/'+repo+'/releases/download/'
mt='multi-beta-v0.29-open';lt='launcher-v0.29';m='OpenTzar_Multiplayer_Beta_0.29_Windows_x64.msi';l='OpenTzar_Launcher_0.29.zip'
for tag,filename,digest in ((mt,m,os.environ['MSI_SHA']),(lt,l,os.environ['LAUNCHER_SHA'])):
 r=api('releases/tags/'+tag);assert r['published_at'] and not r['draft'];assert any(a['state']=='uploaded' and a['size']>0 and a['name']==filename and a['digest']=='sha256:'+digest and a['browser_download_url']==base+tag+'/'+filename for a in r['assets'])
with urllib.request.urlopen(base+'launcher-self-channel/launcher.json',timeout=25) as response:live=json.load(response)
assert live['version']=='0.29' and live['sha256']==os.environ['LAUNCHER_SHA']
try:
 with urllib.request.urlopen(urllib.request.Request(webhook,headers={'User-Agent':'OpenTzar-Release-Notifier'}),timeout=15) as response:target=json.load(response)
except Exception:raise RuntimeError('Could not verify Discord webhook channel') from None
assert target.get('channel_id')=='1576888703664656445'
# No mass mentions; a single message in the existing project release channel.
message={'allowed_mentions':{'parse':[]},'embeds':[{'title':'⚔️ OpenTzar – multiplayer: OTWARTA BETA!','color':13937221,'description':'''Można już grać przez internet! Zaktualizuj launcher do wersji **0.29**, przejdź do **Graj → MULTIPLAYER – BETA** i załóż konto lub zaloguj się.

• Mecze 1v1–4v4, pokoje, boty, czat i profile graczy.
• Własne avatary, oryginalne kolory graczy, Kronika Chwały i TV Tzar.
• Czytelniejszy interfejs surowców, aktywności wieśniaków i wyników.

To otwarta beta: prosimy o zgłaszanie błędów. Elo w przygotowaniu. Wymagany jest zainstalowany, oryginalny Tzar: Ciężar Korony.

[Pobierz launcher]('''+base+lt+'/'+l+''') • [Instalator multiplayer]('''+base+mt+'/'+m+''')'''}]}
try:
 req=urllib.request.Request(webhook+'?wait=true',data=json.dumps(message,ensure_ascii=False).encode(),headers={'Content-Type':'application/json','User-Agent':'OpenTzar-Release-Notifier'},method='POST')
 with urllib.request.urlopen(req,timeout=25) as response:result=json.load(response)
except Exception:raise RuntimeError('Discord send unconfirmed; check channel before any retry') from None
assert result.get('id') and result.get('channel_id')==target['channel_id'];link=f"https://discord.com/channels/{target['guild_id']}/{result['channel_id']}/{result['id']}";print('Discord message confirmed:',link,flush=True)
record={'message_link':link,'message_id':result['id'],'launcher_sha256':os.environ['LAUNCHER_SHA'],'msi_sha256':os.environ['MSI_SHA']}
api(path,'PUT',{'message':'Record combined 0.29 public beta Discord announcement','branch':state_branch,'content':base64.b64encode(json.dumps(record,indent=2).encode()).decode()})
