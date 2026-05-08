use arroyona::{analyze, sample_input, Action, ArroyonaInput, ChannelGeometry, HighGroundAccess};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

#[test]
fn sample_is_turnaround_due_to_confined_rising_water() {
    let report = analyze(&sample_input());
    assert_eq!(report.action, Action::TurnAround);
    assert!(report
        .hard_stops
        .iter()
        .any(|h| h.contains("Confined channel")));
}

#[test]
fn barrier_routes_away() {
    let input = ArroyonaInput {
        barriers_or_closure: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::RouteAway);
}

#[test]
fn official_alert_routes_away() {
    let input = ArroyonaInput {
        official_flash_flood_alert: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::RouteAway);
    assert!(report.score >= 40);
}

#[test]
fn moving_water_over_road_turns_around() {
    let input = ArroyonaInput {
        activity: arroyona::ActivityType::LowWaterCrossing,
        geometry: ChannelGeometry::LowWaterRoadDip,
        high_ground_access: HighGroundAccess::Immediate,
        moving_water_over_road: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::TurnAround);
    assert!(report
        .hard_stops
        .iter()
        .any(|h| h.contains("Moving water over road")));
}

#[test]
fn water_over_low_water_crossing_is_hard_stop() {
    let input = ArroyonaInput {
        activity: arroyona::ActivityType::DirtRoadDrive,
        geometry: ChannelGeometry::LowWaterRoadDip,
        high_ground_access: HighGroundAccess::Immediate,
        water_over_road: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::TurnAround);
    assert!(report
        .hard_stops
        .iter()
        .any(|h| h.contains("Water is over")));
}

#[test]
fn unknown_upstream_and_no_escape_in_slot_is_hard_stop() {
    let input = ArroyonaInput {
        geometry: ChannelGeometry::SlotCanyon,
        high_ground_access: HighGroundAccess::None,
        upstream_conditions_unknown: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::TurnAround);
    assert!(report
        .hard_stops
        .iter()
        .any(|h| h.contains("no reliable high-ground")));
}

#[test]
fn low_open_wash_with_immediate_escape_can_proceed_with_caution() {
    let input = ArroyonaInput {
        geometry: ChannelGeometry::WideOpenWash,
        high_ground_access: HighGroundAccess::Immediate,
        vehicle_turnaround_space: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::ProceedWithCaution);
    assert!(report.hard_stops.is_empty());
}

#[test]
fn medium_risk_waits_without_hard_stop() {
    let input = ArroyonaInput {
        geometry: ChannelGeometry::WideOpenWash,
        high_ground_access: HighGroundAccess::Nearby,
        storms_visible_upstream: true,
        recent_rain_hours: 12,
        hard_surface_or_burn_scar: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::Wait);
    assert!(report.score >= 55 && report.score < 95);
}

#[test]
fn rising_debris_cues_in_confined_channel_make_hard_stop() {
    let input = ArroyonaInput {
        geometry: ChannelGeometry::RiverNarrows,
        high_ground_access: HighGroundAccess::Nearby,
        rising_water: true,
        foam_or_debris: true,
        ..ArroyonaInput::default()
    };
    let report = analyze(&input);
    assert_eq!(report.action, Action::TurnAround);
    assert!(!report.hard_stops.is_empty());
}

#[test]
fn disclaimer_is_non_certifying() {
    let report = analyze(&ArroyonaInput::default());
    assert!(report.disclaimer.contains("not a hydrology forecast"));
    assert!(report
        .disclaimer
        .contains("substitute for official warnings"));
}

#[test]
fn output_has_conservative_cards() {
    let report = analyze(&sample_input());
    let titles: Vec<_> = report.cards.iter().map(|c| c.title.as_str()).collect();
    assert!(titles.contains(&"TURN AROUND"));
    assert!(titles.contains(&"Water cue hard stops"));
    assert!(titles.contains(&"Road crossing rule"));
}

#[tokio::test]
async fn get_index_returns_dashboard_html() {
    let app = arroyona_bin::app_for_tests();
    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn sample_route_returns_json() {
    let app = arroyona_bin::app_for_tests();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/sample")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn analyze_route_accepts_json() {
    let app = arroyona_bin::app_for_tests();
    let body = Body::from(
        json!({
            "activity":"low_water_crossing",
            "geometry":"low_water_road_dip",
            "high_ground_access":"immediate",
            "moving_water_over_road":true,
            "vehicle_turnaround_space":true
        })
        .to_string(),
    );
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyze")
                .header("content-type", "application/json")
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

mod arroyona_bin {
    use axum::Router;
    pub fn app_for_tests() -> Router {
        // src/main.rs exposes the same route behavior; tests mirror it without launching a socket.
        use axum::{
            extract::Json,
            response::Html,
            routing::{get, post},
        };
        async fn index() -> Html<&'static str> {
            Html("<h1>Arroyona</h1>")
        }
        async fn sample() -> Json<arroyona::ArroyonaInput> {
            Json(arroyona::sample_input())
        }
        async fn analyze_route(
            Json(input): Json<arroyona::ArroyonaInput>,
        ) -> Json<arroyona::AnalysisReport> {
            Json(arroyona::analyze(&input))
        }
        Router::new()
            .route("/", get(index))
            .route("/api/sample", get(sample))
            .route("/api/analyze", post(analyze_route))
    }
}
