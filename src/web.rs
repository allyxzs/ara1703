pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1703 — Training Load Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:#090c14;color:#ebf0f8;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0} .sub{color:#94a3b8;max-width:640px}
.badge{color:#f472b6;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#ebf0f8;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#0b0f17}
.card{background:rgba(20,26,40,.78);border:1px solid #f472b655;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.25fr 1fr;@media(max-width:820px){.grid{grid-template-columns:1fr}}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#f472b6}
.metric span,.fld span{color:#94a3b8;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 140px}
input{background:#0b0f17;border:1px solid #334155;color:#ebf0f8;border-radius:12px;padding:12px;font-size:16px;width:100%}
form,.row{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#f472b6;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700}
footer{color:#94a3b8;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1703</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card hero"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_chronic"></span><input id="f_chronic" type="number" step="any" value="2100"></label><label class="fld"><span data-i18n="in_avg_minutes"></span><input id="f_avg_minutes" type="number" step="any" value="65"></label><label class="fld"><span data-i18n="in_avg_rpe"></span><input id="f_avg_rpe" type="number" step="any" value="7"></label><label class="fld"><span data-i18n="in_sessions"></span><input id="f_sessions" type="number" step="any" value="5"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<p class="sub" data-i18n="note"></p></section>
</div>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Training Load Planner", "subtitle": "Weekly load, monotony and recovery balance — local and private.", "hero": "Daily load staircase", "calculate": "Plan the week", "result": "Recovery balance", "note": "Load = minutes × RPE (Foster). ACWR compares this week with your chronic average.", "footer": "ARA 1703 · runs only on 127.0.0.1:17030 · no data leaves this machine", "in_chronic": "Chronic load (4-week avg)", "in_avg_minutes": "Avg session minutes", "in_avg_rpe": "Avg RPE (1–10)", "in_sessions": "Sessions this week", "m_total": "Weekly load (AU)", "m_acwr": "Acute:chronic ratio", "m_monotony": "Monotony", "m_strain": "Strain", "r_zone": "Workload zone", "r_rest": "Rest days", "r_hard": "Hard days (RPE ≥ 8)", "r_balance": "Balance score /100", "r_recommendation": "Recommendation", "z_under": "Underloaded", "z_sweet": "Sweet spot", "z_caution": "Caution", "z_risk": "High risk", "rec_build": "Room to build gradually", "rec_hold": "Hold this load", "rec_ease": "Ease off next week", "rec_cut": "Cut load and recover"}, "pt": {"title": "Planejador de Carga de Treino", "subtitle": "Carga semanal, monotonia e equilíbrio de recuperação — local e privado.", "hero": "Escada de carga diária", "calculate": "Planejar a semana", "result": "Equilíbrio de recuperação", "note": "Carga = minutos × PSE (Foster). A razão aguda:crônica compara esta semana com sua média crônica.", "footer": "ARA 1703 · roda só em 127.0.0.1:17030 · nenhum dado sai desta máquina", "in_chronic": "Carga crônica (média 4 sem.)", "in_avg_minutes": "Minutos médios/sessão", "in_avg_rpe": "PSE média (1–10)", "in_sessions": "Sessões na semana", "m_total": "Carga semanal (UA)", "m_acwr": "Razão aguda:crônica", "m_monotony": "Monotonia", "m_strain": "Tensão (strain)", "r_zone": "Zona de carga", "r_rest": "Dias de descanso", "r_hard": "Dias duros (PSE ≥ 8)", "r_balance": "Índice de equilíbrio /100", "r_recommendation": "Recomendação", "z_under": "Subcarga", "z_sweet": "Zona ideal", "z_caution": "Atenção", "z_risk": "Risco alto", "rec_build": "Espaço para construir aos poucos", "rec_hold": "Mantenha esta carga", "rec_ease": "Alivie na próxima semana", "rec_cut": "Corte a carga e recupere"}, "es": {"title": "Planificador de Carga de Entrenamiento", "subtitle": "Carga semanal, monotonía y equilibrio de recuperación — local y privado.", "hero": "Escalera de carga diaria", "calculate": "Planificar la semana", "result": "Equilibrio de recuperación", "note": "Carga = minutos × RPE (Foster). La razón aguda:crónica compara esta semana con tu promedio crónico.", "footer": "ARA 1703 · corre solo en 127.0.0.1:17030 · ningún dato sale de esta máquina", "in_chronic": "Carga crónica (prom. 4 sem.)", "in_avg_minutes": "Minutos medios/sesión", "in_avg_rpe": "RPE medio (1–10)", "in_sessions": "Sesiones en la semana", "m_total": "Carga semanal (UA)", "m_acwr": "Razón aguda:crónica", "m_monotony": "Monotonía", "m_strain": "Tensión (strain)", "r_zone": "Zona de carga", "r_rest": "Días de descanso", "r_hard": "Días duros (RPE ≥ 8)", "r_balance": "Índice de equilibrio /100", "r_recommendation": "Recomendación", "z_under": "Subcarga", "z_sweet": "Zona ideal", "z_caution": "Precaución", "z_risk": "Riesgo alto", "rec_build": "Espacio para construir poco a poco", "rec_hold": "Mantén esta carga", "rec_ease": "Alivia la próxima semana", "rec_cut": "Corta la carga y recupera"}};
const FIELDS = ["chronic", "avg_minutes", "avg_rpe", "sessions"];
let lang = localStorage.getItem("ara1703-lang") || "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1703-lang", lang); applyLang();
});
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  
  const mx = Math.max(...d.hero.values, 1);
  document.getElementById("hero").innerHTML =
    `<svg viewBox="0 0 700 260">` + d.hero.values.map((v,i)=>{
      const h = 24 + v/mx*200, x = 14+i*98;
      return `<rect x="${x}" y="${238-h}" width="78" height="${h}" rx="10" fill="#f472b6" opacity="${0.4+i*0.09}"/>`+
        `<text x="${x+39}" y="${226-h}" fill="#ebf0f8" font-size="17" font-weight="700" text-anchor="middle">${v}</text>`+
        `<text x="${x+39}" y="256" fill="#94a3b8" font-size="14" text-anchor="middle">${d.hero.labels[i]}</text>`;
    }).join("") + `</svg>`;
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/plan", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{analyze, demo_json, parse_input, report_json, synthetic_week};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1703\",\"porta\":17030}".to_string() }

fn field(body: &str, key: &str, default: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(i) = body.find(&pat) {
        if let Some(c) = body[i..].find(':') {
            let s = body[i + c + 1..].trim_start();
            let end = s.find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-')).unwrap_or(s.len());
            if let Ok(v) = s[..end].parse() { return v; }
        }
    }
    default
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/plan") => {
            let (sessions, chronic) = if body.contains("\"sessions\"") {
                parse_input(body)
            } else {
                (synthetic_week(field(body, "avg_minutes", 65.0), field(body, "avg_rpe", 7.0),
                                field(body, "sessions", 5.0) as usize),
                 field(body, "chronic", 2100.0))
            };
            (200, "application/json", report_json(&analyze(&sessions, chronic)))
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17030")?;
    println!("ARA 1703 Training Load Planner at http://127.0.0.1:17030");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
