# Arroyona

Arroyona is a local Rust/Axum web app for conservative flash-flood turnaround decisions in slot canyons, river narrows, desert washes, arroyos, campsites, and low-water road crossings.

It is designed for hikers, families, road-trippers, van travelers, photographers, and drivers who need a plain-language offline card rather than a professional hydrology model. The app converts manually observed terrain, upstream storm clues, escape constraints, and water cues into one of four conservative actions:

- **ROUTE AWAY** — choose a different route or obey a closure/official alert.
- **TURN AROUND** — leave the drainage or road approach before testing conditions.
- **WAIT** — delay from safe high ground/dry road and recheck conditions.
- **PROCEED WITH CAUTION** — no hard stop detected; still not a safety certificate.

## Implemented instruments

1. **Upstream catchment rain / recent storm risk scoring**
   - Storms overhead or upstream, thunder, recent rain, unknown upstream conditions, official alerts, hard runoff surfaces, burn scars, and saturated ground.
2. **Confinement and escape terrain decision rules**
   - Slot canyon, narrow canyon, river narrows, steep-sided arroyo, unknown channel, high-ground access, downstream-only exit, slow group, and daylight pressure.
3. **Water cue hard stops**
   - Rising or muddy water, louder flow, foam/debris, water over road, moving water over road, unclear depth with flow, and barriers/closures.
4. **Conservative action cards**
   - Route away, turn around, wait, and proceed-with-caution cards plus group script, road-crossing rule, and non-certifying disclaimer.

## Requirements

- Rust toolchain with Cargo
- No external API keys
- Works locally; observations are entered manually

## Install and run

```bash
cd ~/builds/arroyona
export PATH="$HOME/.cargo/bin:$PATH"
cargo run
```

Open:

```text
http://127.0.0.1:3000
```

## API usage

### GET `/`

Returns the embedded mobile-friendly HTML/JS dashboard.

### GET `/api/sample`

Returns a representative slot-canyon scenario as JSON.

```bash
curl http://127.0.0.1:3000/api/sample
```

### POST `/api/analyze`

Accepts JSON observations and returns a report containing `action`, `score`, `hard_stops`, `factors`, `cards`, `why`, and `disclaimer`.

```bash
curl -s http://127.0.0.1:3000/api/analyze \
  -H 'content-type: application/json' \
  -d '{
    "activity":"low_water_crossing",
    "geometry":"low_water_road_dip",
    "high_ground_access":"immediate",
    "moving_water_over_road":true,
    "vehicle_turnaround_space":true
  }'
```

Expected action: `turn_around`.

## Test and build

```bash
cd ~/builds/arroyona
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt
cargo test
cargo build --release
```

## Safety disclaimer

Arroyona is a conservative educational aid. It is **not** a hydrology forecast, crossing certification, rescue service, emergency dispatcher, or substitute for official warnings, rangers, road closures, local authorities, or your direct field judgment. If there is uncertainty, moving water, a barrier, an official alert, rising/muddy/debris-laden water, thunder in drainage terrain, or no reliable high-ground escape, choose the safer turnaround/high-ground option.

Never drive around barriers. Never walk or drive through moving flood water. Low-water crossings can hide damaged roadbeds, strong current, and vehicle buoyancy/traction loss.
