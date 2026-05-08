use serde::{Deserialize, Serialize};

pub const DISCLAIMER: &str = "Arroyona is a conservative educational aid, not a hydrology forecast, crossing certification, rescue service, or substitute for official warnings, rangers, road closures, or emergency judgment. If conditions are uncertain, choose the safer high-ground/turnaround option.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityType {
    SlotCanyonHike,
    RiverNarrows,
    DesertWashWalk,
    CampsiteSelection,
    DirtRoadDrive,
    LowWaterCrossing,
    RoadsideViewpoint,
    FamilyOuting,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChannelGeometry {
    WideOpenWash,
    NarrowCanyon,
    SlotCanyon,
    BridgeOrCulvert,
    LowWaterRoadDip,
    SteepSidedArroyo,
    RiverNarrows,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HighGroundAccess {
    Immediate,
    Nearby,
    Difficult,
    None,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    ProceedWithCaution,
    Wait,
    TurnAround,
    RouteAway,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArroyonaInput {
    pub activity: ActivityType,
    pub geometry: ChannelGeometry,
    pub high_ground_access: HighGroundAccess,
    #[serde(default)]
    pub storms_overhead: bool,
    #[serde(default)]
    pub storms_visible_upstream: bool,
    #[serde(default)]
    pub thunder: bool,
    #[serde(default)]
    pub official_flash_flood_alert: bool,
    #[serde(default)]
    pub recent_rain_hours: u8,
    #[serde(default)]
    pub upstream_conditions_unknown: bool,
    #[serde(default)]
    pub hard_surface_or_burn_scar: bool,
    #[serde(default)]
    pub saturated_ground: bool,
    #[serde(default)]
    pub muddy_water: bool,
    #[serde(default)]
    pub rising_water: bool,
    #[serde(default)]
    pub louder_flow: bool,
    #[serde(default)]
    pub foam_or_debris: bool,
    #[serde(default)]
    pub water_over_road: bool,
    #[serde(default)]
    pub moving_water_over_road: bool,
    #[serde(default)]
    pub unclear_depth_with_flow: bool,
    #[serde(default)]
    pub barriers_or_closure: bool,
    #[serde(default)]
    pub children_or_slow_group: bool,
    #[serde(default)]
    pub downstream_only_exit: bool,
    #[serde(default)]
    pub daylight_pressure: bool,
    #[serde(default)]
    pub vehicle_turnaround_space: bool,
}

impl Default for ArroyonaInput {
    fn default() -> Self {
        Self {
            activity: ActivityType::SlotCanyonHike,
            geometry: ChannelGeometry::SlotCanyon,
            high_ground_access: HighGroundAccess::Difficult,
            storms_overhead: false,
            storms_visible_upstream: false,
            thunder: false,
            official_flash_flood_alert: false,
            recent_rain_hours: 0,
            upstream_conditions_unknown: false,
            hard_surface_or_burn_scar: false,
            saturated_ground: false,
            muddy_water: false,
            rising_water: false,
            louder_flow: false,
            foam_or_debris: false,
            water_over_road: false,
            moving_water_over_road: false,
            unclear_depth_with_flow: false,
            barriers_or_closure: false,
            children_or_slow_group: false,
            downstream_only_exit: false,
            daylight_pressure: false,
            vehicle_turnaround_space: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Factor {
    pub name: String,
    pub points: u16,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionCard {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnalysisReport {
    pub action: Action,
    pub score: u16,
    pub hard_stops: Vec<String>,
    pub factors: Vec<Factor>,
    pub cards: Vec<ActionCard>,
    pub why: String,
    pub disclaimer: String,
}

fn add(factors: &mut Vec<Factor>, score: &mut u16, name: &str, points: u16, note: &str) {
    if points > 0 {
        *score += points;
        factors.push(Factor {
            name: name.to_string(),
            points,
            note: note.to_string(),
        });
    }
}

pub fn is_confined(g: &ChannelGeometry) -> bool {
    matches!(
        g,
        ChannelGeometry::SlotCanyon
            | ChannelGeometry::NarrowCanyon
            | ChannelGeometry::SteepSidedArroyo
            | ChannelGeometry::RiverNarrows
    )
}

pub fn is_road_context(input: &ArroyonaInput) -> bool {
    matches!(
        input.activity,
        ActivityType::DirtRoadDrive | ActivityType::LowWaterCrossing
    ) || matches!(
        input.geometry,
        ChannelGeometry::LowWaterRoadDip | ChannelGeometry::BridgeOrCulvert
    )
}

pub fn sample_input() -> ArroyonaInput {
    ArroyonaInput {
        activity: ActivityType::SlotCanyonHike,
        geometry: ChannelGeometry::SlotCanyon,
        high_ground_access: HighGroundAccess::Difficult,
        storms_visible_upstream: true,
        thunder: true,
        recent_rain_hours: 3,
        upstream_conditions_unknown: false,
        hard_surface_or_burn_scar: true,
        muddy_water: true,
        rising_water: true,
        children_or_slow_group: true,
        downstream_only_exit: true,
        vehicle_turnaround_space: false,
        ..ArroyonaInput::default()
    }
}

pub fn analyze(input: &ArroyonaInput) -> AnalysisReport {
    let mut score = 0u16;
    let mut factors = Vec::new();
    let mut hard_stops = Vec::new();

    let geometry_points = match input.geometry {
        ChannelGeometry::SlotCanyon => 30,
        ChannelGeometry::NarrowCanyon | ChannelGeometry::RiverNarrows => 24,
        ChannelGeometry::SteepSidedArroyo => 22,
        ChannelGeometry::LowWaterRoadDip | ChannelGeometry::BridgeOrCulvert => 18,
        ChannelGeometry::Unknown => 16,
        ChannelGeometry::WideOpenWash => 10,
    };
    add(
        &mut factors,
        &mut score,
        "channel_geometry",
        geometry_points,
        "Drainage shape controls how quickly a small upstream pulse removes safe options.",
    );

    let high_ground_points = match input.high_ground_access {
        HighGroundAccess::Immediate => 0,
        HighGroundAccess::Nearby => 8,
        HighGroundAccess::Difficult => 20,
        HighGroundAccess::None => 34,
        HighGroundAccess::Unknown => 24,
    };
    add(
        &mut factors,
        &mut score,
        "escape_debt",
        high_ground_points,
        "Limited high-ground access means less time to react to a rising hydrograph.",
    );

    if input.storms_overhead {
        add(
            &mut factors,
            &mut score,
            "storms_overhead",
            18,
            "Local storms can exceed infiltration and rapidly feed the channel.",
        );
    }
    if input.storms_visible_upstream {
        add(
            &mut factors,
            &mut score,
            "upstream_storms",
            24,
            "Rain miles away can funnel into this wash or canyon even under blue sky here.",
        );
    }
    if input.thunder {
        add(
            &mut factors,
            &mut score,
            "thunder",
            16,
            "Thunder is a hard-to-localize storm cue; treat drainage terrain conservatively.",
        );
    }
    if input.official_flash_flood_alert {
        add(
            &mut factors,
            &mut score,
            "official_alert",
            40,
            "Official watches, warnings, ranger bulletins, and closures override optimism.",
        );
    }
    if input.recent_rain_hours > 0 {
        let pts = if input.recent_rain_hours <= 6 {
            20
        } else if input.recent_rain_hours <= 24 {
            12
        } else {
            6
        };
        add(&mut factors, &mut score, "recent_rain", pts, "Recent rainfall can leave saturated soil, pooled runoff, and delayed channel response.");
    }
    if input.upstream_conditions_unknown {
        add(&mut factors, &mut score, "unknown_upstream", 14, "Unknown upstream weather is penalized because the basin, not the local viewpoint, drives flash-flood arrival.");
    }
    if input.hard_surface_or_burn_scar {
        add(&mut factors, &mut score, "fast_runoff_surface", 12, "Slickrock, pavement, hardpan, or burn scars convert rainfall into fast surface runoff.");
    }
    if input.saturated_ground {
        add(
            &mut factors,
            &mut score,
            "saturated_ground",
            10,
            "Saturated ground has less capacity to absorb another storm pulse.",
        );
    }
    if input.muddy_water {
        add(
            &mut factors,
            &mut score,
            "muddy_water",
            22,
            "Muddy or changing clarity can signal an upstream pulse before depth is obvious.",
        );
    }
    if input.rising_water {
        add(
            &mut factors,
            &mut score,
            "rising_water",
            34,
            "Rising water is direct hydrograph evidence, not a condition to test further.",
        );
    }
    if input.louder_flow {
        add(
            &mut factors,
            &mut score,
            "louder_flow",
            18,
            "Increasing sound can precede visible depth changes in confined terrain.",
        );
    }
    if input.foam_or_debris {
        add(
            &mut factors,
            &mut score,
            "foam_or_debris",
            32,
            "Foam, branches, rocks, or trash can be the leading edge of a flood wave.",
        );
    }
    if input.water_over_road {
        add(&mut factors, &mut score, "water_over_road", 26, "A low-water crossing is a temporary river; roadbed damage and depth are unreliable from a vehicle.");
    }
    if input.moving_water_over_road {
        add(
            &mut factors,
            &mut score,
            "moving_water_over_road",
            44,
            "Moving water over a road is not a depth puzzle; turn around.",
        );
    }
    if input.unclear_depth_with_flow {
        add(
            &mut factors,
            &mut score,
            "unclear_depth_with_flow",
            30,
            "Unclear depth plus flow hides road damage, current, and vehicle buoyancy risk.",
        );
    }
    if input.barriers_or_closure {
        add(
            &mut factors,
            &mut score,
            "barrier_or_closure",
            50,
            "Never drive or walk around flood barriers or closures.",
        );
    }
    if input.children_or_slow_group {
        add(
            &mut factors,
            &mut score,
            "slow_group",
            10,
            "A group moves at the speed of its slowest member during an exit.",
        );
    }
    if input.downstream_only_exit {
        add(
            &mut factors,
            &mut score,
            "downstream_only_exit",
            14,
            "An exit that follows the channel can keep the group inside the flood path.",
        );
    }
    if input.daylight_pressure {
        add(
            &mut factors,
            &mut score,
            "daylight_pressure",
            8,
            "Low daylight increases navigation and evacuation debt.",
        );
    }
    if is_road_context(input) && !input.vehicle_turnaround_space {
        add(
            &mut factors,
            &mut score,
            "limited_turnaround_space",
            8,
            "Road decisions should preserve a dry, safe turnaround before committing to a dip.",
        );
    }

    if input.barriers_or_closure {
        hard_stops.push("Barrier or closure present: do not pass it.".to_string());
    }
    if input.official_flash_flood_alert {
        hard_stops
            .push("Official flash-flood alert or ranger warning applies: route away.".to_string());
    }
    if input.moving_water_over_road {
        hard_stops.push("Moving water over road: turn around, do not cross.".to_string());
    }
    if input.unclear_depth_with_flow {
        hard_stops
            .push("Flow with unclear depth: do not treat the crossing as certifiable.".to_string());
    }
    if input.water_over_road && is_road_context(input) {
        hard_stops.push(
            "Water is over a low-water crossing: wait or turn around from dry ground.".to_string(),
        );
    }
    if is_confined(&input.geometry)
        && (input.rising_water
            || input.foam_or_debris
            || (input.muddy_water && (input.storms_visible_upstream || input.thunder)))
    {
        hard_stops.push(
            "Confined channel plus rising/muddy/debris water cue: exit to high ground now."
                .to_string(),
        );
    }
    if is_confined(&input.geometry)
        && matches!(
            input.high_ground_access,
            HighGroundAccess::None | HighGroundAccess::Unknown
        )
        && (input.storms_visible_upstream
            || input.storms_overhead
            || input.thunder
            || input.upstream_conditions_unknown)
    {
        hard_stops.push("Confined drainage with no reliable high-ground escape and storm uncertainty: do not enter.".to_string());
    }

    let action = if hard_stops
        .iter()
        .any(|h| h.contains("route away") || h.contains("Barrier") || h.contains("do not pass"))
    {
        Action::RouteAway
    } else if !hard_stops.is_empty() || score >= 95 {
        Action::TurnAround
    } else if score >= 55 {
        Action::Wait
    } else {
        Action::ProceedWithCaution
    };

    let mut cards = Vec::new();
    match action {
        Action::RouteAway => cards.push(ActionCard { title: "ROUTE AWAY".into(), body: "Do not enter the canyon, wash, dip, or closed road. Choose a different route outside the drainage and obey official closures.".into() }),
        Action::TurnAround => cards.push(ActionCard { title: "TURN AROUND".into(), body: "Leave before testing the water. Move away from the channel toward known high ground; do not continue downstream to see if it worsens.".into() }),
        Action::Wait => cards.push(ActionCard { title: "WAIT".into(), body: "Delay from safe high ground or a dry road approach. Recheck official alerts, upstream sky, thunder, and water clarity before any entry.".into() }),
        Action::ProceedWithCaution => cards.push(ActionCard { title: "PROCEED WITH CAUTION".into(), body: "No hard stop was detected, but this is not a safety certificate. Keep a no-negotiation turnaround cue and maintain immediate high-ground options.".into() }),
    }
    cards.push(ActionCard { title: "Water cue hard stops".into(), body: "Rising, muddy, louder, debris-laden, or road-covering water means stop, exit, or turn around—especially in narrows and at low-water crossings.".into() });
    cards.push(ActionCard { title: "Group script".into(), body: "We are not waiting to see if it gets worse; this drainage can rise faster than we can move. We are going to high ground now.".into() });
    cards.push(ActionCard { title: "Road crossing rule".into(), body: "Never drive around barriers and never drive or walk through moving flood water. Hidden road damage and buoyancy make depth guesses unreliable.".into() });

    let why = format!(
        "Score {score}: Arroyona combines upstream basin storm clues, runoff surfaces, channel confinement, escape debt, and direct water cues. Flash floods are drainage-system events; danger can arrive from rain outside the local view."
    );

    AnalysisReport {
        action,
        score,
        hard_stops,
        factors,
        cards,
        why,
        disclaimer: DISCLAIMER.to_string(),
    }
}
