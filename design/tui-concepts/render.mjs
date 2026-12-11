import fs from 'node:fs';
import path from 'node:path';

const out = path.dirname(new URL(import.meta.url).pathname);
const C = { bg:'#080f18', panel:'#101d28', panel2:'#142633', line:'#31515a', dim:'#77919a', text:'#e6f4f2', teal:'#21d4c2', lime:'#c5f74f', purple:'#ba91ff', red:'#ff7880', amber:'#ffd27a', dark:'#07151a' };
const esc = s => String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;');
let a=[];
function rect(x,y,w,h,fill=C.panel,stroke='none',r=0,sw=1){a.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}" stroke="${stroke}" stroke-width="${sw}"/>`)}
function line(x1,y1,x2,y2,color=C.line,sw=1){a.push(`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${color}" stroke-width="${sw}"/>`)}
function t(x,y,s,size=21,color=C.text,weight=400,anchor='start'){a.push(`<text x="${x}" y="${y}" fill="${color}" font-family="Menlo,DejaVu Sans Mono,monospace" font-size="${size}" font-weight="${weight}" text-anchor="${anchor}">${esc(s)}</text>`)}
function panel(x,y,w,h,title,accent=C.teal){rect(x,y,w,h,C.panel,C.line,7);rect(x,y,5,h,accent);t(x+22,y+35,title,18,accent,700)}
function pill(x,y,s,color=C.teal,w){const ww=w??Math.max(58,s.length*12+26);rect(x,y,ww,29,C.panel2,color,5);t(x+ww/2,y+21,s,15,color,700,'middle');return ww}
function row(y,label,value,{selected=false,sub='',color=C.text,x=74,w=1452}={}){if(selected)rect(x,y-27,w,45,'#15525b',C.teal,4);t(x+16,y,label,20,selected?C.lime:C.text,selected?700:400);t(x+550,y,value,20,color);if(sub)t(x+550,y+22,sub,15,C.dim)}
function base(section,step,title){a=[];rect(0,0,1600,900,C.bg);rect(0,0,1600,7,C.teal);rect(0,7,1600,70,C.panel);t(43,50,'◆ agentctl',29,C.lime,700);t(306,47,section.toUpperCase(),18,C.purple,700);t(1537,47,step,17,C.dim,400,'end');line(42,76,1558,76,C.line);t(48,123,title,28,C.text,700);line(42,159,1558,159,C.line);}
function footer(keys,workspace='demo · /projects/demo',status='Ready'){rect(0,827,1600,73,C.panel);line(0,827,1600,827,C.teal,2);t(46,858,keys,17,C.text);t(46,884,`WORKSPACE  ${workspace}`,15,C.dim);t(1540,883,`● ${status}`,15,C.lime,700,'end')}
function save(name){const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900" viewBox="0 0 1600 900">${a.join('')}</svg>`;fs.writeFileSync(path.join(out,name+'.svg'),svg)}

base('Init','1 / 3  ·  Project details','Configure the new project');
panel(42,198,1000,605,'PROJECT DETAILS');
row(270,'Config directory','~/work/demo-config  [Browse …]',{selected:true,w:942});
row(328,'ID','demo');row(383,'Name','Demo Project');
row(438,'Repository type','[ github ]    remote     local');
row(493,'Repository source','organization/project-dummy');
row(548,'Agents','[✓] codex     [✓] claude-code');
row(603,'Specification','[ openspec ]     speckit');
panel(1065,198,493,605,'CONFIG DIRECTORY',C.purple);t(1092,268,'~ / work',20,C.text,700);line(1091,288,1531,288);t(1098,337,'▾  work',20,C.teal);t(1126,385,'▸  client-a',19,C.dim);rect(1090,402,438,42,'#15525b',C.teal,3);t(1126,430,'▸  demo-config',19,C.lime,700);t(1126,481,'▸  sandbox',19,C.dim);
footer('↑↓ Field  ·  Tab Pane  ·  Space Select  ·  Enter Open  ·  Esc Back','New project','Unsaved');save('01-init-stammdaten');

base('Init','2 / 3  ·  Marketplaces','Which marketplaces should this project use?');
panel(42,198,555,605,'MARKETPLACES');
rect(70,264,500,78,'#15525b',C.teal,4);t(89,297,'▸  org-standards',21,C.lime,700);t(117,322,'github · organization/marketplace',15,C.text);
t(90,390,'   local-tools',21);t(117,415,'local · ~/shared/agent-tools',15,C.dim);
line(74,456,568,456);rect(73,481,490,58,C.panel2,C.teal,4);t(96,520,'＋  Add marketplace',19,C.teal,700);
panel(620,198,938,605,'ORG-STANDARDS',C.purple);
t(653,270,'Source',16,C.dim);t(884,270,'organization/marketplace',19);
t(653,316,'Type',16,C.dim);t(884,316,'GitHub',19);
t(653,362,'Ref',16,C.dim);t(884,362,'main',19);
line(652,392,1528,392);
t(653,430,'PROFILES  3',16,C.purple,700);
t(671,467,'Java Standards',18);t(1044,467,'React UI',18);t(1266,467,'Security Baseline',17);
line(652,495,1528,495);
t(653,533,'PLUGINS  1',16,C.purple,700);t(671,571,'shared-tools',18);
line(652,600,1528,600);
t(653,640,'AgentCtl profiles',16,C.dim);pill(884,616,'Enabled',C.teal,112);
t(653,688,'Native plugins',16,C.dim);pill(884,664,'Enabled',C.teal,112);
footer('↑↓ Marketplace  ·  Enter Details  ·  e Edit  ·  x Remove  ·  → Continue','demo · ~/work/demo-config','2 marketplaces');save('02-init-marketplaces');

base('Init','3 / 3  ·  Project paths','Which paths need their own settings?');
panel(42,198,555,605,'PROJECT PATHS');
rect(70,264,500,60,'#15525b',C.teal,4);t(91,303,'▸  frontend/',21,C.lime,700);
t(91,376,'   backend/',21);line(74,415,568,415);
rect(73,441,490,58,C.panel2,C.teal,4);t(96,480,'＋  Add project path',19,C.teal,700);
panel(620,198,938,605,'FRONTEND/',C.purple);
t(653,270,'Relative path',16,C.dim);t(884,270,'frontend/',19);
t(653,316,'Repository',16,C.dim);t(884,316,'organization/project-dummy',19);
line(652,350,1528,350);
t(653,391,'AVAILABLE FROM MARKETPLACES',16,C.purple,700);
t(653,439,'Profiles',16,C.dim);t(884,439,'React UI',18);t(1142,439,'Security Baseline',18);
t(653,491,'Skills',16,C.dim);t(884,491,'frontend-workflow',18);
line(652,526,1528,526);
t(653,571,'Environment',16,C.dim);t(884,571,'DEMO_MODULE=frontend',18,C.text);
footer('↑↓ Path  ·  Enter Details  ·  e Edit  ·  x Remove  ·  → Finish init','demo · ~/work/demo-config','2 paths');save('03-init-projektpfade');

base('Setup','1 / 3  ·  Target directory','Select the target directory');
panel(42,198,535,605,'TARGET');t(73,270,'Target directory',21,C.text,700);rect(72,292,470,52,'#15525b',C.teal,4);t(87,326,'~/work/demo-repo',20,C.lime);t(74,389,'Repository',17,C.dim);t(74,423,'github · project-dummy',19);t(74,485,'Detected',17,C.dim);pill(74,505,'Git checkout',C.teal,174);
panel(599,198,959,605,'BROWSE DIRECTORIES',C.purple);t(632,264,'~ / work',20,C.text,700);line(626,282,1527,282);t(640,331,'▾  work',20,C.teal);t(669,377,'▸  archive',19,C.dim);rect(627,393,901,44,'#15525b',C.teal,3);t(669,423,'▸  demo-repo',19,C.lime,700);t(669,470,'▸  side-project',19,C.dim);
footer('↑↓ Directory  ·  ← Parent  ·  Enter Select  ·  n New directory  ·  → Continue','demo · ~/work/demo-config','Checkout found');save('04-setup-zielverzeichnis');

base('Setup','2 / 3  ·  Conformance profiles','Where should each profile be active?');
panel(42,198,1516,605,'CONFORMANCE PROFILES');
t(79,262,'MARKETPLACE / PROFILE',17,C.purple,700);t(795,262,'GLOBAL',17,C.purple,700);t(1015,262,'frontend/',17,C.purple,700);t(1290,262,'backend/',17,C.purple,700);line(75,278,1528,278);
rect(73,292,1456,37,C.panel2);t(91,318,'▾  organization/marketplace',18,C.teal,700);
rect(73,336,1456,48,'#15525b',C.teal,3);t(93,367,'Java Standards',20,C.lime,700);t(834,367,'[✓]',20,C.lime);t(1059,367,'[✓]',20,C.dim);t(1337,367,'[✓]',20,C.dim);
t(94,418,'React UI',20);t(834,418,'[ ]',20,C.dim);t(1059,418,'[✓]',20,C.teal);t(1337,418,'[×]',20,C.red);
t(94,469,'Security Baseline  [required]',20);t(834,469,'[✓]',20,C.lime);t(1059,469,'[✓]',20,C.dim);t(1337,469,'[✓]',20,C.dim);
rect(73,496,1456,37,C.panel2);t(91,522,'▾  local-tools',18,C.teal,700);
t(94,568,'Docs Style',20);t(834,568,'[×]',20,C.red);t(1059,568,'[✓]',20,C.teal);t(1337,568,'[×]',20,C.red);
footer('↑↓ Profile  ·  ←→ Scope  ·  Space Toggle  ·  / Search  ·  → Continue','demo · ~/work/demo-repo','4 profiles');save('05-setup-profile');

base('Setup','3 / 3  ·  Hooks','Which hooks should be active?');
panel(42,198,555,605,'PATH / PROFILE');
rect(73,260,490,34,C.panel2);t(91,285,'▾  ROOT',17,C.teal,700);
rect(73,303,490,64,'#15525b',C.teal,4);t(94,331,'Java Standards',20,C.lime,700);t(112,354,'organization/marketplace',14,C.text);
t(95,406,'Security Baseline',19);t(113,429,'organization/marketplace',14,C.dim);
rect(73,454,490,34,C.panel2);t(91,479,'▾  FRONTEND/',17,C.teal,700);
t(95,526,'React UI',19);t(113,549,'organization/marketplace',14,C.dim);
rect(73,574,490,34,C.panel2);t(91,599,'▾  BACKEND/',17,C.teal,700);
t(95,646,'Java Standards',19);t(113,669,'organization/marketplace',14,C.dim);
panel(620,198,938,605,'ROOT / JAVA STANDARDS',C.purple);
t(652,266,'HOOK',16,C.purple,700);t(907,266,'EVENT',16,C.purple,700);t(1150,266,'AGENT / TYPE',16,C.purple,700);t(1437,266,'ON',16,C.purple,700);line(649,280,1528,280);
rect(649,300,879,54,'#15525b',C.teal,4);t(669,335,'verify',19,C.lime,700);t(907,335,'pre-commit',17);t(1150,335,'Git',17);t(1437,335,'[✓]',20,C.lime);
t(669,400,'context',19);t(907,400,'SessionStart',17);t(1150,400,'Codex + Claude',16,C.dim);t(1437,400,'[✓]',20,C.teal);
t(669,464,'policy-check',19);t(907,464,'PreToolUse',17);t(1150,464,'Codex + Claude',16,C.dim);t(1437,464,'[×]',20,C.red);
footer('↑↓ Path/profile  ·  Tab Hooks  ·  Space Toggle  ·  / Search  ·  → Apply setup','demo · ~/work/demo-repo','2 active · 1 off');save('06-setup-hooks');

function progress(kind,heading,steps,active,detail,activity,status){
  base(kind,'IN PROGRESS',heading);
  panel(42,198,947,605,'STEPS');
  let y=266;
  steps.forEach((s,i)=>{
    let col=i<active?C.lime:i===active?C.teal:C.dim;
    let mark=i<active?'✓':i===active?'◉':'○';
    if(i===active)rect(72,y-29,886,85,'#15525b',C.teal,4);
    t(91,y,mark,22,col,700);
    t(135,y,s,20,i===active?C.text:col,i===active?700:400);
    if(i===active){t(136,y+25,'✓ '+detail[0],15,C.lime);t(136,y+47,'↳ '+detail[1],15,C.text);y+=112}
    else y+=64;
  });
  panel(1012,198,546,605,'ACTIVITY',C.purple);
  activity.forEach((entry,i)=>t(1044,278+i*53,entry,17,i===activity.length-1?C.teal:C.text));
  line(1042,445,1524,445);
  t(1044,490,`${active} of ${steps.length} steps complete`,18,C.text);
  rect(1044,518,452,12,C.panel2,C.line,6);
  rect(1044,518,active/steps.length*452,12,C.teal,'none',6);
  footer('↑↓ Steps  ·  l Log  ·  Esc Background  ·  q Close','demo · ~/work/demo-repo',status);
}
progress('Update','Updating workspace',['Check configuration','Sync marketplaces','Resolve profiles and skills','Reconcile managed files','Register native agents','Verify result'],3,['17 files found','Comparing AGENTS.md and skills'],['Selections: selections.yaml','Managed files: 17','Current file: AGENTS.md'],'17 files found');save('07-update');
progress('Workspace cleanup','Cleaning up workspaces',['Read workspace registry','Check private projects','Check code checkouts','Remove stale registrations','Summarize result'],3,['2 stale paths found','Removing local registrations'],['Registered workspaces: 5','Missing directories: 2','Removing 2 entries'],'Removing 2 entries');save('08-workspace-cleanup');
progress('Doctor','Checking workspace health',['Check AgentCtl installation','Validate project configuration','Check marketplace sources','Compare managed files','Check native agents','Summarize findings'],3,['Managed files indexed','AGENTS.md differs from expected'],['Installation: OK','Marketplaces: OK','Drift: AGENTS.md'],'1 warning · 0 errors');save('09-doctor');

base('Workspace load','SELECT WORKSPACE','Which workspace do you want to load?');
panel(42,198,595,605,'WORKSPACES');rect(70,265,537,67,'#15525b',C.teal,4);t(89,297,'▸  Demo Project',21,C.lime,700);t(117,320,'demo · loaded',15,C.teal);t(90,374,'   Client Portal',21);t(117,397,'client-portal',15,C.dim);t(90,450,'   Internal Tools',21);t(117,473,'internal-tools',15,C.dim);line(74,510,602,510);t(91,551,'3 registered · 1 loaded',16,C.dim);
panel(660,198,898,605,'DEMO PROJECT',C.purple);t(694,270,'ID',16,C.dim);t(924,270,'demo',19);t(694,319,'Config directory',16,C.dim);t(924,319,'~/work/demo-config',19);t(694,368,'Repository',16,C.dim);t(924,368,'github · project-dummy',19);t(694,417,'Target directory',16,C.dim);t(924,417,'~/work/demo-repo',19);t(694,466,'Agents',16,C.dim);t(924,466,'codex · claude-code',19);t(694,515,'Specification',16,C.dim);t(924,515,'openspec',19);line(693,553,1526,553);pill(694,579,'Ready',C.lime,112);
footer('↑↓ Select workspace  ·  Enter Load  ·  / Search  ·  Esc Cancel','demo · ~/work/demo-repo','3 workspaces');save('10-workspace-load');
