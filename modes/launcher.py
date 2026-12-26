from pathlib import Path
p=Path("wrota/Launcher.cs")
s=p.read_text(encoding="utf-8-sig")
def change(a,b):
 global s
 assert a in s,a
 s=s.replace(a,b)
change('0.21','0.23')
change('LauncherVersion="0.20"','LauncherVersion="0.22"')
change(' const string GateId=', ' const string ModesId="new-modes", ModesCapability="opentzar-new-modes-v1.txt";\n const string GateId=')
change('mapy losowej.")','mapy losowej."),\n  new ModEntry(ModesId,"Nowe tryby","Flagi, obrona, przetrwanie, atak na gród i walka o wrota.")')
change('bool gates=false){','bool gates=false,bool modes=false){\n  p.EnvironmentVariables["OT_NEW_MODES"]=(modes&&HasCapability(m,ModesCapability))?"1":"0";')
change('PfOn(),ModOn(FormationsId),ModOn(GateId))','PfOn(),ModOn(FormationsId),ModOn(GateId),ModOn(ModesId))')
change('bool supported=mod.Id==GateId?', 'bool supported=mod.Id==ModesId?HasCapability(local,ModesCapability):mod.Id==GateId?')
change('if(!SupportsFormations(local)||!SupportsGates(local))','if(!SupportsFormations(local)||!SupportsGates(local)||(modPage>0&&!HasCapability(local,ModesCapability)))')
change('ModCatalog.Length!=3','ModCatalog.Length!=4||ModCatalog[3].Id!=ModesId')
change("{GateCapability,new string('c',64)}","{GateCapability,new string('c',64)},{ModesCapability,new string('d',64)}")
change('form.hits.Count!=8','form.hits.Count!=9')
change('foreach(bool pf in new[]{false,true})foreach(bool forms', '''foreach(bool modes in new[]{false,true}){
   SetGameModEnvironment(p,supported,false,false,false,modes);
   if(p.EnvironmentVariables["OT_NEW_MODES"]!=(modes?"1":"0"))throw new IOException("Modes switch");
   SetGameModEnvironment(p,pfOnly,true,false,false,modes);
   if(p.EnvironmentVariables["OT_NEW_MODES"]!="0")throw new IOException("Legacy modes");
  }
  foreach(bool pf in new[]{false,true})foreach(bool forms''')
change('render();click("Mitologiczne Wrota – włącz");render();','''render();click("NASTĘPNA");render();
    click("Nowe tryby – włącz");render();
    if(!ReadModStates(form.modStateWritePath)[ModesId]||form.PfOn())throw new IOException("Modes ON");
    bmp.Save(Path.Combine(folder,"modes-enabled.png"),System.Drawing.Imaging.ImageFormat.Png);
    click("Nowe tryby – wyłącz");render();
    if(ReadModStates(form.modStateWritePath)[ModesId])throw new IOException("Modes OFF");
    click("POPRZEDNIA");render();click("Mitologiczne Wrota – włącz");render();''')
p.write_text(s,encoding="utf-8")
