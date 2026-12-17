//! Trilingual projector page for ARA 1343 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1343 — Classic Cinema Explorer</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#083344,transparent),radial-gradient(820px 520px at 112% 112%,#164e63,transparent),#03131b;color:#ecfeff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(103,232,249,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#cffafe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#22d3ee,#0891b2);color:#04222e}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a5e8f5;max-width:760px;line-height:1.55}
.hero{position:relative;margin-top:20px}
.beam{position:absolute;left:74px;top:50%;width:56%;height:78%;transform:translateY(-50%);background:linear-gradient(90deg,rgba(34,211,238,.5),rgba(34,211,238,.05));clip-path:polygon(0 46%,100% 0,100% 100%,0 54%);pointer-events:none}
.projector{position:absolute;left:0;top:50%;transform:translateY(-50%);width:86px;text-align:center;z-index:2}
.reels{display:flex;justify-content:center;gap:8px}.reel{width:34px;height:34px;border-radius:50%;border:4px dashed #67e8f9;background:rgba(8,47,73,.85);animation:spin 9s linear infinite}
@keyframes spin{to{transform:rotate(360deg)}}
.lens{width:26px;height:26px;margin:10px auto 0;border-radius:50%;background:#a5f3fc;box-shadow:0 0 26px 10px rgba(34,211,238,.75)}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(103,232,249,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.screen{margin-left:104px;background:rgba(4,20,28,.72)}
@media(max-width:640px){.screen{margin-left:0;margin-top:118px}.projector{left:50%;top:0;transform:translateX(-50%)}.beam{display:none}}
svg{width:100%;height:auto;display:block}
svg circle{cursor:pointer}svg text{pointer-events:none}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:14px}
.stat{background:rgba(34,211,238,.1);border:1px solid rgba(103,232,249,.4);border-radius:18px;padding:10px 18px}
.stat b{font-size:30px;display:block;color:#67e8f9}
.controls{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
.controls label{display:flex;flex-direction:column;gap:6px;font-weight:700;color:#a5e8f5;flex:1 1 200px}
select,textarea{border-radius:14px;border:1px solid rgba(103,232,249,.4);background:#04222e;color:#ecfeff;padding:12px;font:inherit}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#22d3ee,#0891b2);color:#04222e;cursor:pointer}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:18px}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 14px;border-radius:14px;background:rgba(255,255,255,.05);margin-top:9px}
.row b{color:#67e8f9;font-size:20px}
.chips{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-top:14px}
.chip{border:1px solid #22d3ee;border-radius:999px;padding:8px 14px;background:rgba(34,211,238,.14);font-weight:700}
.arrow{color:#67e8f9;font-size:13px}
textarea{width:100%;min-height:130px;font-family:monospace}
.note{color:#8fd8ea;font-size:14px;line-height:1.55;margin-top:14px}
li{margin-top:9px;line-height:1.5}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1343</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="hero"><div class="beam"></div>
<div class="projector"><div class="reels"><div class="reel"></div><div class="reel"></div></div><div class="lens"></div></div>
<div class="card screen"><h2 data-i18n="constellation"></h2><div id="stage"></div>
<p class="note" data-i18n="clickhint"></p>
<div class="stats"><div class="stat"><b id="ncount">–</b><span data-i18n="nodes"></span></div>
<div class="stat"><b id="ecount">–</b><span data-i18n="edges"></span></div></div></div></section>
<section class="card"><div class="controls">
<label><span data-i18n="from"></span><select id="fromsel"></select></label>
<label><span data-i18n="to"></span><select id="tosel"></select></label>
<button class="btn" id="findbtn" data-i18n="find"></button></div>
<h3 data-i18n="path"></h3><div class="chips" id="pathout"></div><p class="note" id="pathmsg"></p></section>
<div class="grid">
<section class="card"><h2 data-i18n="hubs"></h2><div id="hubrows"></div></section>
<section class="card"><h2 data-i18n="curiosities"></h2><ol id="curlist"></ol></section>
</div>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Classic Cinema Explorer",subtitle:"A projector beam across a constellation of classic films, people and motifs — shortest paths, hub rankings and ranked curiosities, private and offline.",constellation:"The constellation",clickhint:"Click two glowing nodes (or use the selectors below) to trace the shortest connection between them.",from:"From",to:"To",find:"Find shortest path",path:"Shortest path",steps:"steps",hubs:"Hubs by degree and centrality",curiosities:"Ranked curiosities",try:"Explore your own graph",tryhint:"Paste a JSON graph with nodes and edges arrays (see exemplo/grafo.json) and explore it locally.",analyze:"Explore graph",limits:"Honest limits — the demo constellation is fictional and fixed. Results describe only the graph you provide; they are not a film-history database and nothing leaves this machine.",film:"film",person:"person",motif:"motif",degree:"degree",centrality:"centrality",ok:"Graph updated.",err:"Invalid JSON or graph.",nopath:"No path connects those two nodes.",cur_hub:"{subject} is the biggest hub, touching {value} neighbours.",cur_diameter:"The longest shortest path spans {value} steps between {subject}.",cur_motif_bridge:"The motif {subject} bridges {value} films.",cur_connector_person:"{subject} links {value} films in this constellation.",cur_oldest_film:"The oldest film here is {subject}, from {detail}.",rel_directed:"directed",rel_starred:"starred in",rel_scored:"scored",rel_edited:"edited",rel_features:"features",rel_linked:"linked",nodes:"nodes",edges:"connections"},
pt:{title:"Explorador de Cinema Clássico",subtitle:"Um feixe de projetor sobre uma constelação de filmes clássicos, pessoas e motivos — caminhos mais curtos, ranking de hubs e curiosidades ranqueadas, privado e offline.",constellation:"A constelação",clickhint:"Clique em dois nós brilhantes (ou use os seletores abaixo) para traçar a conexão mais curta entre eles.",from:"De",to:"Para",find:"Achar caminho mais curto",path:"Caminho mais curto",steps:"passos",hubs:"Hubs por grau e centralidade",curiosities:"Curiosidades ranqueadas",try:"Explore seu próprio grafo",tryhint:"Cole um grafo JSON com arrays de nós e arestas (veja exemplo/grafo.json) e explore localmente.",analyze:"Explorar grafo",limits:"Limites honestos — a constelação da demo é fictícia e fixa. Os resultados descrevem só o grafo que você fornece; não é um banco de dados de história do cinema e nada sai desta máquina.",film:"filme",person:"pessoa",motif:"motivo",degree:"grau",centrality:"centralidade",ok:"Grafo atualizado.",err:"JSON ou grafo inválido.",nopath:"Nenhum caminho conecta esses dois nós.",cur_hub:"{subject} é o maior hub, tocando {value} vizinhos.",cur_diameter:"O caminho mais curto mais longo tem {value} passos entre {subject}.",cur_motif_bridge:"O motivo {subject} conecta {value} filmes.",cur_connector_person:"{subject} liga {value} filmes nesta constelação.",cur_oldest_film:"O filme mais antigo aqui é {subject}, de {detail}.",rel_directed:"dirigiu",rel_starred:"estrelou",rel_scored:"compôs a trilha de",rel_edited:"editou",rel_features:"traz o motivo",rel_linked:"ligado a",nodes:"nós",edges:"conexões"},
es:{title:"Explorador de Cine Clásico",subtitle:"Un haz de proyector sobre una constelación de películas clásicas, personas y motivos — caminos más cortos, ranking de centros y curiosidades ordenadas, privado y sin conexión.",constellation:"La constelación",clickhint:"Haz clic en dos nodos brillantes (o usa los selectores de abajo) para trazar la conexión más corta entre ellos.",from:"Desde",to:"Hasta",find:"Buscar camino más corto",path:"Camino más corto",steps:"pasos",hubs:"Centros por grado y centralidad",curiosities:"Curiosidades ordenadas",try:"Explora tu propio grafo",tryhint:"Pega un grafo JSON con arreglos de nodos y aristas (mira exemplo/grafo.json) y explóralo localmente.",analyze:"Explorar grafo",limits:"Límites honestos — la constelación de la demo es ficticia y fija. Los resultados describen solo el grafo que aportas; no es una base de datos de historia del cine y nada sale de esta máquina.",film:"película",person:"persona",motif:"motivo",degree:"grado",centrality:"centralidad",ok:"Grafo actualizado.",err:"JSON o grafo no válido.",nopath:"Ningún camino conecta esos dos nodos.",cur_hub:"{subject} es el mayor centro, tocando {value} vecinos.",cur_diameter:"El camino más corto más largo tiene {value} pasos entre {subject}.",cur_motif_bridge:"El motivo {subject} conecta {value} películas.",cur_connector_person:"{subject} enlaza {value} películas en esta constelación.",cur_oldest_film:"La película más antigua aquí es {subject}, de {detail}.",rel_directed:"dirigió",rel_starred:"protagonizó",rel_scored:"compuso la banda de",rel_edited:"editó",rel_features:"incluye el motivo",rel_linked:"enlazado con",nodes:"nodos",edges:"conexiones"}};
let lang=localStorage.getItem("ara1343-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,clickStage=0;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function positions(){const pos={},rings=[["motif",95,0.4],["film",185,0],["person",265,0.25]];
 rings.forEach(function(r){const ring=data.nodes.filter(function(n){return n.kind===r[0];}).sort(function(a,b){return a.id<b.id?-1:1;});
 ring.forEach(function(n,i){const a=r[2]+(i/Math.max(1,ring.length))*Math.PI*2-Math.PI/2;
 pos[n.id]=[470+r[1]*Math.cos(a),330+r[1]*0.82*Math.sin(a)];});});return pos;}
function render(){if(!data)return;const t=I18N[lang],pos=positions();
 const onPath={};(data.path||[]).forEach(function(p){onPath[p.id]=true;});
 let svg='<svg viewBox="0 0 940 660" role="img">';
 data.edges.forEach(function(e){const a=pos[e.a],b=pos[e.b];if(!a||!b)return;
  const hot=onPath[e.a]&&onPath[e.b];
  svg+='<line x1="'+a[0]+'" y1="'+a[1]+'" x2="'+b[0]+'" y2="'+b[1]+'" stroke="'+(hot?"#f0abfc":"#22d3ee")+'" stroke-opacity="'+(hot?0.95:0.32)+'" stroke-width="'+(hot?3.4:1.6)+'"/>';});
 data.nodes.forEach(function(n){const p=pos[n.id];if(!p)return;
  const fill=n.kind==="film"?"#22d3ee":n.kind==="person"?"#7dd3fc":"#f0abfc";
  const r=9+n.degree*2.2;
  svg+='<circle data-node="'+n.id+'" cx="'+p[0]+'" cy="'+p[1]+'" r="'+r+'" fill="'+fill+'" stroke="'+(onPath[n.id]?"#ffffff":"#ecfeff")+'" stroke-width="'+(onPath[n.id]?3.5:1.4)+'"/>';
  svg+='<text x="'+p[0]+'" y="'+(p[1]+r+16)+'" fill="#e0f7ff" font-size="13" text-anchor="middle">'+esc(n.name)+'</text>';});
 svg+="</svg>";document.getElementById("stage").innerHTML=svg;
 document.querySelectorAll("[data-node]").forEach(function(c){c.onclick=function(){
  const sel=clickStage===0?document.getElementById("fromsel"):document.getElementById("tosel");
  sel.value=c.dataset.node;clickStage=1-clickStage;if(clickStage===0)findPath();};});
 document.getElementById("ncount").textContent=data.node_count;
 document.getElementById("ecount").textContent=data.edge_count;
 const opts=data.nodes.map(function(n){return '<option value="'+n.id+'">'+esc(n.name)+' ('+t[n.kind]+')</option>';}).join("");
 const fs=document.getElementById("fromsel"),ts=document.getElementById("tosel");
 const fv=fs.value,tv=ts.value;fs.innerHTML=opts;ts.innerHTML=opts;
 if(fv)fs.value=fv;if(tv)ts.value=tv;
 if(!fs.value&&data.nodes.length)fs.value=data.nodes[0].id;
 if(!ts.value&&data.nodes.length>1)ts.value=data.nodes[data.nodes.length-1].id;
 document.getElementById("hubrows").innerHTML=data.hubs.slice(0,8).map(function(h){
  return '<div class="row"><span><strong>'+esc(h.name)+'</strong> · '+t[h.kind]+'<br>'+t.degree+' '+h.degree+' · '+t.centrality+' '+(h.centrality*100).toFixed(0)+'%</span><b>'+h.degree+'</b></div>';}).join("");
 document.getElementById("curlist").innerHTML=data.curiosities.map(function(c){
  const tpl=t["cur_"+c.code]||c.subject;
  return "<li>"+esc(tpl.replace("{subject}",c.subject).replace("{value}",Math.round(c.value)).replace("{detail}",c.detail))+"</li>";}).join("");
 const out=document.getElementById("pathout"),msg=document.getElementById("pathmsg");
 if(data.path&&data.path.length){out.innerHTML=data.path.map(function(p,i){
   const arrow=i===0?"":'<span class="arrow">— '+(t["rel_"+p.via]||p.via||"")+' →</span>';
   return arrow+'<span class="chip">'+esc(p.name)+'</span>';}).join("");
  msg.textContent=(data.path.length-1)+" "+t.steps;}
 else{out.innerHTML="";msg.textContent=data.path===null?t.nopath:"";}}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
async function findPath(){const body={};body["from"]=document.getElementById("fromsel").value;body["to"]=document.getElementById("tosel").value;
 try{const r=await fetch("/api/explore",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  if(!r.ok)throw 0;data=await r.json();render();}
 catch(e){document.getElementById("pathmsg").textContent=I18N[lang].err;}}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1343-lang",lang);apply();};});
document.getElementById("findbtn").onclick=findPath;
document.getElementById("run").onclick=async function(){try{
 const r=await fetch("/api/explore",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0;data=await r.json();render();document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
document.getElementById("input").value=JSON.stringify({nodes:[{id:"a",name:"Film A",kind:"film",year:1940},{id:"b",name:"Ada",kind:"person"},{id:"c",name:"Film C",kind:"film",year:1951}],edges:[{a:"b",b:"a",relation:"directed"},{a:"b",b:"c",relation:"directed"}],from:"a",to:"c"},null,2);
apply();
</script></body></html>
"##;
