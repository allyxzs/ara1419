//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1419 — Near-Earth Asteroid Tracker</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;color:#eef6ff;
background:radial-gradient(900px 500px at 15% -10%,#fca5a533,transparent),radial-gradient(800px 500px at 95% 110%,#fbbf242e,transparent),linear-gradient(160deg,#050b14,#0a1626 55%,#060d18);min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 40px}
.top{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.badge{background:linear-gradient(135deg,#fca5a5,#fbbf24);color:#04121e;font-weight:800;border-radius:16px;padding:12px 16px;font-size:20px}
h1{margin:0;font-size:clamp(26px,4vw,42px);letter-spacing:.2px}
.slogan{color:#b9d2e8;margin:4px 0 0;max-width:640px}
.langs{display:flex;gap:8px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);padding:6px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#dbeafe;padding:8px 16px;border-radius:999px;font-weight:700;cursor:pointer}
.langs button.on{background:#fca5a5;color:#04121e}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:18px;margin-top:20px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:20px;backdrop-filter:blur(12px);box-shadow:0 18px 40px rgba(0,0,0,.35)}
.card h2{margin:0 0 14px;font-size:19px;color:#fca5a5}
.hero{grid-column:span 2}@media(max-width:760px){.hero{grid-column:span 1}}
svg{width:100%;height:auto;display:block}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.15);border-radius:16px;padding:10px 14px;min-width:130px;flex:1}
.chip b{display:block;font-size:26px;color:#fca5a5}
.chip span{color:#b9d2e8;font-size:13px}
table{width:100%;border-collapse:collapse;font-size:14px}
th,td{padding:9px 8px;text-align:left;border-bottom:1px solid rgba(255,255,255,.1);overflow-wrap:anywhere}
th{color:#fca5a5}
.tbl{overflow-x:auto}
form{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
label{font-size:13px;color:#b9d2e8;display:flex;flex-direction:column;gap:6px}
input{background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.2);border-radius:12px;color:#fff;padding:10px;font-size:15px;width:100%}
.run{grid-column:1/-1;background:linear-gradient(135deg,#fca5a5,#fbbf24);border:0;color:#04121e;font-weight:800;font-size:16px;padding:14px;border-radius:14px;cursor:pointer}
.err{color:#fca5a5;min-height:20px}
footer{color:#8fb0cc;margin-top:22px;font-size:13px}
</style></head><body><div class="wrap">
<div class="top"><div class="brand"><div class="badge">ARA 1419</div>
<div><h1 data-i="title"></h1><p class="slogan" data-i="slogan"></p></div></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></div>
<div class="grid">
<section class="card hero"><h2 data-i="hero_h"></h2><div id="hero"></div><div class="chips" id="chips" style="margin-top:14px"></div></section>
<section class="card"><h2 data-i="try"></h2><form id="form"></form><p class="err" id="err"></p>
<h2 data-i="result"></h2><div class="tbl" id="result"></div></section>
<section class="card hero"><h2 data-i="demo"></h2><div class="tbl" id="demo"></div></section>
</div><footer data-i="local"></footer></div>
<script>
var I18N={"en": {"demo": "Deterministic demo", "try": "Try it yourself", "run": "Compute", "result": "Result", "summary": "Summary", "local": "Local & private · 127.0.0.1 only · no telemetry", "name": "Name", "loading": "Loading demo…", "error": "Could not compute — check the values.", "title": "Near-Earth Asteroid Tracker", "slogan": "Close approaches in lunar distances, with size, speed and energy — on your machine only.", "hero_h": "Approach corridor — distance in lunar distances (log scale)", "f_name": "Asteroid name", "f_date": "Approach date", "f_distance_km": "Miss distance (km)", "f_velocity_kms": "Relative velocity (km/s)", "f_diameter_m": "Diameter (m)", "c_name": "Asteroid", "c_date": "Date", "c_lunar_distances": "Lunar distances", "c_velocity_kms": "km/s", "c_energy_mt": "Energy (Mt)", "c_verdict": "Watch level", "s_count": "approaches tracked", "s_closest_ld": "closest (lunar dist.)", "s_largest_m": "largest diameter (m)", "v_routine": "routine pass", "v_watch": "worth watching", "v_close": "very close pass"}, "pt": {"demo": "Demonstração determinística", "try": "Teste você mesmo", "run": "Calcular", "result": "Resultado", "summary": "Resumo", "local": "Local e privado · só 127.0.0.1 · sem telemetria", "name": "Nome", "loading": "Carregando demonstração…", "error": "Não foi possível calcular — confira os valores.", "title": "Near-Earth Asteroid Tracker", "slogan": "Aproximações em distâncias lunares, com tamanho, velocidade e energia — só na sua máquina.", "hero_h": "Corredor de aproximação — distância em distâncias lunares (escala log)", "f_name": "Nome do asteroide", "f_date": "Data da aproximação", "f_distance_km": "Distância mínima (km)", "f_velocity_kms": "Velocidade relativa (km/s)", "f_diameter_m": "Diâmetro (m)", "c_name": "Asteroide", "c_date": "Data", "c_lunar_distances": "Distâncias lunares", "c_velocity_kms": "km/s", "c_energy_mt": "Energia (Mt)", "c_verdict": "Nível de atenção", "s_count": "aproximações rastreadas", "s_closest_ld": "mais próxima (dist. lunares)", "s_largest_m": "maior diâmetro (m)", "v_routine": "passagem de rotina", "v_watch": "vale observar", "v_close": "passagem muito próxima"}, "es": {"demo": "Demostración determinista", "try": "Pruébalo tú mismo", "run": "Calcular", "result": "Resultado", "summary": "Resumen", "local": "Local y privado · solo 127.0.0.1 · sin telemetría", "name": "Nombre", "loading": "Cargando demostración…", "error": "No se pudo calcular — revisa los valores.", "title": "Near-Earth Asteroid Tracker", "slogan": "Aproximaciones en distancias lunares, con tamaño, velocidad y energía — solo en tu máquina.", "hero_h": "Corredor de aproximación — distancia en distancias lunares (escala log)", "f_name": "Nombre del asteroide", "f_date": "Fecha de aproximación", "f_distance_km": "Distancia mínima (km)", "f_velocity_kms": "Velocidad relativa (km/s)", "f_diameter_m": "Diámetro (m)", "c_name": "Asteroide", "c_date": "Fecha", "c_lunar_distances": "Distancias lunares", "c_velocity_kms": "km/s", "c_energy_mt": "Energía (Mt)", "c_verdict": "Nivel de atención", "s_count": "aproximaciones rastreadas", "s_closest_ld": "más cercana (dist. lunares)", "s_largest_m": "mayor diámetro (m)", "v_routine": "paso de rutina", "v_watch": "vale observar", "v_close": "paso muy cercano"}};
var FIELDS=[{"id": "name", "type": "text", "def": "2026 XA1 (fictional)", "step": "any"}, {"id": "date", "type": "text", "def": "2026-12-24", "step": "any"}, {"id": "distance_km", "type": "number", "def": 384400, "step": "any"}, {"id": "velocity_kms", "type": "number", "def": 12.5, "step": "any"}, {"id": "diameter_m", "type": "number", "def": 45, "step": "any"}]; var COLUMNS=["name", "date", "lunar_distances", "velocity_kms", "energy_mt", "verdict"]; var ENDPOINT="/api/track"; var HERO="corridor"; var ACCENT="#fca5a5"; var ACCENT2="#fbbf24";
var lang=localStorage.getItem("ara1419-lang")||"en"; if(!I18N[lang])lang="en";
var demoData=null;
function t(k){return I18N[lang][k]||k;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function fmt(v){if(typeof v==="number"){return Math.abs(v)>=1000?v.toLocaleString("en-US",{maximumFractionDigits:1}):String(Math.round(v*100)/100);}return t("v_"+v)!==("v_"+v)?t("v_"+v):String(v);}
function table(rows){var h="<table><tr>";COLUMNS.forEach(function(c){h+="<th>"+esc(t("c_"+c))+"</th>";});h+="</tr>";
rows.forEach(function(r){h+="<tr>";COLUMNS.forEach(function(c){h+="<td>"+esc(fmt(r[c]))+"</td>";});h+="</tr>";});return h+"</table>";}
function heroSVG(rows){var W=720,H=300,s='<svg viewBox="0 0 '+W+' '+H+'" role="img">';
for(var i=0;i<70;i++){var x=(i*97)%W,y=(i*57)%H;s+='<circle cx="'+x+'" cy="'+y+'" r="'+(1+(i%3)*0.6)+'" fill="#ffffff" opacity="0.5"/>';}
var max=0;rows.forEach(function(r){if(r.hero>max)max=r.hero;});if(max<=0)max=1;
if(HERO==="fan"){rows.forEach(function(r,i){var cx=90,cy=60+i*80,len=60+520*(r.hero/max);
for(var k=-3;k<=3;k++){s+='<line x1="'+cx+'" y1="'+cy+'" x2="'+(cx+len)+'" y2="'+(cy+k*len*0.09)+'" stroke="'+ACCENT+'" stroke-width="3" opacity="'+(0.85-Math.abs(k)*0.16)+'"/>';}
s+='<circle cx="'+cx+'" cy="'+cy+'" r="13" fill="'+ACCENT2+'"/><text x="'+(cx+len+8)+'" y="'+(cy+5)+'" fill="#eef6ff" font-size="15">'+esc(r.name)+"</text>";});}
else if(HERO==="corridor"){s+='<circle cx="80" cy="150" r="34" fill="#38bdf8"/><text x="52" y="205" fill="#b9d2e8" font-size="14">Earth</text>';
[1,5,10,20].forEach(function(ld){var x=80+150*Math.log10(1+ld);s+='<line x1="'+x+'" y1="30" x2="'+x+'" y2="270" stroke="#ffffff" opacity="0.18"/><text x="'+(x-14)+'" y="24" fill="#b9d2e8" font-size="12">'+ld+' LD</text>';});
rows.forEach(function(r,i){var x=80+150*Math.log10(1+r.hero),y=55+i*62;s+='<circle cx="'+x+'" cy="'+y+'" r="10" fill="'+ACCENT+'"/><line x1="114" y1="150" x2="'+x+'" y2="'+y+'" stroke="'+ACCENT+'" opacity="0.35"/><text x="'+(x+16)+'" y="'+(y+5)+'" fill="#eef6ff" font-size="15">'+esc(r.name)+"</text>";});}
else if(HERO==="rings"){rows.forEach(function(r,i){var rad=42+i*38;s+='<circle cx="300" cy="150" r="'+rad+'" fill="none" stroke="'+ACCENT+'" stroke-width="'+(3+10*(r.hero/max))+'" opacity="0.75"/>';
for(var k=0;k<10;k++){var a=k*2.4+i;s+='<circle cx="'+(300+rad*Math.cos(a))+'" cy="'+(150+rad*Math.sin(a))+'" r="3.5" fill="'+ACCENT2+'"/>';}
s+='<text x="'+(318+rad)+'" y="'+(150-rad+5)+'" fill="#eef6ff" font-size="14">'+esc(r.name)+"</text>";});
s+='<circle cx="300" cy="150" r="30" fill="#38bdf8"/>';}
else{var x=70;rows.forEach(function(r,i){var w=70+150*(r.hero/max);s+='<rect x="'+x+'" y="'+(210-i*8)+'" width="'+w+'" height="58" rx="10" fill="none" stroke="'+ACCENT+'" stroke-width="4"/>';
s+='<line x1="'+(x+w/2)+'" y1="'+(210-i*8)+'" x2="'+(x+w/2)+'" y2="'+(268-i*8)+'" stroke="'+ACCENT2+'" stroke-width="3"/>';
s+='<text x="'+x+'" y="'+(196-i*8)+'" fill="#eef6ff" font-size="14">'+esc(r.name)+"</text>";x+=w+26;});}
return s+"</svg>";}
function render(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i]").forEach(function(el){el.textContent=t(el.getAttribute("data-i"));});
document.querySelectorAll("[data-lang]").forEach(function(b){b.className=b.getAttribute("data-lang")===lang?"on":"";});
var f=document.getElementById("form");var vals={};
f.querySelectorAll("input").forEach(function(inp){vals[inp.name]=inp.value;});
f.innerHTML="";FIELDS.forEach(function(fd){var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
var inp=document.createElement("input");inp.name=fd.id;inp.type=fd.type;if(fd.step)inp.step=fd.step;
inp.value=vals[fd.id]!==undefined?vals[fd.id]:fd.def;lab.appendChild(inp);f.appendChild(lab);});
var btn=document.createElement("button");btn.type="submit";btn.className="run";btn.textContent=t("run");f.appendChild(btn);
if(demoData){document.getElementById("hero").innerHTML=heroSVG(demoData.rows);
document.getElementById("demo").innerHTML=table(demoData.rows);
var ch="";Object.keys(demoData.summary).forEach(function(k){ch+='<div class="chip"><b>'+esc(fmt(demoData.summary[k]))+"</b><span>"+esc(t("s_"+k))+"</span></div>";});
document.getElementById("chips").innerHTML=ch;}}
document.querySelectorAll("[data-lang]").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara1419-lang",lang);render();});});
document.getElementById("form").addEventListener("submit",function(ev){ev.preventDefault();
var payload={};FIELDS.forEach(function(fd){var v=ev.target.elements[fd.id].value;payload[fd.id]=fd.type==="number"?parseFloat(v):v;});
fetch(ENDPOINT,{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)})
.then(function(r){if(!r.ok)throw new Error(r.status);return r.json();})
.then(function(d){document.getElementById("err").textContent="";document.getElementById("result").innerHTML=table(d.rows);})
.catch(function(){document.getElementById("err").textContent=t("error");});});
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){demoData=d;render();}).catch(function(){render();});
render();
</script></body></html>
"##;
