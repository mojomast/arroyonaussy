use arroyona::{analyze, sample_input, AnalysisReport, ArroyonaInput};
use axum::{
    extract::Json,
    response::Html,
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;

pub fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/sample", get(sample))
        .route("/api/analyze", post(analyze_route))
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn sample() -> Json<ArroyonaInput> {
    Json(sample_input())
}

async fn analyze_route(Json(input): Json<ArroyonaInput>) -> Json<AnalysisReport> {
    Json(analyze(&input))
}

#[tokio::main]
async fn main() {
    let addr_text = std::env::var("ARROYONA_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let addr: SocketAddr = addr_text.parse().expect("valid listen address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|err| panic!("bind {addr}: {err}"));
    println!("Arroyona listening on http://{addr}");
    axum::serve(listener, app()).await.expect("serve Arroyona");
}

const INDEX_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Arroyona — Flash-Flood Turnaround Cards</title>
  <style>
    :root { --bg:#07130f; --panel:#10231c; --ink:#f1fff8; --muted:#a9c8ba; --accent:#67e8a5; --warn:#fbbf24; --stop:#fb7185; --route:#c084fc; }
    * { box-sizing: border-box; } body { margin:0; font-family: system-ui, -apple-system, Segoe UI, sans-serif; background: radial-gradient(circle at top left,#164233,#07130f 52%); color:var(--ink); }
    header, main { max-width: 1120px; margin: auto; padding: 24px; } header { padding-top: 40px; }
    h1 { font-size: clamp(2rem,5vw,4rem); line-height: .95; margin: 0 0 12px; } h2 { margin-top: 0; }
    p { color: var(--muted); line-height: 1.55; } .grid { display:grid; grid-template-columns: repeat(auto-fit,minmax(270px,1fr)); gap:16px; }
    .panel { background: color-mix(in srgb, var(--panel), transparent 5%); border:1px solid #234c3d; border-radius: 18px; padding: 18px; box-shadow: 0 18px 60px #0008; }
    label { display:block; margin: 10px 0; color: var(--muted); } select, input[type=number] { width:100%; padding:10px; border-radius: 10px; border:1px solid #35614f; color:var(--ink); background:#081a14; }
    .checks label { display:flex; gap:10px; align-items:flex-start; } button { cursor:pointer; border:0; border-radius:999px; padding:12px 18px; font-weight:800; color:#062016; background:var(--accent); margin: 12px 8px 0 0; }
    button.secondary { background:#d1fae5; } .score { font-size: 3rem; font-weight: 900; } .badge { display:inline-block; border-radius:999px; padding:8px 12px; font-weight:900; letter-spacing:.04em; }
    .proceed_with_caution { background: var(--accent); color:#062016; } .wait { background:var(--warn); color:#241500; } .turn_around { background:var(--stop); color:#2b0308; } .route_away { background:var(--route); color:#210333; }
    .hard { border-color: var(--stop); } ul { padding-left: 20px; } .card { border-left: 5px solid var(--accent); padding-left: 12px; margin: 12px 0; } footer { padding: 24px; text-align:center; color:var(--muted); }
    @media print { body { background:white; color:#111; } .panel { box-shadow:none; border-color:#888; } button, .form-panel { display:none; } p, label, footer { color:#222; } }
  </style>
</head>
<body>
<header>
  <h1>Arroyona</h1>
  <p>Offline-first flash-flood hydrology cards for slot canyons, arroyos, desert washes, and low-water road crossings. This app favors conservative turnaround decisions and does not certify safety.</p>
</header>
<main class="grid">
  <section class="panel form-panel">
    <h2>Trip and terrain</h2>
    <label>Activity<select id="activity"><option value="slot_canyon_hike">Slot canyon hike</option><option value="river_narrows">River narrows</option><option value="desert_wash_walk">Desert wash walk</option><option value="campsite_selection">Campsite selection</option><option value="dirt_road_drive">Dirt-road drive</option><option value="low_water_crossing">Low-water crossing</option><option value="roadside_viewpoint">Roadside viewpoint</option><option value="family_outing">Family outing</option></select></label>
    <label>Channel geometry<select id="geometry"><option value="slot_canyon">Slot canyon</option><option value="narrow_canyon">Narrow canyon</option><option value="wide_open_wash">Wide open wash</option><option value="steep_sided_arroyo">Steep-sided arroyo</option><option value="river_narrows">River narrows</option><option value="low_water_road_dip">Low-water road dip</option><option value="bridge_or_culvert">Bridge / culvert</option><option value="unknown">Unknown</option></select></label>
    <label>High-ground access<select id="high_ground_access"><option value="immediate">Immediate</option><option value="nearby">Nearby</option><option value="difficult" selected>Difficult</option><option value="none">None</option><option value="unknown">Unknown</option></select></label>
    <label>Recent rain hours<input id="recent_rain_hours" type="number" min="0" max="72" value="0" /></label>
    <button onclick="analyzeForm()">Analyze conservative card</button><button class="secondary" onclick="loadSample()">Load sample</button><button class="secondary" onclick="window.print()">Print pocket card</button>
  </section>
  <section class="panel form-panel checks">
    <h2>Basin, escape, and water cues</h2>
    <div id="checks"></div>
  </section>
  <section class="panel" id="result">
    <h2>Decision card</h2>
    <p>Enter observations, then analyze. Any hard stop overrides the score.</p>
  </section>
</main>
<footer>Turn Around Don’t Drown principles: never drive around barriers, and never walk or drive through moving flood water.</footer>
<script>
const flags = [
 ['storms_overhead','Storms overhead'], ['storms_visible_upstream','Storms visible upstream / in drainage'], ['thunder','Thunder heard'], ['official_flash_flood_alert','Official flash-flood watch/warning or ranger bulletin'], ['upstream_conditions_unknown','Upstream conditions unknown'], ['hard_surface_or_burn_scar','Slickrock/hardpan/pavement/burn scar'], ['saturated_ground','Saturated ground'], ['muddy_water','Muddy or changing water clarity'], ['rising_water','Water level rising'], ['louder_flow','Flow getting louder'], ['foam_or_debris','Foam, branches, rocks, or debris'], ['water_over_road','Water over road'], ['moving_water_over_road','Moving water over road'], ['unclear_depth_with_flow','Unclear depth with flow'], ['barriers_or_closure','Barrier, closure, or flood sign'], ['children_or_slow_group','Children or slow group'], ['downstream_only_exit','Downstream-only exit'], ['daylight_pressure','Daylight pressure'], ['vehicle_turnaround_space','Vehicle has dry turnaround space']
];
const checks = document.getElementById('checks');
flags.forEach(([id,text]) => { const label=document.createElement('label'); label.innerHTML=`<input type="checkbox" id="${id}" ${id==='vehicle_turnaround_space'?'checked':''}/> ${text}`; checks.appendChild(label); });
function inputJson(){ const data={ activity:activity.value, geometry:geometry.value, high_ground_access:high_ground_access.value, recent_rain_hours:Number(recent_rain_hours.value||0) }; flags.forEach(([id]) => data[id]=document.getElementById(id).checked); return data; }
function setForm(d){ activity.value=d.activity; geometry.value=d.geometry; high_ground_access.value=d.high_ground_access; recent_rain_hours.value=d.recent_rain_hours; flags.forEach(([id]) => { if (id in d) document.getElementById(id).checked=!!d[id]; }); }
async function loadSample(){ const d=await fetch('/api/sample').then(r=>r.json()); setForm(d); analyzeForm(); }
async function analyzeForm(){ const report=await fetch('/api/analyze',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(inputJson())}).then(r=>r.json()); render(report); }
function title(s){ return s.replaceAll('_',' ').toUpperCase(); }
function render(r){ result.innerHTML = `<h2>Decision card</h2><span class="badge ${r.action}">${title(r.action)}</span><div class="score">${r.score}</div><p>${r.why}</p>` + (r.hard_stops.length?`<div class="panel hard"><b>Hard stops</b><ul>${r.hard_stops.map(x=>`<li>${x}</li>`).join('')}</ul></div>`:'') + `<h3>Action cards</h3>${r.cards.map(c=>`<div class="card"><b>${c.title}</b><p>${c.body}</p></div>`).join('')}<h3>Factors</h3><ul>${r.factors.map(f=>`<li><b>${f.name}</b> +${f.points}: ${f.note}</li>`).join('')}</ul><p><b>Disclaimer:</b> ${r.disclaimer}</p>`; }
</script>
</body>
</html>"#;
