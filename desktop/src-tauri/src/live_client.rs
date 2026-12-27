// Tact — Official Riot Live Client Data API (https://127.0.0.1:2999/liveclientdata/allgamedata)
// 100% ToS-compliant, local-only, zero Riot API calls, zero memory reading.
// Powers the single-monitor transparent HUD overlay, Live Game-State Build Adapter, and timing cues.
use crate::analysis::{clock, round_dec};
use crate::draft::{norm_champ, traits_of, BuildArchetype, DamageType};
use crate::plan::Focus;
use crate::riot::StaticData;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveFocusTrack {
    pub title: String,
    pub metric: String,
    pub current: f64,
    pub threshold: f64,
    pub op: String,
    pub passing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EarpieceNudge {
    pub severity: String, // "info" | "warn" | "good"
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveNextBuy {
    pub priority: String, // "high" | "medium"
    pub tag: String,      // e.g. "ANTI-HEAL", "ARMOR PEN", "SURVIVAL", "MAGIC RESIST"
    pub item: String,
    pub cost: i64,
    pub can_afford: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePlayerGold {
    pub champion: String,
    pub position: String,
    pub is_me: bool,
    pub item_gold: i64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub cs: i64,
    #[serde(default)]
    pub item_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LiveObjectives {
    pub ally_dragons: i64,
    pub enemy_dragons: i64,
    pub ally_grubs: i64,
    pub enemy_grubs: i64,
    pub ally_barons: i64,
    pub enemy_barons: i64,
    pub ally_towers: i64,
    pub enemy_towers: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soul_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTempo {
    pub label: String,
    pub favorable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveItemComponent {
    pub item_id: i64,
    pub name: String,
    pub cost: i64,
    pub owned: bool,
    pub can_afford: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveItemOption {
    pub item_id: i64,
    pub name: String,
    pub tag: String,      // "LIVE PIVOT" | "CORE SPIKE" | "ANTI-HEAL" | "ARMOR PEN" | "ANTI-DIVE" | "MAGIC RESIST" | "CC SURVIVAL"
    pub priority: String, // "high" | "medium" | "core"
    pub fit_score: i64,   // 0..=100
    pub total_cost: i64,
    pub gold_needed: i64, // remaining gold after owned components and current_gold
    pub can_afford: bool,
    pub reason: String,
    pub components: Vec<LiveItemComponent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveBootRec {
    pub item_id: i64,
    pub name: String,
    pub cost: i64,
    pub gold_needed: i64,
    pub can_afford: bool,
    pub owned: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveFedThreat {
    pub champion: String,
    pub kda: String,
    pub tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LiveThreatProfile {
    pub ad_pct: i64,
    pub ap_pct: i64,
    pub armor_items: usize,
    pub mr_items: usize,
    pub fed_threats: Vec<LiveFedThreat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveItemPlan {
    pub my_items: Vec<i64>,
    pub boot_rec: LiveBootRec,
    pub options: Vec<LiveItemOption>,
    pub enemy_profile: LiveThreatProfile,
    #[serde(default)]
    pub player_state: String, // "snowball" | "even" | "behind"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core_source: Option<String>, // e.g. "OP.GG" when champion-specific patch core is loaded
}

#[derive(Debug, Clone, Default)]
pub struct LiveCoreBuildHint {
    pub core_item_ids: Vec<i64>,
    pub boot_item_id: Option<i64>,
    pub source: String,
}

/// Extract champion-specific patch core item IDs and boots from an OP.GG matchup/champion summary.
pub fn extract_core_hint_from_opgg(opgg: &Value, static_data: &StaticData) -> Option<LiveCoreBuildHint> {
    let mut core_ids: Vec<i64> = Vec::new();
    let push_id = |list: &mut Vec<i64>, id: i64| {
        if id > 0 && !is_tier2_boot(id) && !is_trinket_or_consumable(id) && !list.contains(&id) {
            list.push(id);
        }
    };

    if let Some(builds) = opgg["coreBuilds"].as_array() {
        for b in builds.iter().take(2) {
            if let Some(ids) = b["itemIds"].as_array() {
                for v in ids {
                    if let Some(id) = v.as_i64() {
                        push_id(&mut core_ids, id);
                    }
                }
            }
            if let Some(names) = b["items"].as_array() {
                for n in names {
                    if let Some(name) = n.as_str() {
                        if let Some(id) = static_data.item_id_by_name(name) {
                            push_id(&mut core_ids, id);
                        }
                    }
                }
            }
        }
    }

    let boot_item_id = opgg["boots"]["itemIds"]
        .as_array()
        .and_then(|arr| arr.iter().find_map(|v| v.as_i64().filter(|&id| is_tier2_boot(id))))
        .or_else(|| {
            opgg["boots"]["items"]
                .as_array()
                .and_then(|arr| {
                    arr.iter().find_map(|n| {
                        n.as_str()
                            .and_then(|s| static_data.item_id_by_name(s))
                            .filter(|&id| is_tier2_boot(id))
                    })
                })
        });

    if core_ids.is_empty() && boot_item_id.is_none() {
        return None;
    }

    Some(LiveCoreBuildHint {
        core_item_ids: core_ids,
        boot_item_id,
        source: opgg["source"].as_str().unwrap_or("OP.GG").to_string(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveHudSnapshot {
    pub active: bool,
    pub is_mock: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mock_scenario: Option<String>,
    pub game_time_sec: f64,
    pub clock: String,
    pub game_mode: String,
    pub champion: String,
    pub role: String,
    pub level: i64,
    pub current_gold: i64,
    #[serde(default)]
    pub is_dead: bool,
    #[serde(default)]
    pub respawn_timer: f64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub cs: i64,
    pub cs_per_min: f64,
    pub projected_cs_10: Option<i64>,
    pub ward_score: f64,
    pub has_control_ward: bool,
    pub has_farsight: bool,
    pub has_yellow_trinket: bool,
    pub ally_item_gold: i64,
    pub enemy_item_gold: i64,
    pub team_gold_diff: i64,
    pub lane_gold_diff: Option<i64>,
    pub lane_opponent: Option<String>,
    pub my_completed_items: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opp_completed_items: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_spike_label: Option<String>,
    pub kill_streak: i64,
    pub shutdown_gold: i64,
    pub objectives: LiveObjectives,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo: Option<LiveTempo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub man_advantage: Option<String>,
    pub next_buy: Option<LiveNextBuy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_plan: Option<LiveItemPlan>,
    pub focuses: Vec<LiveFocusTrack>,
    pub nudges: Vec<EarpieceNudge>,
    pub allies: Vec<LivePlayerGold>,
    pub enemies: Vec<LivePlayerGold>,
}

fn live_http_client() -> Result<Client, String> {
    // Riot's local Live Client Data API on 127.0.0.1:2999 uses a self-signed localhost certificate.
    Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_millis(1200))
        .build()
        .map_err(|e| e.to_string())
}

fn norm_pos(p: &str) -> &'static str {
    match p.trim().to_uppercase().as_str() {
        "TOP" => "top",
        "JUNGLE" => "jungle",
        "MIDDLE" | "MID" => "mid",
        "BOTTOM" | "BOT" | "ADC" => "adc",
        "UTILITY" | "SUPPORT" => "support",
        _ => "",
    }
}

fn is_armor_item(id: i64) -> bool {
    matches!(
        id,
        3047 | // Plated Steelcaps
        3075 | // Thornmail
        3076 | // Bramble Vest
        3082 | // Warden's Mail
        3110 | // Frozen Heart
        3143 | // Randuin's Omen
        3068 | // Sunfire Aegis
        6662 | // Iceborn Gauntlet
        6665 | // Jak'Sho
        3742 | // Dead Man's Plate
        2502 | // Unending Despair
        3026 | // Guardian Angel
        3157 | // Zhonya's Hourglass
        6333   // Death's Dance
    )
}

fn is_mr_item(id: i64) -> bool {
    matches!(
        id,
        3111 | // Mercury's Treads
        3155 | // Hexdrinker
        3156 | // Maw of Malmortius
        3091 | // Wit's End
        3102 | // Banshee's Veil
        2504 | // Kaenic Rookern
        4401 | // Force of Nature
        3065 | // Spirit Visage
        6665 | // Jak'Sho
        3302 | // Terminus
        3139 | // Mercurial Scimitar
        3140 | // Quicksilver Sash
        3211 | // Spectre's Cowl
        1057   // Negatron Cloak
    )
}

fn is_tier2_boot(id: i64) -> bool {
    matches!(id, 3006 | 3047 | 3111 | 3020 | 3158 | 3009 | 3010 | 3013)
}

fn is_trinket_or_consumable(id: i64) -> bool {
    matches!(id, 2003 | 2031 | 2055 | 2138 | 2139 | 2140 | 3340 | 3363 | 3364)
}

fn has_any(ids: &[i64], targets: &[i64]) -> bool {
    ids.iter().any(|id| targets.contains(id))
}

struct ItemCatalogEntry {
    id: i64,
    name: &'static str,
    cost: i64,
    components: &'static [(i64, &'static str, i64)],
}

fn shorten_comp_name(name: &str) -> String {
    match name {
        "Executioner's Calling" => "Executioner's".to_string(),
        "Cloak of Agility" => "Cloak".to_string(),
        "Caulfield's Warhammer" => "Caulfield's".to_string(),
        "Quicksilver Sash" => "QSS".to_string(),
        "Vampiric Scepter" => "Vamp Scepter".to_string(),
        "Needlessly Large Rod" => "Large Rod".to_string(),
        "Seeker's Armguard" => "Seeker's".to_string(),
        "Hextech Alternator" => "Alternator".to_string(),
        "Negatron Cloak" => "Negatron".to_string(),
        "Amplifying Tome" => "Amp Tome".to_string(),
        other => other.to_string(),
    }
}

fn build_option(
    entry: ItemCatalogEntry,
    tag: &str,
    priority: &str,
    fit_score: i64,
    reason: String,
    my_item_ids: &[i64],
    current_gold: i64,
    static_data: &StaticData,
) -> LiveItemOption {
    let resolved_name = static_data.item_name(entry.id, entry.name);
    let resolved_cost = static_data.item_cost(entry.id, entry.cost);
    let dd_comps = static_data.item_components(entry.id);
    let raw_comps: Vec<(i64, String, i64)> = if !dd_comps.is_empty() {
        dd_comps
            .into_iter()
            .map(|(cid, cname, ccost)| (cid, shorten_comp_name(&cname), ccost))
            .collect()
    } else {
        entry
            .components
            .iter()
            .map(|&(cid, cname, ccost)| (cid, cname.to_string(), static_data.item_cost(cid, ccost)))
            .collect()
    };

    // Consume owned inventory IDs 1-to-1 so duplicate components (e.g., 2x Needlessly Large Rod)
    // are accurately subtracted rather than double-counted.
    let mut inv_pool: Vec<i64> = my_item_ids.to_vec();
    let mut owned_value = 0i64;
    let mut comps = Vec::with_capacity(raw_comps.len());
    for (cid, cname, ccost) in raw_comps {
        let owned = if let Some(pos) = inv_pool.iter().position(|&x| x == cid) {
            inv_pool.remove(pos);
            owned_value += ccost;
            true
        } else {
            false
        };
        comps.push(LiveItemComponent {
            item_id: cid,
            name: cname,
            cost: ccost,
            owned,
            can_afford: !owned && current_gold >= ccost,
        });
    }
    let remaining_price = (resolved_cost - owned_value).max(0);
    let gold_needed = (remaining_price - current_gold).max(0);
    LiveItemOption {
        item_id: entry.id,
        name: resolved_name,
        tag: tag.to_string(),
        priority: priority.to_string(),
        fit_score: fit_score.clamp(50, 99),
        total_cost: resolved_cost,
        gold_needed,
        can_afford: gold_needed == 0,
        reason,
        components: comps,
    }
}

/// Phase 2 In-Game Itemization Engine (default context wrapper for tests & offline fallback).
pub fn compute_live_item_plan(
    game_time: f64,
    my_champ: &str,
    my_role: &str,
    current_gold: i64,
    my_item_ids: &[i64],
    enemies: &[LivePlayerGold],
) -> LiveItemPlan {
    compute_live_item_plan_with_context(
        game_time,
        my_champ,
        my_role,
        current_gold,
        my_item_ids,
        enemies,
        &StaticData::default(),
        None,
        None,
        0,
        0,
        0,
    )
}

/// Phase 2.5 Full Adaptive Itemization Engine:
/// Combines live Data Dragon `item.json` recipes & prices, live OP.GG champion-specific patch core builds,
/// live gold/kill-weighted enemy threat profile, and snowball vs. behind scoring.
#[allow(clippy::too_many_arguments)]
pub fn compute_live_item_plan_with_context(
    game_time: f64,
    my_champ: &str,
    my_role: &str,
    current_gold: i64,
    my_item_ids: &[i64],
    enemies: &[LivePlayerGold],
    static_data: &StaticData,
    core_hint: Option<&LiveCoreBuildHint>,
    lane_gold_diff: Option<i64>,
    shutdown_gold: i64,
    kills: i64,
    deaths: i64,
) -> LiveItemPlan {
    let my_t = traits_of(my_champ);
    let is_adc = my_role == "adc";
    let player_state = if shutdown_gold >= 450
        || lane_gold_diff.unwrap_or(0) >= 900
        || kills >= deaths + 4
    {
        "snowball"
    } else if lane_gold_diff.unwrap_or(0) <= -700 || deaths >= kills + 3 {
        "behind"
    } else {
        "even"
    };

    let owns_anti_heal = has_any(my_item_ids, &[3123, 3033, 3916, 3165, 3076, 3075, 6609]);
    let owns_armor_pen = has_any(my_item_ids, &[3036, 3033, 3035, 3302, 6694, 3071]);
    let owns_mr_pen = has_any(my_item_ids, &[3135, 4630, 3137]);
    let owns_mr = has_any(my_item_ids, &[3155, 3156, 3091, 3102, 3111, 2504, 4401, 3302]);
    let owns_qss = has_any(my_item_ids, &[3140, 3139]);
    let owns_anti_dive = has_any(my_item_ids, &[3026, 3157, 3072, 6333]);
    let owns_t2_boots = my_item_ids.iter().any(|&id| is_tier2_boot(id));
    let owns_t1_boots = my_item_ids.contains(&1001);

    let avg_enemy_gold = if enemies.is_empty() {
        0
    } else {
        enemies.iter().map(|e| e.item_gold).sum::<i64>() / (enemies.len() as i64)
    };

    // 1. Live enemy danger weights (weighted by real item gold + kills, not just champion count)
    let mut ad_weight = 0.0_f64;
    let mut ap_weight = 0.0_f64;
    let mut armor_items = 0usize;
    let mut mr_items = 0usize;
    let mut enemy_ad_cnt = 0usize;
    let mut enemy_ap_cnt = 0usize;
    let mut enemy_hard_cc = 0usize;
    let mut enemy_shields = 0usize;
    let mut fed_healer: Option<&LivePlayerGold> = None;
    let mut fed_ap: Option<&LivePlayerGold> = None;
    let mut fed_ad_diver: Option<&LivePlayerGold> = None;
    let mut armor_stacker: Option<&LivePlayerGold> = None;
    let mut pick_cc_threat: Option<&LivePlayerGold> = None;
    let mut fed_threats: Vec<LiveFedThreat> = Vec::new();

    for e in enemies {
        let t = traits_of(&e.champion);
        let threat_w = 1.0 + (e.item_gold as f64 / 3200.0) + (e.kills as f64 * 0.35);
        match t.dmg {
            DamageType::Ad => {
                ad_weight += threat_w;
                enemy_ad_cnt += 1;
            }
            DamageType::Ap => {
                ap_weight += threat_w;
                enemy_ap_cnt += 1;
            }
            DamageType::Hybrid => {
                ad_weight += threat_w * 0.55;
                ap_weight += threat_w * 0.45;
                enemy_ad_cnt += 1;
                enemy_ap_cnt += 1;
            }
        }
        if t.hard_cc {
            enemy_hard_cc += 1;
        }
        if t.shielding {
            enemy_shields += 1;
        }

        let is_fed = e.kills >= 4
            || (e.kills >= 3 && e.deaths <= 2)
            || (e.item_gold - avg_enemy_gold >= 1200 && game_time >= 600.0);
        let armor_ct = e.item_ids.iter().filter(|&&id| is_armor_item(id)).count();
        let mr_ct = e.item_ids.iter().filter(|&&id| is_mr_item(id)).count();
        armor_items += armor_ct;
        mr_items += mr_ct;

        if armor_ct >= 2 && armor_stacker.is_none() {
            armor_stacker = Some(e);
            fed_threats.push(LiveFedThreat {
                champion: e.champion.clone(),
                kda: format!("{}/{}", e.kills, e.deaths),
                tag: format!("{armor_ct} Armor"),
            });
        }
        if t.healing && (is_fed || enemies.iter().filter(|x| traits_of(&x.champion).healing).count() >= 2) {
            if fed_healer.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_healer = Some(e);
            }
            if !fed_threats.iter().any(|ft| ft.champion == e.champion) {
                fed_threats.push(LiveFedThreat {
                    champion: e.champion.clone(),
                    kda: format!("{}/{}", e.kills, e.deaths),
                    tag: "Sustain".into(),
                });
            }
        }
        if t.dmg == DamageType::Ap && is_fed {
            if fed_ap.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_ap = Some(e);
            }
            if !fed_threats.iter().any(|ft| ft.champion == e.champion) {
                fed_threats.push(LiveFedThreat {
                    champion: e.champion.clone(),
                    kda: format!("{}/{}", e.kills, e.deaths),
                    tag: "Fed AP".into(),
                });
            }
        }
        if t.dive && t.dmg != DamageType::Ap && is_fed {
            if fed_ad_diver.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_ad_diver = Some(e);
            }
            if !fed_threats.iter().any(|ft| ft.champion == e.champion) {
                fed_threats.push(LiveFedThreat {
                    champion: e.champion.clone(),
                    kda: format!("{}/{}", e.kills, e.deaths),
                    tag: "AD Dive".into(),
                });
            }
        }
        if matches!(
            norm_champ(&e.champion).as_str(),
            "malzahar" | "lissandra" | "amumu" | "leona" | "ashe" | "morgana" | "twistedfate"
        ) && pick_cc_threat.is_none()
        {
            pick_cc_threat = Some(e);
        }
    }
    fed_threats.truncate(3);

    let total_w = ad_weight + ap_weight;
    let ad_pct = if total_w > 0.01 {
        ((ad_weight / total_w) * 100.0).round() as i64
    } else {
        50
    };
    let ap_pct = 100 - ad_pct;

    // 2. Live Tier-2 Boot Advisor (defensive override when behind or enemy heavily skewed; else OP.GG champion boot or archetype default)
    let ad_boot_thresh = if player_state == "behind" { 60 } else { 68 };
    let ap_boot_thresh = if player_state == "behind" { 58 } else { 62 };
    let (boot_id, boot_name_fb, boot_cost_fb, boot_reason) = if (ad_pct >= ad_boot_thresh || fed_ad_diver.is_some())
        && (enemy_ad_cnt >= 3 || fed_ad_diver.is_some() || player_state == "behind")
        && !matches!(my_t.archetype, BuildArchetype::ApCarry)
    {
        (
            3047,
            "Plated Steelcaps",
            1200,
            if let Some(d) = fed_ad_diver {
                format!("{} ({}/{}) AD dive + {}% AD threat", d.champion, d.kills, d.deaths, ad_pct)
            } else if player_state == "behind" {
                format!("Playing from behind vs {ad_pct}% AD — Steelcaps stabilize skirmishes")
            } else {
                format!("{ad_pct}% live AD danger — high auto-attack mitigation")
            },
        )
    } else if (ap_pct >= ap_boot_thresh || (enemy_hard_cc >= 3 && enemy_ap_cnt >= 2)) && !is_adc {
        (
            3111,
            "Mercury's Treads",
            1250,
            format!("{ap_pct}% AP threat + {enemy_hard_cc} hard CC — Tenacity + MR"),
        )
    } else if let Some(hint_boot) = core_hint.and_then(|h| h.boot_item_id) {
        let fb = match hint_boot {
            3006 => ("Berserker's Greaves", 1100),
            3047 => ("Plated Steelcaps", 1200),
            3111 => ("Mercury's Treads", 1250),
            3020 => ("Sorcerer's Shoes", 1100),
            3158 => ("Ionian Boots of Lucidity", 900),
            3009 => ("Boots of Swiftness", 1000),
            _ => ("Tier 2 Boots", 1100),
        };
        (
            hint_boot,
            fb.0,
            fb.1,
            format!("OP.GG top-performing boot on {my_champ} this patch"),
        )
    } else {
        match my_t.archetype {
            BuildArchetype::CritAdc | BuildArchetype::OnHitAdc => (
                3006,
                "Berserker's Greaves",
                1100,
                "Default attack-speed DPS spike for smooth kiting".to_string(),
            ),
            BuildArchetype::ApCarry => (
                3020,
                "Sorcerer's Shoes",
                1100,
                "Flat magic pen spike for squishy skirmishes".to_string(),
            ),
            BuildArchetype::Enchanter => (
                3158,
                "Ionian Boots of Lucidity",
                900,
                "Cheap ability haste + summoner spell cooldown".to_string(),
            ),
            _ => (
                3047,
                "Plated Steelcaps",
                1200,
                "Reliable skirmish armor against physical trades".to_string(),
            ),
        }
    };
    let boot_name = static_data.item_name(boot_id, boot_name_fb);
    let boot_cost = static_data.item_cost(boot_id, boot_cost_fb);
    let t1_boot_cost = static_data.item_cost(1001, 300);
    let boot_rem = if owns_t2_boots {
        0
    } else {
        (boot_cost - if owns_t1_boots { t1_boot_cost } else { 0 }).max(0)
    };
    let boot_needed = (boot_rem - current_gold).max(0);
    let boot_rec = LiveBootRec {
        item_id: boot_id,
        name: boot_name,
        cost: boot_cost,
        gold_needed: boot_needed,
        can_afford: !owns_t2_boots && boot_needed == 0,
        owned: owns_t2_boots,
        reason: boot_reason,
    };

    // 3. Build Top-3 Ranked Adaptive Item Options (never recommending an item already owned!)
    let mut options: Vec<LiveItemOption> = Vec::new();
    let push_unique = |list: &mut Vec<LiveItemOption>, opt: LiveItemOption| {
        if !my_item_ids.contains(&opt.item_id) && !list.iter().any(|x| x.item_id == opt.item_id) {
            list.push(opt);
        }
    };

    // Situational / Reactive Live Pivots
    if armor_items >= 2 && fed_healer.is_some() && !owns_armor_pen && my_t.dmg != DamageType::Ap {
        let healer = fed_healer.unwrap();
        push_unique(
            &mut options,
            build_option(
                ItemCatalogEntry {
                    id: 3033,
                    name: "Mortal Reminder",
                    cost: 3300,
                    components: &[
                        (3123, "Executioner's", 800),
                        (3035, "Last Whisper", 1450),
                        (1018, "Cloak", 600),
                    ],
                },
                "LIVE PIVOT",
                "high",
                97,
                format!(
                    "{armor_items} armor items live + {} ({}/{}) sustain — solves both in 1 slot.",
                    healer.champion, healer.kills, healer.deaths
                ),
                my_item_ids,
                current_gold,
                static_data,
            ),
        );
    } else if armor_items >= 2 && !owns_armor_pen && my_t.dmg != DamageType::Ap {
        let who = armor_stacker
            .map(|e| format!("{} stacking armor", e.champion))
            .unwrap_or_else(|| format!("{armor_items} enemy armor items"));
        let entry = match my_t.archetype {
            BuildArchetype::OnHitAdc => ItemCatalogEntry {
                id: 3302,
                name: "Terminus",
                cost: 3000,
                components: &[(1043, "Recurve Bow", 700), (1038, "B.F. Sword", 1300)],
            },
            BuildArchetype::LethalityAd => ItemCatalogEntry {
                id: 6694,
                name: "Serylda's Grudge",
                cost: 3000,
                components: &[(3035, "Last Whisper", 1450), (3133, "Caulfield's", 1050)],
            },
            BuildArchetype::AdBruiser => ItemCatalogEntry {
                id: 3071,
                name: "Black Cleaver",
                cost: 3000,
                components: &[(3044, "Phage", 1100), (3067, "Kindlegem", 800), (1037, "Pickaxe", 875)],
            },
            _ => ItemCatalogEntry {
                id: 3036,
                name: "Lord Dominik's Regards",
                cost: 3100,
                components: &[(3035, "Last Whisper", 1450), (1018, "Cloak", 600)],
            },
        };
        push_unique(
            &mut options,
            build_option(
                entry,
                "ARMOR PEN",
                "high",
                95,
                format!("{who} — % armor pen melts frontline before 4th item."),
                my_item_ids,
                current_gold,
                static_data,
            ),
        );
    } else if let Some(healer) = fed_healer {
        if !owns_anti_heal && game_time >= 420.0 {
            let entry = match my_t.archetype {
                BuildArchetype::ApCarry | BuildArchetype::Enchanter => ItemCatalogEntry {
                    id: 3165,
                    name: "Morellonomicon",
                    cost: 2850,
                    components: &[(3916, "Oblivion Orb", 800), (1026, "Blasting Wand", 850)],
                },
                BuildArchetype::Tank => ItemCatalogEntry {
                    id: 3075,
                    name: "Thornmail",
                    cost: 2450,
                    components: &[(3076, "Bramble Vest", 800), (1011, "Giant's Belt", 900)],
                },
                BuildArchetype::AdBruiser => ItemCatalogEntry {
                    id: 6609,
                    name: "Chempunk Chainsword",
                    cost: 3100,
                    components: &[(3123, "Executioner's", 800), (3133, "Caulfield's", 1050)],
                },
                _ => ItemCatalogEntry {
                    id: 3033,
                    name: "Mortal Reminder",
                    cost: 3300,
                    components: &[
                        (3123, "Executioner's", 800),
                        (3035, "Last Whisper", 1450),
                        (1018, "Cloak", 600),
                    ],
                },
            };
            push_unique(
                &mut options,
                build_option(
                    entry,
                    "ANTI-HEAL",
                    "high",
                    94,
                    format!(
                        "{} is {}/{} — sit on 800g Grievous component immediately.",
                        healer.champion, healer.kills, healer.deaths
                    ),
                    my_item_ids,
                    current_gold,
                    static_data,
                ),
            );
        }
    }

    if mr_items >= 2 && my_t.dmg == DamageType::Ap && !owns_mr_pen {
        push_unique(
            &mut options,
            build_option(
                ItemCatalogEntry {
                    id: 3135,
                    name: "Void Staff",
                    cost: 3000,
                    components: &[(4630, "Blighting Jewel", 1100), (1026, "Blasting Wand", 850)],
                },
                "MAGIC PEN",
                "high",
                94,
                format!("{mr_items} enemy MR items live — 40% magic pen unlocks burst."),
                my_item_ids,
                current_gold,
                static_data,
            ),
        );
    }

    if let Some(diver) = fed_ad_diver {
        if !owns_anti_dive && game_time >= 600.0 {
            let entry = match my_t.archetype {
                BuildArchetype::ApCarry | BuildArchetype::OnHitAdc => ItemCatalogEntry {
                    id: 3157,
                    name: "Zhonya's Hourglass",
                    cost: 3250,
                    components: &[(1058, "Large Rod", 1200), (2420, "Seeker's", 1600)],
                },
                BuildArchetype::AdBruiser => ItemCatalogEntry {
                    id: 6333,
                    name: "Death's Dance",
                    cost: 3300,
                    components: &[(3133, "Caulfield's", 1050), (1031, "Chain Vest", 800)],
                },
                _ => ItemCatalogEntry {
                    id: 3026,
                    name: "Guardian Angel",
                    cost: 3200,
                    components: &[(1038, "B.F. Sword", 1300), (1031, "Chain Vest", 800)],
                },
            };
            push_unique(
                &mut options,
                build_option(
                    entry,
                    "ANTI-DIVE",
                    "high",
                    92,
                    format!(
                        "{} is {}/{} ({}g) — armor + stasis/revive protects your shutdown.",
                        diver.champion, diver.kills, diver.deaths, diver.item_gold
                    ),
                    my_item_ids,
                    current_gold,
                    static_data,
                ),
            );
        }
    }

    if let Some(ap) = fed_ap {
        if !owns_mr && game_time >= 600.0 {
            let entry = match my_t.archetype {
                BuildArchetype::OnHitAdc => ItemCatalogEntry {
                    id: 3091,
                    name: "Wit's End",
                    cost: 2800,
                    components: &[(1043, "Recurve Bow", 700), (1057, "Negatron", 850)],
                },
                BuildArchetype::ApCarry => ItemCatalogEntry {
                    id: 3102,
                    name: "Banshee's Veil",
                    cost: 3000,
                    components: &[(1058, "Large Rod", 1200), (4632, "Verdant Barrier", 1600)],
                },
                BuildArchetype::Tank => ItemCatalogEntry {
                    id: 2504,
                    name: "Kaenic Rookern",
                    cost: 2900,
                    components: &[(3211, "Spectre's Cowl", 1250), (1057, "Negatron", 850)],
                },
                _ => ItemCatalogEntry {
                    id: 3156,
                    name: "Maw of Malmortius",
                    cost: 3100,
                    components: &[(3155, "Hexdrinker", 1300), (3133, "Caulfield's", 1050)],
                },
            };
            push_unique(
                &mut options,
                build_option(
                    entry,
                    "MAGIC RESIST",
                    "medium",
                    89,
                    format!(
                        "{} is {}/{} — lifeline/MR component stops AP one-shots.",
                        ap.champion, ap.kills, ap.deaths
                    ),
                    my_item_ids,
                    current_gold,
                    static_data,
                ),
            );
        }
    }

    if let Some(cc) = pick_cc_threat {
        if is_adc && !owns_qss && game_time >= 840.0 {
            push_unique(
                &mut options,
                build_option(
                    ItemCatalogEntry {
                        id: 3139,
                        name: "Mercurial Scimitar",
                        cost: 3200,
                        components: &[
                            (3140, "QSS", 1300),
                            (1037, "Pickaxe", 875),
                            (1053, "Vamp Scepter", 900),
                        ],
                    },
                    "CC SURVIVAL",
                    "medium",
                    86,
                    format!("{} lockdown can end Baron fights — grab 1300g QSS.", cc.champion),
                    my_item_ids,
                    current_gold,
                    static_data,
                ),
            );
        }
    }

    if enemy_shields >= 2 && matches!(my_t.archetype, BuildArchetype::LethalityAd) {
        push_unique(
            &mut options,
            build_option(
                ItemCatalogEntry {
                    id: 6695,
                    name: "Serpent's Fang",
                    cost: 2500,
                    components: &[(3134, "Serrated Dirk", 1000), (1037, "Pickaxe", 875)],
                },
                "ANTI-SHIELD",
                "medium",
                87,
                format!("{enemy_shields} enemy shield sources — cheap 2500g shield shred."),
                my_item_ids,
                current_gold,
                static_data,
            ),
        );
    }

    // Archetype Core Progression Pool (always fills up to 3 unowned choices)
    let core_pool: Vec<(ItemCatalogEntry, &str)> = match my_t.archetype {
        BuildArchetype::OnHitAdc => vec![
            (
                ItemCatalogEntry {
                    id: 6672,
                    name: "Kraken Slayer",
                    cost: 3000,
                    components: &[(1037, "Pickaxe", 875), (3051, "Hearthbound Axe", 1200)],
                },
                "1st-item skirmish DPS & waveclear spike.",
            ),
            (
                ItemCatalogEntry {
                    id: 3124,
                    name: "Guinsoo's Rageblade",
                    cost: 3000,
                    components: &[(1037, "Pickaxe", 875), (1043, "Recurve Bow", 700), (1052, "Amp Tome", 400)],
                },
                "Doubles on-hit procs in extended front-to-back fights.",
            ),
            (
                ItemCatalogEntry {
                    id: 3302,
                    name: "Terminus",
                    cost: 3000,
                    components: &[(1043, "Recurve Bow", 700), (1038, "B.F. Sword", 1300)],
                },
                "Dual armor/magic pen + ramping resists for late teamfights.",
            ),
            (
                ItemCatalogEntry {
                    id: 3153,
                    name: "Blade of the Ruined King",
                    cost: 3200,
                    components: &[(1053, "Vamp Scepter", 900), (1043, "Recurve Bow", 700), (1037, "Pickaxe", 875)],
                },
                "% current-HP shred + slow for kiting bruisers.",
            ),
        ],
        BuildArchetype::ApCarry => vec![
            (
                ItemCatalogEntry {
                    id: 6655,
                    name: "Luden's Companion",
                    cost: 2850,
                    components: &[(3802, "Lost Chapter", 1200), (3145, "Alternator", 1100)],
                },
                "Mana sustain + waveclear + burst poke spike.",
            ),
            (
                ItemCatalogEntry {
                    id: 4645,
                    name: "Shadowflame",
                    cost: 3200,
                    components: &[(1058, "Large Rod", 1200), (3145, "Alternator", 1100)],
                },
                "Flat magic pen + execute crits on low-HP targets.",
            ),
            (
                ItemCatalogEntry {
                    id: 3089,
                    name: "Rabadon's Deathcap",
                    cost: 3600,
                    components: &[(1058, "Large Rod", 1200)],
                },
                "Peak AP multiplier when ahead on gold.",
            ),
            (
                ItemCatalogEntry {
                    id: 3157,
                    name: "Zhonya's Hourglass",
                    cost: 3250,
                    components: &[(1058, "Large Rod", 1200), (2420, "Seeker's", 1600)],
                },
                "Stasis safety for mid-game objective fights.",
            ),
        ],
        BuildArchetype::Tank => vec![
            (
                ItemCatalogEntry {
                    id: 3068,
                    name: "Sunfire Aegis",
                    cost: 2700,
                    components: &[(6660, "Bami's Cinder", 900), (1031, "Chain Vest", 800)],
                },
                "Waveclear + melee skirmish burn.",
            ),
            (
                ItemCatalogEntry {
                    id: 6665,
                    name: "Jak'Sho, The Protean",
                    cost: 3200,
                    components: &[(1031, "Chain Vest", 800), (1057, "Negatron", 850), (1011, "Giant's Belt", 900)],
                },
                "Mixed Armor/MR scaling for long teamfights.",
            ),
            (
                ItemCatalogEntry {
                    id: 3110,
                    name: "Frozen Heart",
                    cost: 2500,
                    components: &[(3082, "Warden's Mail", 1000), (3024, "Glacial Buckler", 900)],
                },
                "Attack-speed slow aura shuts down enemy ADC.",
            ),
            (
                ItemCatalogEntry {
                    id: 2504,
                    name: "Kaenic Rookern",
                    cost: 2900,
                    components: &[(3211, "Spectre's Cowl", 1250), (1057, "Negatron", 850)],
                },
                "Massive magic shield against AP poke & burst.",
            ),
        ],
        BuildArchetype::AdBruiser => vec![
            (
                ItemCatalogEntry {
                    id: 3078,
                    name: "Trinity Force",
                    cost: 3333,
                    components: &[(3057, "Sheen", 900), (3044, "Phage", 1100), (3051, "Hearthbound Axe", 1200)],
                },
                "Spellblade burst + turret pressure spike.",
            ),
            (
                ItemCatalogEntry {
                    id: 3053,
                    name: "Sterak's Gage",
                    cost: 3200,
                    components: &[(1037, "Pickaxe", 875), (2021, "Tunneler", 1150)],
                },
                "Lifeline shield + tenacity for diving backlines.",
            ),
            (
                ItemCatalogEntry {
                    id: 6333,
                    name: "Death's Dance",
                    cost: 3300,
                    components: &[(3133, "Caulfield's", 1050), (1031, "Chain Vest", 800)],
                },
                "Bleed mitigation + reset heal in skirmishes.",
            ),
            (
                ItemCatalogEntry {
                    id: 3071,
                    name: "Black Cleaver",
                    cost: 3000,
                    components: &[(3044, "Phage", 1100), (3067, "Kindlegem", 800), (1037, "Pickaxe", 875)],
                },
                "Team-wide armor shred + movement speed.",
            ),
        ],
        _ => vec![
            (
                ItemCatalogEntry {
                    id: 3508,
                    name: "Essence Reaver",
                    cost: 2900,
                    components: &[(1038, "B.F. Sword", 1300), (3133, "Caulfield's", 1050), (1018, "Cloak", 600)],
                },
                "1st-item mana + haste + crit spike for non-stop trades.",
            ),
            (
                ItemCatalogEntry {
                    id: 6675,
                    name: "Navori Flickerblade",
                    cost: 2650,
                    components: &[(3086, "Zeal", 1200), (1042, "Dagger", 250)],
                },
                "2nd-item cooldown reset engine for constant mobility.",
            ),
            (
                ItemCatalogEntry {
                    id: 3031,
                    name: "Infinity Edge",
                    cost: 3450,
                    components: &[(1038, "B.F. Sword", 1300), (1037, "Pickaxe", 875), (1018, "Cloak", 600)],
                },
                "Peak crit damage multiplier when enemy armor is low.",
            ),
            (
                ItemCatalogEntry {
                    id: 3072,
                    name: "Bloodthirster",
                    cost: 3400,
                    components: &[(1038, "B.F. Sword", 1300), (1037, "Pickaxe", 875), (1053, "Vamp Scepter", 900)],
                },
                "Lifesteal overshield keeps you healthy between fights.",
            ),
            (
                ItemCatalogEntry {
                    id: 3026,
                    name: "Guardian Angel",
                    cost: 3200,
                    components: &[(1038, "B.F. Sword", 1300), (1031, "Chain Vest", 800)],
                },
                "Revive stopwatch insurance when carrying a big shutdown.",
            ),
        ],
    };

    // Champion-specific OP.GG patch core builds take priority over generic archetype defaults
    let core_source = core_hint
        .filter(|h| !h.core_item_ids.is_empty())
        .map(|h| h.source.clone());
    if let Some(hint) = core_hint {
        for (idx, &cid) in hint.core_item_ids.iter().enumerate() {
            let base_score = 92 - (idx as i64 * 3);
            let slot_lbl = match idx {
                0 => "1st",
                1 => "2nd",
                2 => "3rd",
                _ => "core",
            };
            push_unique(
                &mut options,
                build_option(
                    ItemCatalogEntry {
                        id: cid,
                        name: "Core Item",
                        cost: 3000,
                        components: &[],
                    },
                    if idx == 0 { "OP.GG CORE" } else { "CORE NEXT" },
                    "core",
                    base_score,
                    format!("Highest-winrate {slot_lbl} patch core item on {my_champ} ({}).", hint.source),
                    my_item_ids,
                    current_gold,
                    static_data,
                ),
            );
        }
    }

    for (idx, (entry, reason)) in core_pool.into_iter().enumerate() {
        let base_score = if core_source.is_some() {
            80 - (idx as i64 * 3)
        } else {
            90 - (idx as i64 * 3)
        };
        push_unique(
            &mut options,
            build_option(
                entry,
                if idx == 0 && core_source.is_none() { "CORE SPIKE" } else { "CORE NEXT" },
                "core",
                base_score,
                reason.to_string(),
                my_item_ids,
                current_gold,
                static_data,
            ),
        );
    }

    // Ahead vs. Behind adaptive scoring adjustments
    for opt in &mut options {
        if player_state == "snowball" {
            if shutdown_gold >= 600 && matches!(opt.item_id, 3026 | 3157 | 3072 | 6333) {
                opt.fit_score = (opt.fit_score + 5).min(99);
                if !opt.reason.contains("shutdown") && !opt.reason.contains("bounty") {
                    opt.reason = format!("{} Protects your {}g bounty.", opt.reason, shutdown_gold);
                }
            } else if matches!(opt.item_id, 3031 | 3089 | 4645) {
                opt.fit_score = (opt.fit_score + 3).min(99);
            }
        } else if player_state == "behind" {
            if matches!(opt.item_id, 3026 | 3156 | 3091 | 3071 | 3033 | 3036 | 3157 | 3102 | 2504) {
                opt.fit_score = (opt.fit_score + 4).min(99);
            } else if opt.total_cost >= 3400 && matches!(opt.item_id, 3031 | 3089 | 3072) {
                opt.fit_score = (opt.fit_score - 4).max(50);
            }
        }
    }

    options.sort_by(|a, b| b.fit_score.cmp(&a.fit_score).then_with(|| a.gold_needed.cmp(&b.gold_needed)));
    options.truncate(3);

    let my_items: Vec<i64> = my_item_ids
        .iter()
        .copied()
        .filter(|&id| id > 0 && !is_trinket_or_consumable(id))
        .take(6)
        .collect();

    LiveItemPlan {
        my_items,
        boot_rec,
        options,
        enemy_profile: LiveThreatProfile {
            ad_pct,
            ap_pct,
            armor_items,
            mr_items,
            fed_threats,
        },
        player_state: player_state.to_string(),
        core_source,
    }
}

/// Live Game-State Build Adapter: inspects *who is actually fed* and *what enemies actually bought*,
/// while suppressing reminders for items already present in the player's own inventory.
fn compute_live_next_buy(
    game_time: f64,
    my_champ: &str,
    my_role: &str,
    current_gold: i64,
    my_item_ids: &[i64],
    enemies: &[LivePlayerGold],
) -> Option<LiveNextBuy> {
    if game_time < 300.0 || enemies.is_empty() {
        return None;
    }

    let my_t = traits_of(my_champ);
    let is_adc = my_role == "adc";

    let owns_anti_heal = has_any(my_item_ids, &[3123, 3033, 3916, 3165, 3076, 3075, 6609]);
    let owns_armor_pen = has_any(my_item_ids, &[3036, 3033, 3035, 3302, 6694, 3071]);
    let owns_mr = has_any(my_item_ids, &[3155, 3156, 3091, 3102, 3111, 2504, 4401, 3302]);
    let owns_qss = has_any(my_item_ids, &[3140, 3139]);
    let owns_anti_dive = has_any(my_item_ids, &[3026, 3157, 3072, 3047]);

    let avg_enemy_gold = enemies.iter().map(|e| e.item_gold).sum::<i64>() / (enemies.len().max(1) as i64);

    // 1. Scan live enemy states
    let mut fed_healer: Option<&LivePlayerGold> = None;
    let mut fed_ap: Option<&LivePlayerGold> = None;
    let mut fed_ad_diver: Option<&LivePlayerGold> = None;
    let mut enemy_armor_items = 0usize;
    let mut armor_stacker: Option<&LivePlayerGold> = None;
    let mut pick_cc_threat: Option<&LivePlayerGold> = None;

    for e in enemies {
        let t = traits_of(&e.champion);
        let is_fed = e.kills >= 4 || (e.kills >= 3 && e.deaths <= 2) || (e.item_gold - avg_enemy_gold >= 1200 && game_time >= 600.0);
        let armor_ct = e.item_ids.iter().filter(|&&id| is_armor_item(id)).count();
        enemy_armor_items += armor_ct;
        if armor_ct >= 2 && armor_stacker.is_none() {
            armor_stacker = Some(e);
        }

        if t.healing && (is_fed || enemies.iter().filter(|x| traits_of(&x.champion).healing).count() >= 2) {
            if fed_healer.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_healer = Some(e);
            }
        }
        if t.dmg == DamageType::Ap && is_fed {
            if fed_ap.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_ap = Some(e);
            }
        }
        if t.dive && t.dmg != DamageType::Ap && is_fed {
            if fed_ad_diver.map(|cur| e.kills > cur.kills).unwrap_or(true) {
                fed_ad_diver = Some(e);
            }
        }
        if matches!(
            norm_champ(&e.champion).as_str(),
            "malzahar" | "lissandra" | "amumu" | "leona" | "ashe" | "morgana" | "twistedfate"
        ) {
            pick_cc_threat = Some(e);
        }
    }

    // Priority A: Combined Enemy Armor-Stacking + Fed Healer (Crit/Lethality → Mortal Reminder in 1 slot!)
    if enemy_armor_items >= 2 && fed_healer.is_some() && !owns_armor_pen && my_t.dmg != DamageType::Ap {
        let healer = fed_healer.unwrap();
        let (item, cost) = if owns_anti_heal {
            ("Finish Mortal Reminder", 2500)
        } else {
            ("Executioner's (800g) → Mortal Reminder", 800)
        };
        return Some(LiveNextBuy {
            priority: "high".into(),
            tag: "LIVE PIVOT".into(),
            item: item.into(),
            cost,
            can_afford: current_gold >= cost,
            reason: format!(
                "{} armor items live + {} ({}/{}) sustain — Mortal solves both in one slot.",
                enemy_armor_items, healer.champion, healer.kills, healer.deaths
            ),
        });
    }

    // Priority B: Enemies actually stacking armor in live inventory (>= 2 armor items, >= 11m)
    if enemy_armor_items >= 2 && game_time >= 660.0 && !owns_armor_pen && my_t.dmg != DamageType::Ap {
        let (item, cost) = match my_t.archetype {
            BuildArchetype::OnHitAdc => ("Terminus", 3000),
            BuildArchetype::LethalityAd => ("Serylda's Grudge", 3000),
            BuildArchetype::AdBruiser => ("Black Cleaver", 3000),
            _ => ("Last Whisper (1450g) → LDR", 1450),
        };
        let who = armor_stacker
            .map(|e| format!("{} is stacking armor", e.champion))
            .unwrap_or_else(|| format!("Enemy team built {enemy_armor_items} armor items"));
        return Some(LiveNextBuy {
            priority: "high".into(),
            tag: "ARMOR PEN".into(),
            item: item.into(),
            cost,
            can_afford: current_gold >= cost,
            reason: format!("{who} — prioritize % armor pen before 4th item."),
        });
    }

    // Priority C: Fed enemy healer and you don't own anti-heal yet
    if let Some(healer) = fed_healer {
        if !owns_anti_heal && game_time >= 480.0 {
            let (item, cost) = match my_t.archetype {
                BuildArchetype::ApCarry | BuildArchetype::Enchanter => ("Oblivion Orb", 800),
                BuildArchetype::Tank => ("Bramble Vest", 800),
                _ => ("Executioner's Calling", 800),
            };
            return Some(LiveNextBuy {
                priority: "high".into(),
                tag: "ANTI-HEAL".into(),
                item: item.into(),
                cost,
                can_afford: current_gold >= cost,
                reason: format!(
                    "{} is {}/{} — 800g Grievous Wounds pays for itself in the very next fight.",
                    healer.champion, healer.kills, healer.deaths
                ),
            });
        }
    }

    // Priority D: Fed AD Assassin / Diver threatening ADC
    if let Some(diver) = fed_ad_diver {
        if is_adc && !owns_anti_dive && game_time >= 720.0 {
            let (item, cost) = match my_t.archetype {
                BuildArchetype::OnHitAdc => ("Seeker's / Zhonya's or GA", 1600),
                _ => ("Guardian Angel / Plated Steelcaps", 1200),
            };
            return Some(LiveNextBuy {
                priority: "high".into(),
                tag: "ANTI-DIVE".into(),
                item: item.into(),
                cost,
                can_afford: current_gold >= cost,
                reason: format!(
                    "{} is {}/{} ({}g items) — hold mobility and add an armor/revive buffer.",
                    diver.champion, diver.kills, diver.deaths, diver.item_gold
                ),
            });
        }
    }

    // Priority E: Fed AP Carry and you don't own MR yet
    if let Some(ap) = fed_ap {
        if !owns_mr && game_time >= 720.0 {
            let (item, cost) = match my_t.archetype {
                BuildArchetype::OnHitAdc => ("Negatron (850g) → Wit's End", 850),
                BuildArchetype::ApCarry => ("Verdant Barrier → Banshee's", 1600),
                _ => ("Hexdrinker (1300g) → Maw", 1300),
            };
            return Some(LiveNextBuy {
                priority: "medium".into(),
                tag: "MAGIC RESIST".into(),
                item: item.into(),
                cost,
                can_afford: current_gold >= cost,
                reason: format!(
                    "{} is {}/{} — a single MR component stops AP burst one-shots.",
                    ap.champion, ap.kills, ap.deaths
                ),
            });
        }
    }

    // Priority F: Mid-game suppression/pick CC threat for ADC
    if let Some(cc) = pick_cc_threat {
        if is_adc && !owns_qss && game_time >= 960.0 {
            return Some(LiveNextBuy {
                priority: "medium".into(),
                tag: "CC SURVIVAL".into(),
                item: "Quicksilver Sash (1300g)".into(),
                cost: 1300,
                can_afford: current_gold >= 1300,
                reason: format!(
                    "{} pick CC can end objective fights — sit on QSS after 2 core items.",
                    cc.champion
                ),
            });
        }
    }

    None
}

pub async fn poll_live_game(
    static_data: &StaticData,
    active_focuses: &[Focus],
    core_hint: Option<&LiveCoreBuildHint>,
) -> Option<LiveHudSnapshot> {
    let client = live_http_client().ok()?;
    let resp = client
        .get("https://127.0.0.1:2999/liveclientdata/allgamedata")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data: Value = resp.json().await.ok()?;
    parse_live_payload_with_hint(&data, static_data, active_focuses, core_hint)
}

pub fn parse_live_payload(
    data: &Value,
    static_data: &StaticData,
    active_focuses: &[Focus],
) -> Option<LiveHudSnapshot> {
    parse_live_payload_with_hint(data, static_data, active_focuses, None)
}

pub fn parse_live_payload_with_hint(
    data: &Value,
    static_data: &StaticData,
    active_focuses: &[Focus],
    core_hint: Option<&LiveCoreBuildHint>,
) -> Option<LiveHudSnapshot> {
    let game_time = data["gameData"]["gameTime"].as_f64().unwrap_or(0.0);
    let game_mode = data["gameData"]["gameMode"]
        .as_str()
        .unwrap_or("CLASSIC")
        .to_string();
    let active = &data["activePlayer"];
    let my_name = active["riotIdGameName"]
        .as_str()
        .or_else(|| active["summonerName"].as_str())
        .unwrap_or("");
    let my_riot_id = active["riotId"].as_str().unwrap_or("");
    let level = active["level"].as_i64().unwrap_or(1);
    let current_gold = active["currentGold"].as_f64().unwrap_or(0.0).round() as i64;

    let players = data["allPlayers"].as_array()?;
    let me_row = players.iter().find(|p| {
        let p_rid = p["riotId"].as_str().unwrap_or("");
        let p_name = p["riotIdGameName"]
            .as_str()
            .or_else(|| p["summonerName"].as_str())
            .unwrap_or("");
        (!my_riot_id.is_empty() && p_rid.eq_ignore_ascii_case(my_riot_id))
            || (!my_name.is_empty() && p_name.eq_ignore_ascii_case(my_name))
    })?;

    let my_team = me_row["team"].as_str().unwrap_or("ORDER");
    let my_champ = me_row["championName"]
        .as_str()
        .unwrap_or("Unknown")
        .to_string();
    let my_role = norm_pos(me_row["position"].as_str().unwrap_or("")).to_string();

    let item_value_of = |p: &Value| -> (i64, Vec<i64>, i64) {
        let mut ids = Vec::new();
        let mut completed = 0i64;
        let total = p["items"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|it| {
                        let id_num = it["itemID"].as_i64().unwrap_or(0);
                        if id_num > 0 {
                            ids.push(id_num);
                        }
                        let id = id_num.to_string();
                        let price = it["price"].as_i64().unwrap_or(0);
                        let count = it["count"].as_i64().unwrap_or(1).max(1);
                        let unit = static_data.item_gold.get(&id).copied().unwrap_or(price);
                        if unit >= 2200 {
                            completed += count;
                        }
                        unit * count
                    })
                    .sum()
            })
            .unwrap_or(0);
        (total, ids, completed)
    };

    let mut allies = Vec::new();
    let mut enemies = Vec::new();
    let mut ally_names: Vec<String> = Vec::new();
    let mut enemy_names: Vec<String> = Vec::new();
    let mut ally_gold = 0i64;
    let mut enemy_gold = 0i64;
    let mut my_item_gold = 0i64;
    let mut my_completed_items = 0i64;
    let mut my_item_ids: Vec<i64> = Vec::new();
    let mut my_is_dead = false;
    let mut my_respawn_timer = 0.0_f64;
    let mut lane_opp_gold: Option<i64> = None;
    let mut lane_opp_name: Option<String> = None;
    let mut opp_completed_items: Option<i64> = None;
    let mut alive_allies = 0usize;
    let mut alive_enemies = 0usize;
    let mut min_enemy_respawn: Option<f64> = None;
    let mut min_ally_respawn: Option<f64> = None;
    let mut control_ward_stack = 0i64;

    for p in players {
        let team = p["team"].as_str().unwrap_or("");
        let pos = norm_pos(p["position"].as_str().unwrap_or("")).to_string();
        let champ = p["championName"].as_str().unwrap_or("?").to_string();
        let is_dead = p["isDead"].as_bool().unwrap_or(false);
        let respawn = p["respawnTimer"].as_f64().unwrap_or(0.0);
        let (ig, ids, completed) = item_value_of(p);
        let sc = &p["scores"];
        let is_me = std::ptr::eq(p, me_row);
        let p_names: Vec<String> = [
            p["riotIdGameName"].as_str(),
            p["summonerName"].as_str(),
            p["riotId"].as_str(),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect();

        if is_me {
            my_item_gold = ig;
            my_completed_items = completed;
            my_item_ids = ids.clone();
            my_is_dead = is_dead;
            my_respawn_timer = respawn;
            if let Some(items) = p["items"].as_array() {
                for it in items {
                    if it["itemID"].as_i64() == Some(2055) {
                        control_ward_stack += it["count"].as_i64().unwrap_or(1).max(1);
                    }
                }
            }
        }
        let row = LivePlayerGold {
            champion: champ.clone(),
            position: pos.clone(),
            is_me,
            item_gold: ig,
            kills: sc["kills"].as_i64().unwrap_or(0),
            deaths: sc["deaths"].as_i64().unwrap_or(0),
            assists: sc["assists"].as_i64().unwrap_or(0),
            cs: sc["creepScore"].as_i64().unwrap_or(0),
            item_ids: ids,
        };
        if team == my_team {
            ally_gold += ig;
            ally_names.extend(p_names);
            if !is_dead {
                alive_allies += 1;
            } else if respawn >= 4.0 {
                min_ally_respawn = Some(match min_ally_respawn {
                    Some(cur) => cur.min(respawn),
                    None => respawn,
                });
            }
            allies.push(row);
        } else {
            enemy_gold += ig;
            enemy_names.extend(p_names);
            if !is_dead {
                alive_enemies += 1;
            } else if respawn >= 4.0 {
                min_enemy_respawn = Some(match min_enemy_respawn {
                    Some(cur) => cur.min(respawn),
                    None => respawn,
                });
            }
            if !my_role.is_empty() && pos == my_role {
                lane_opp_gold = Some(ig);
                lane_opp_name = Some(champ);
                opp_completed_items = Some(completed);
            }
            enemies.push(row);
        }
    }

    let tempo = if enemies.len() >= 2 && alive_allies > alive_enemies {
        min_enemy_respawn.map(|sec| LiveTempo {
            label: format!("{alive_allies}v{alive_enemies} · {}s", sec.round() as i64),
            favorable: true,
        })
    } else if allies.len() >= 2 && alive_enemies > alive_allies {
        min_ally_respawn.map(|sec| LiveTempo {
            label: format!("{alive_allies}v{alive_enemies} · {}s", sec.round() as i64),
            favorable: false,
        })
    } else {
        None
    };
    let man_advantage = tempo.as_ref().filter(|t| t.favorable).map(|t| t.label.clone());

    let item_spike_label = opp_completed_items.and_then(|opp| {
        if my_completed_items > 0 || opp > 0 {
            Some(format!("{my_completed_items}v{opp}"))
        } else {
            None
        }
    });

    let scores = &me_row["scores"];
    let kills = scores["kills"].as_i64().unwrap_or(0);
    let deaths = scores["deaths"].as_i64().unwrap_or(0);
    let assists = scores["assists"].as_i64().unwrap_or(0);
    let cs = scores["creepScore"].as_i64().unwrap_or(0);
    let ward_score = round_dec(scores["wardScore"].as_f64().unwrap_or(0.0), 1);
    let mins = (game_time / 60.0).max(0.25);
    let cs_per_min = if game_time >= 100.0 {
        round_dec(cs as f64 / mins, 1)
    } else {
        0.0
    };
    let projected_cs_10 = if game_time >= 180.0 && game_time <= 600.0 {
        Some(((cs as f64 / (game_time - 90.0).max(60.0)) * 510.0).round() as i64)
    } else {
        None
    };

    let has_control_ward = control_ward_stack > 0 || my_item_ids.contains(&2055);
    let has_farsight = my_item_ids.contains(&3363);
    let has_yellow_trinket = my_item_ids.contains(&3340);

    let lane_gold_diff = lane_opp_gold.map(|og| (my_item_gold + current_gold) - og);
    let team_gold_diff = ally_gold - enemy_gold;

    // Scan live match events for exact early/mid deaths, unbroken kill streak, and objective counts.
    let mut ev_early_deaths = 0i64;
    let mut ev_mid_deaths = 0i64;
    let mut has_kill_events = false;
    let mut kill_streak = 0i64;
    let mut objectives = LiveObjectives::default();

    let me_summoner = me_row["summonerName"].as_str().unwrap_or("");
    let me_game_name = me_row["riotIdGameName"].as_str().unwrap_or(my_name);
    let is_me_name = |name: &str| -> bool {
        !name.is_empty()
            && ((!me_game_name.is_empty() && name.eq_ignore_ascii_case(me_game_name))
                || (!me_summoner.is_empty() && name.eq_ignore_ascii_case(me_summoner))
                || (!my_riot_id.is_empty() && name.eq_ignore_ascii_case(my_riot_id)))
    };
    let is_ally_killer = |name: &str| -> Option<bool> {
        let lower = name.trim().to_lowercase();
        if lower.is_empty() {
            return None;
        }
        if ally_names.iter().any(|n| n == &lower) {
            Some(true)
        } else if enemy_names.iter().any(|n| n == &lower) {
            Some(false)
        } else {
            None
        }
    };

    if let Some(evs) = data["events"]["Events"].as_array() {
        for ev in evs {
            let kind = ev["EventName"].as_str().unwrap_or("");
            match kind {
                "ChampionKill" => {
                    has_kill_events = true;
                    let killer = ev["KillerName"].as_str().unwrap_or("");
                    let victim = ev["VictimName"].as_str().unwrap_or("");
                    if is_me_name(killer) {
                        kill_streak += 1;
                    }
                    if is_me_name(victim) {
                        kill_streak = 0;
                        let t = ev["EventTime"].as_f64().unwrap_or(0.0);
                        if t <= 840.0 {
                            ev_early_deaths += 1;
                        } else if t <= 1500.0 {
                            ev_mid_deaths += 1;
                        }
                    }
                }
                "DragonKill" => {
                    if let Some(ally) = is_ally_killer(ev["KillerName"].as_str().unwrap_or("")) {
                        if ally {
                            objectives.ally_dragons += 1;
                        } else {
                            objectives.enemy_dragons += 1;
                        }
                    }
                }
                "HordeKill" => {
                    if let Some(ally) = is_ally_killer(ev["KillerName"].as_str().unwrap_or("")) {
                        if ally {
                            objectives.ally_grubs += 1;
                        } else {
                            objectives.enemy_grubs += 1;
                        }
                    }
                }
                "BaronKill" => {
                    if let Some(ally) = is_ally_killer(ev["KillerName"].as_str().unwrap_or("")) {
                        if ally {
                            objectives.ally_barons += 1;
                        } else {
                            objectives.enemy_barons += 1;
                        }
                    }
                }
                "TurretKilled" => {
                    let turret = ev["TurretKilled"].as_str().unwrap_or("");
                    if let Some(ally) = is_ally_killer(ev["KillerName"].as_str().unwrap_or("")) {
                        if ally {
                            objectives.ally_towers += 1;
                        } else {
                            objectives.enemy_towers += 1;
                        }
                    } else if turret.contains("_T1_") {
                        // Blue (ORDER) turret destroyed by CHAOS
                        if my_team == "CHAOS" {
                            objectives.ally_towers += 1;
                        } else {
                            objectives.enemy_towers += 1;
                        }
                    } else if turret.contains("_T2_") {
                        // Red (CHAOS) turret destroyed by ORDER
                        if my_team == "ORDER" {
                            objectives.ally_towers += 1;
                        } else {
                            objectives.enemy_towers += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    objectives.soul_status = if objectives.ally_dragons >= 4 {
        Some("ALLY SOUL".into())
    } else if objectives.enemy_dragons >= 4 {
        Some("ENEMY SOUL".into())
    } else if objectives.ally_dragons == 3 {
        Some("SOUL PT".into())
    } else if objectives.enemy_dragons == 3 {
        Some("ENEMY SOUL PT".into())
    } else {
        None
    };

    let shutdown_gold = match kill_streak {
        0..=2 => 0,
        3 => 450,
        4 => 600,
        5 => 700,
        6 => 800,
        _ => 1000,
    };

    let early_deaths_live = if has_kill_events || game_time > 840.0 {
        if has_kill_events { ev_early_deaths } else { deaths }
    } else {
        deaths
    };
    let mid_deaths_live = if has_kill_events { ev_mid_deaths } else { deaths };

    // Live focus tracking (keep user's adopted focuses visible throughout the match!)
    let mut focuses = Vec::new();
    for f in active_focuses.iter().filter(|x| x.status == "active") {
        let cur = match f.metric.as_str() {
            "deaths" => Some(deaths as f64),
            "early_deaths" => Some(early_deaths_live as f64),
            "mid_deaths" if game_time > 840.0 => Some(mid_deaths_live as f64),
            "cs_per_min" => Some(cs_per_min),
            "cs_at_10" if game_time <= 660.0 => Some(cs as f64),
            "gold_diff_15" => lane_gold_diff.map(|g| g as f64),
            "vision_per_min" => Some(round_dec(ward_score / mins, 2)),
            "control_wards" => Some(control_ward_stack as f64),
            _ => None,
        };
        if let Some(val) = cur {
            let passing = if f.op == ">=" {
                val >= f.threshold
            } else {
                val <= f.threshold
            };
            focuses.push(LiveFocusTrack {
                title: f.title.clone(),
                metric: f.metric.clone(),
                current: val,
                threshold: f.threshold,
                op: f.op.clone(),
                passing,
            });
        }
    }

    let next_buy = compute_live_next_buy(
        game_time,
        &my_champ,
        &my_role,
        current_gold,
        &my_item_ids,
        &enemies,
    );
    let item_plan = Some(compute_live_item_plan_with_context(
        game_time,
        &my_champ,
        &my_role,
        current_gold,
        &my_item_ids,
        &enemies,
        static_data,
        core_hint,
        lane_gold_diff,
        shutdown_gold,
        kills,
        deaths,
    ));

    let nudges = build_earpiece_nudges(
        game_time,
        &my_role,
        level,
        current_gold,
        kills,
        deaths,
        cs_per_min,
        has_control_ward,
        has_farsight,
        has_yellow_trinket,
        lane_gold_diff,
    );

    Some(LiveHudSnapshot {
        active: true,
        is_mock: false,
        mock_scenario: None,
        game_time_sec: game_time,
        clock: clock((game_time * 1000.0) as i64),
        game_mode,
        champion: my_champ,
        role: my_role,
        level,
        current_gold,
        is_dead: my_is_dead,
        respawn_timer: round_dec(my_respawn_timer, 1),
        kills,
        deaths,
        assists,
        cs,
        cs_per_min,
        projected_cs_10,
        ward_score,
        has_control_ward,
        has_farsight,
        has_yellow_trinket,
        ally_item_gold: ally_gold,
        enemy_item_gold: enemy_gold,
        team_gold_diff,
        lane_gold_diff,
        lane_opponent: lane_opp_name,
        my_completed_items,
        opp_completed_items,
        item_spike_label,
        kill_streak,
        shutdown_gold,
        objectives,
        tempo,
        man_advantage,
        next_buy,
        item_plan,
        focuses,
        nudges,
        allies,
        enemies,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_earpiece_nudges(
    game_time: f64,
    role: &str,
    level: i64,
    current_gold: i64,
    kills: i64,
    deaths: i64,
    cs_per_min: f64,
    has_control_ward: bool,
    has_farsight: bool,
    has_yellow_trinket: bool,
    lane_gold_diff: Option<i64>,
) -> Vec<EarpieceNudge> {
    let mut out = Vec::new();

    if (160.0..=215.0).contains(&game_time) {
        out.push(EarpieceNudge {
            severity: "warn".into(),
            title: "First jungle clear window".into(),
            body: "Enemy jungler finishes full clear around 3:15–3:30. Drop river/tri-bush ward before shoving.".into(),
        });
    }

    if game_time >= 480.0 && game_time <= 1500.0 && !has_control_ward && current_gold >= 75 {
        out.push(EarpieceNudge {
            severity: "info".into(),
            title: "Control ward reminder".into(),
            body: "Grab a 75g Control Ward on your next recall for river or objective setup.".into(),
        });
    }

    if role == "adc" && level >= 9 && game_time >= 840.0 && has_yellow_trinket && !has_farsight {
        out.push(EarpieceNudge {
            severity: "warn".into(),
            title: "Swap to Farsight (Blue)".into(),
            body: "Past 14:00 & Lv 9 — swap Yellow Trinket to Blue so you never face-check dark river bushes.".into(),
        });
    }

    if current_gold >= 1350 && game_time >= 300.0 {
        out.push(EarpieceNudge {
            severity: "info".into(),
            title: format!("Recall window ({}g in bag)", current_gold),
            body: "Crash the next wave and spend gold before contesting river or dragon.".into(),
        });
    }

    if game_time >= 840.0 && game_time <= 1500.0 && lane_gold_diff.unwrap_or(0) >= 800 && kills >= 3 && deaths <= 2 {
        out.push(EarpieceNudge {
            severity: "good".into(),
            title: "Protect your lead".into(),
            body: "You're ahead with a bounty — shove mid wave first, rotate with support, avoid solo sidelane face-checks.".into(),
        });
    }

    if game_time >= 600.0 && role != "support" && cs_per_min > 0.0 && cs_per_min < 6.0 {
        out.push(EarpieceNudge {
            severity: "warn".into(),
            title: "CS pace slipping".into(),
            body: format!("Currently {cs_per_min:.1} CS/m — catch mid waves cleanly between skirmishes."),
        });
    }

    if game_time >= 1500.0 && deaths >= 4 {
        out.push(EarpieceNudge {
            severity: "warn".into(),
            title: "Late-game death timers".into(),
            body: "One pick loses Baron or game — stay behind frontline and wait for key enemy CC.".into(),
        });
    }

    out.truncate(2);
    out
}

/// Generates realistic mock HUD snapshots for instant single-monitor testing without launching League.
pub fn mock_snapshot(scenario: &str) -> LiveHudSnapshot {
    match scenario {
        "tanks" => {
            let enemies = vec![
                LivePlayerGold {
                    champion: "Ornn".into(),
                    position: "top".into(),
                    is_me: false,
                    item_gold: 6400,
                    kills: 2,
                    deaths: 1,
                    assists: 6,
                    cs: 158,
                    item_ids: vec![3047, 3068, 3075], // Steelcaps + Sunfire + Thornmail
                },
                LivePlayerGold {
                    champion: "Amumu".into(),
                    position: "jungle".into(),
                    is_me: false,
                    item_gold: 5600,
                    kills: 3,
                    deaths: 2,
                    assists: 8,
                    cs: 122,
                    item_ids: vec![3047, 3110], // Steelcaps + Frozen Heart
                },
                LivePlayerGold {
                    champion: "Soraka".into(),
                    position: "support".into(),
                    is_me: false,
                    item_gold: 4200,
                    kills: 0,
                    deaths: 1,
                    assists: 11,
                    cs: 18,
                    item_ids: vec![3504],
                },
                LivePlayerGold {
                    champion: "Jinx".into(),
                    position: "adc".into(),
                    is_me: false,
                    item_gold: 6100,
                    kills: 4,
                    deaths: 3,
                    assists: 4,
                    cs: 162,
                    item_ids: vec![3006, 3031],
                },
            ];
            let my_items = &[3508, 6675, 3006, 3123];
            let next_buy = compute_live_next_buy(1140.0, "Lucian", "adc", 1650, my_items, &enemies);
            let item_plan = Some(compute_live_item_plan(1140.0, "Lucian", "adc", 1650, my_items, &enemies));
            LiveHudSnapshot {
                active: true,
                is_mock: true,
                mock_scenario: Some("tanks".into()),
                game_time_sec: 1140.0,
                clock: "19:00".into(),
                game_mode: "CLASSIC".into(),
                champion: "Lucian".into(),
                role: "adc".into(),
                level: 11,
                current_gold: 1650,
                is_dead: true,
                respawn_timer: 24.0,
                kills: 4,
                deaths: 2,
                assists: 5,
                cs: 156,
                cs_per_min: 8.2,
                projected_cs_10: None,
                ward_score: 16.0,
                has_control_ward: true,
                has_farsight: true,
                has_yellow_trinket: false,
                ally_item_gold: 29400,
                enemy_item_gold: 28900,
                team_gold_diff: 500,
                lane_gold_diff: Some(850),
                lane_opponent: Some("Jinx".into()),
                my_completed_items: 2,
                opp_completed_items: Some(2),
                item_spike_label: Some("2v2".into()),
                kill_streak: 2,
                shutdown_gold: 0,
                objectives: LiveObjectives {
                    ally_dragons: 2,
                    enemy_dragons: 1,
                    ally_grubs: 3,
                    enemy_grubs: 3,
                    ally_barons: 0,
                    enemy_barons: 0,
                    ally_towers: 3,
                    enemy_towers: 2,
                    soul_status: None,
                },
                tempo: Some(LiveTempo {
                    label: "4v5 · 16s".into(),
                    favorable: false,
                }),
                man_advantage: None,
                next_buy,
                item_plan,
                focuses: vec![
                    LiveFocusTrack { title: "Buy control wards".into(), metric: "control_wards".into(), current: 1.0, threshold: 2.0, op: ">=".into(), passing: false },
                    LiveFocusTrack { title: "Survive early game".into(), metric: "early_deaths".into(), current: 1.0, threshold: 1.0, op: "<=".into(), passing: true },
                ],
                nudges: vec![EarpieceNudge {
                    severity: "info".into(),
                    title: "Recall window (1650g in bag)".into(),
                    body: "Crash mid wave and finish armor pen + anti-heal before 3rd Dragon spawns.".into(),
                }],
                allies: vec![],
                enemies,
            }
        }
        "farsight" => {
            let enemies = vec![LivePlayerGold {
                champion: "Aatrox".into(),
                position: "top".into(),
                is_me: false,
                item_gold: 5400,
                kills: 5,
                deaths: 1,
                assists: 2,
                cs: 124,
                item_ids: vec![3047, 6610],
            }];
            let my_items = &[3508, 3006];
            let next_buy = compute_live_next_buy(875.0, "Lucian", "adc", 1150, my_items, &enemies);
            let item_plan = Some(compute_live_item_plan(875.0, "Lucian", "adc", 1150, my_items, &enemies));
            LiveHudSnapshot {
                active: true,
                is_mock: true,
                mock_scenario: Some("farsight".into()),
                game_time_sec: 875.0,
                clock: "14:35".into(),
                game_mode: "CLASSIC".into(),
                champion: "Lucian".into(),
                role: "adc".into(),
                level: 9,
                current_gold: 1150,
                is_dead: false,
                respawn_timer: 0.0,
                kills: 3,
                deaths: 1,
                assists: 4,
                cs: 114,
                cs_per_min: 7.8,
                projected_cs_10: None,
                ward_score: 11.5,
                has_control_ward: false,
                has_farsight: false,
                has_yellow_trinket: true,
                ally_item_gold: 21500,
                enemy_item_gold: 20400,
                team_gold_diff: 1100,
                lane_gold_diff: Some(920),
                lane_opponent: Some("Smolder".into()),
                my_completed_items: 1,
                opp_completed_items: Some(1),
                item_spike_label: Some("1v1".into()),
                kill_streak: 3,
                shutdown_gold: 450,
                objectives: LiveObjectives {
                    ally_dragons: 1,
                    enemy_dragons: 1,
                    ally_grubs: 4,
                    enemy_grubs: 2,
                    ally_barons: 0,
                    enemy_barons: 0,
                    ally_towers: 1,
                    enemy_towers: 0,
                    soul_status: None,
                },
                tempo: None,
                man_advantage: None,
                next_buy,
                item_plan,
                focuses: vec![
                    LiveFocusTrack { title: "Buy control wards".into(), metric: "control_wards".into(), current: 0.0, threshold: 2.0, op: ">=".into(), passing: false },
                    LiveFocusTrack { title: "Survive early game".into(), metric: "early_deaths".into(), current: 1.0, threshold: 1.0, op: "<=".into(), passing: true },
                ],
                nudges: build_earpiece_nudges(875.0, "adc", 9, 1150, 3, 1, 7.8, false, false, true, Some(920)),
                allies: vec![],
                enemies,
            }
        }
        _ => {
            // Default "ahead": fed enemy Zed assassin threatening a snowballing ADC
            let enemies = vec![
                LivePlayerGold {
                    champion: "Zed".into(),
                    position: "mid".into(),
                    is_me: false,
                    item_gold: 6200,
                    kills: 7,
                    deaths: 1,
                    assists: 2,
                    cs: 138,
                    item_ids: vec![3142, 6692],
                },
                LivePlayerGold {
                    champion: "Smolder".into(),
                    position: "adc".into(),
                    is_me: false,
                    item_gold: 4600,
                    kills: 1,
                    deaths: 3,
                    assists: 2,
                    cs: 112,
                    item_ids: vec![3508],
                },
            ];
            let my_items = &[3508, 6675, 1001];
            let next_buy = compute_live_next_buy(930.0, "Lucian", "adc", 1450, my_items, &enemies);
            let item_plan = Some(compute_live_item_plan(930.0, "Lucian", "adc", 1450, my_items, &enemies));
            LiveHudSnapshot {
                active: true,
                is_mock: true,
                mock_scenario: Some("ahead".into()),
                game_time_sec: 930.0,
                clock: "15:30".into(),
                game_mode: "CLASSIC".into(),
                champion: "Lucian".into(),
                role: "adc".into(),
                level: 10,
                current_gold: 1450,
                is_dead: false,
                respawn_timer: 0.0,
                kills: 4,
                deaths: 1,
                assists: 3,
                cs: 121,
                cs_per_min: 7.8,
                projected_cs_10: None,
                ward_score: 14.5,
                has_control_ward: true,
                has_farsight: true,
                has_yellow_trinket: false,
                ally_item_gold: 23400,
                enemy_item_gold: 22150,
                team_gold_diff: 1250,
                lane_gold_diff: Some(1120),
                lane_opponent: Some("Smolder".into()),
                my_completed_items: 2,
                opp_completed_items: Some(1),
                item_spike_label: Some("2v1".into()),
                kill_streak: 5,
                shutdown_gold: 700,
                objectives: LiveObjectives {
                    ally_dragons: 3,
                    enemy_dragons: 1,
                    ally_grubs: 4,
                    enemy_grubs: 2,
                    ally_barons: 0,
                    enemy_barons: 0,
                    ally_towers: 3,
                    enemy_towers: 1,
                    soul_status: Some("SOUL PT".into()),
                },
                tempo: Some(LiveTempo {
                    label: "5v3 · 24s".into(),
                    favorable: true,
                }),
                man_advantage: Some("5v3 · 24s".into()),
                next_buy,
                item_plan,
                focuses: vec![
                    LiveFocusTrack { title: "Buy control wards".into(), metric: "control_wards".into(), current: 1.0, threshold: 2.0, op: ">=".into(), passing: false },
                    LiveFocusTrack { title: "Survive early game".into(), metric: "early_deaths".into(), current: 1.0, threshold: 1.0, op: "<=".into(), passing: true },
                ],
                nudges: build_earpiece_nudges(930.0, "adc", 10, 1450, 4, 1, 7.8, true, true, false, Some(1120)),
                allies: vec![],
                enemies,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_live_client_payload_and_generates_live_next_buy_and_nudges() {
        let payload = json!({
            "gameData": { "gameTime": 900.0, "gameMode": "CLASSIC" },
            "activePlayer": { "riotId": "Baja#42069", "riotIdGameName": "Baja", "level": 9, "currentGold": 1100.0 },
            "allPlayers": [
                {
                    "riotId": "Baja#42069",
                    "riotIdGameName": "Baja",
                    "championName": "Lucian",
                    "position": "BOTTOM",
                    "team": "ORDER",
                    "isDead": false,
                    "respawnTimer": 0.0,
                    "scores": { "kills": 4, "deaths": 1, "assists": 2, "creepScore": 115, "wardScore": 12.0 },
                    "items": [
                        { "itemID": 3508, "price": 3150, "count": 1 },
                        { "itemID": 6675, "price": 2650, "count": 1 },
                        { "itemID": 3340, "price": 0, "count": 1 }
                    ]
                },
                {
                    "riotId": "AllyJgl#NA1",
                    "riotIdGameName": "AllyJgl",
                    "championName": "Viego",
                    "position": "JUNGLE",
                    "team": "ORDER",
                    "isDead": false,
                    "respawnTimer": 0.0,
                    "scores": { "kills": 2, "deaths": 1, "assists": 4, "creepScore": 100, "wardScore": 10.0 },
                    "items": []
                },
                {
                    "riotId": "EnemyTop#NA1",
                    "riotIdGameName": "EnemyTop",
                    "championName": "Aatrox",
                    "position": "TOP",
                    "team": "CHAOS",
                    "isDead": true,
                    "respawnTimer": 22.0,
                    "scores": { "kills": 6, "deaths": 1, "assists": 2, "creepScore": 125, "wardScore": 9.0 },
                    "items": [{ "itemID": 6610, "price": 3100, "count": 1 }]
                },
                {
                    "riotId": "Enemy#NA1",
                    "riotIdGameName": "Enemy",
                    "championName": "Smolder",
                    "position": "BOTTOM",
                    "team": "CHAOS",
                    "isDead": false,
                    "respawnTimer": 0.0,
                    "scores": { "kills": 1, "deaths": 3, "assists": 1, "creepScore": 95, "wardScore": 8.0 },
                    "items": [{ "itemID": 3508, "price": 2600, "count": 1 }]
                }
            ],
            "events": {
                "Events": [
                    { "EventName": "ChampionKill", "EventTime": 300.0, "KillerName": "EnemyTop", "VictimName": "Baja" },
                    { "EventName": "ChampionKill", "EventTime": 420.0, "KillerName": "Baja", "VictimName": "Enemy" },
                    { "EventName": "ChampionKill", "EventTime": 560.0, "KillerName": "Baja", "VictimName": "Enemy" },
                    { "EventName": "ChampionKill", "EventTime": 720.0, "KillerName": "Baja", "VictimName": "Enemy" },
                    { "EventName": "ChampionKill", "EventTime": 860.0, "KillerName": "Baja", "VictimName": "EnemyTop" },
                    { "EventName": "DragonKill", "EventTime": 360.0, "KillerName": "AllyJgl" },
                    { "EventName": "DragonKill", "EventTime": 680.0, "KillerName": "AllyJgl" },
                    { "EventName": "DragonKill", "EventTime": 890.0, "KillerName": "AllyJgl" },
                    { "EventName": "HordeKill", "EventTime": 400.0, "KillerName": "AllyJgl" },
                    { "EventName": "HordeKill", "EventTime": 405.0, "KillerName": "AllyJgl" }
                ]
            }
        });
        let snap = parse_live_payload(&payload, &StaticData::default(), &[]).unwrap();
        assert_eq!(snap.champion, "Lucian");
        assert_eq!(snap.role, "adc");
        assert_eq!(snap.clock, "15:00");
        assert!(!snap.is_dead);
        assert!(snap.lane_gold_diff.unwrap() > 1000);
        assert_eq!(snap.item_spike_label.as_deref(), Some("2v1"));
        assert_eq!(snap.kill_streak, 4);
        assert_eq!(snap.shutdown_gold, 600);
        assert_eq!(snap.objectives.ally_dragons, 3);
        assert_eq!(snap.objectives.ally_grubs, 2);
        assert_eq!(snap.objectives.soul_status.as_deref(), Some("SOUL PT"));
        let tempo = snap.tempo.expect("should detect 2v1 tempo advantage");
        assert!(tempo.favorable);
        assert_eq!(tempo.label, "2v1 · 22s");
        assert!(snap.nudges.iter().any(|n| n.title.contains("Farsight")));
        let nb = snap.next_buy.expect("should suggest anti-heal vs 6/1 Aatrox");
        assert_eq!(nb.tag, "ANTI-HEAL");
        assert!(nb.can_afford);
        let plan = snap.item_plan.expect("should include live item plan");
        assert_eq!(plan.options.len(), 3);
        assert_eq!(plan.options[0].item_id, 3033); // Mortal Reminder ranked #1
    }

    #[test]
    fn clears_anti_heal_callout_once_player_owns_executioners() {
        let enemies = vec![LivePlayerGold {
            champion: "Aatrox".into(),
            position: "top".into(),
            is_me: false,
            item_gold: 5000,
            kills: 6,
            deaths: 1,
            assists: 2,
            cs: 120,
            item_ids: vec![6610],
        }];
        let before = compute_live_next_buy(900.0, "Lucian", "adc", 1000, &[3508], &enemies);
        assert_eq!(before.unwrap().tag, "ANTI-HEAL");
        let after = compute_live_next_buy(900.0, "Lucian", "adc", 1000, &[3508, 3123], &enemies);
        assert!(after.is_none());
    }

    #[test]
    fn computes_ranked_live_item_plan_with_component_gold_subtraction() {
        let enemies = vec![
            LivePlayerGold {
                champion: "Ornn".into(),
                position: "top".into(),
                is_me: false,
                item_gold: 6400,
                kills: 2,
                deaths: 1,
                assists: 6,
                cs: 158,
                item_ids: vec![3047, 3068, 3075], // 3 armor items
            },
            LivePlayerGold {
                champion: "Soraka".into(),
                position: "support".into(),
                is_me: false,
                item_gold: 4200,
                kills: 0,
                deaths: 1,
                assists: 11,
                cs: 18,
                item_ids: vec![3504],
            },
            LivePlayerGold {
                champion: "Aatrox".into(),
                position: "jungle".into(),
                is_me: false,
                item_gold: 5800,
                kills: 5,
                deaths: 2,
                assists: 4,
                cs: 130,
                item_ids: vec![3047, 6610],
            },
        ];
        // Player already owns Essence Reaver (3508), Navori (6675), Berserker's (3006), and Executioner's (3123, 800g)
        // With 1650g in bag: Mortal Reminder (3300g) - 800g owned = 2500g remaining - 1650g = 850g needed!
        let plan = compute_live_item_plan(1140.0, "Lucian", "adc", 1650, &[3508, 6675, 3006, 3123], &enemies);
        assert_eq!(plan.options.len(), 3);
        let top = &plan.options[0];
        assert_eq!(top.item_id, 3033);
        assert_eq!(top.tag, "LIVE PIVOT");
        assert_eq!(top.gold_needed, 850);
        assert!(!top.can_afford);
        assert!(top.components.iter().any(|c| c.item_id == 3123 && c.owned));
        assert!(top.components.iter().any(|c| c.item_id == 3035 && !c.owned && c.can_afford));
        assert!(plan.boot_rec.owned);
        // Never recommends already-owned Essence Reaver or Navori
        assert!(plan.options.iter().all(|o| o.item_id != 3508 && o.item_id != 6675));
    }

    #[test]
    fn weights_enemy_damage_profile_by_live_gold_and_kills() {
        let enemies = vec![
            LivePlayerGold {
                champion: "Zed".into(),
                position: "mid".into(),
                is_me: false,
                item_gold: 7500,
                kills: 8,
                deaths: 1,
                assists: 2,
                cs: 160,
                item_ids: vec![3142, 6692],
            },
            LivePlayerGold {
                champion: "Lux".into(),
                position: "support".into(),
                is_me: false,
                item_gold: 2800,
                kills: 0,
                deaths: 5,
                assists: 2,
                cs: 20,
                item_ids: vec![3802],
            },
        ];
        // Even though it's 1 AD vs 1 AP by champion count, 8/1 Zed (7500g) massively outweighs 0/5 Lux (2800g)
        let plan = compute_live_item_plan(900.0, "Lucian", "adc", 1000, &[3508, 1001], &enemies);
        assert!(plan.enemy_profile.ad_pct >= 68, "Expected fed Zed to push AD% >= 68, got {}", plan.enemy_profile.ad_pct);
        assert_eq!(plan.boot_rec.item_id, 3047); // Plated Steelcaps!
        assert!(!plan.boot_rec.owned);
        assert!(plan.boot_rec.can_afford); // 1200 - 300 T1 boots = 900g <= 1000g!
        assert_eq!(plan.options[0].item_id, 3026); // Guardian Angel ranked #1 vs 8/1 Zed
    }

    #[test]
    fn detects_player_death_state_for_shop_drawer() {
        let payload = json!({
            "gameData": { "gameTime": 1100.0, "gameMode": "CLASSIC" },
            "activePlayer": { "riotId": "Baja#42069", "riotIdGameName": "Baja", "level": 11, "currentGold": 1850.0 },
            "allPlayers": [
                {
                    "riotId": "Baja#42069",
                    "riotIdGameName": "Baja",
                    "championName": "Lucian",
                    "position": "BOTTOM",
                    "team": "ORDER",
                    "isDead": true,
                    "respawnTimer": 27.4,
                    "scores": { "kills": 5, "deaths": 2, "assists": 3, "creepScore": 145, "wardScore": 14.0 },
                    "items": [{ "itemID": 3508, "price": 2900, "count": 1 }]
                }
            ],
            "events": { "Events": [] }
        });
        let snap = parse_live_payload(&payload, &StaticData::default(), &[]).unwrap();
        assert!(snap.is_dead);
        assert!((snap.respawn_timer - 27.4).abs() < 0.1);
        assert!(snap.item_plan.is_some());
    }

    #[test]
    fn uses_live_opgg_core_and_ddragon_recipes_for_jinx() {
        let mut sd = StaticData::default();
        sd.items.insert("3032".into(), "Yun Tal Wildarrows".into());
        sd.item_gold.insert("3032".into(), 3000);
        sd.item_from.insert("3032".into(), vec![1038, 3144]);
        sd.items.insert("3085".into(), "Runaan's Hurricane".into());
        sd.item_gold.insert("3085".into(), 2650);
        sd.item_from.insert("3085".into(), vec![3086, 3144]);
        sd.items.insert("1038".into(), "B.F. Sword".into());
        sd.item_gold.insert("1038".into(), 1300);
        sd.items.insert("3144".into(), "Scout's Slingshot".into());
        sd.item_gold.insert("3144".into(), 600);
        sd.items.insert("3086".into(), "Zeal".into());
        sd.item_gold.insert("3086".into(), 1200);
        sd.items.insert("3006".into(), "Berserker's Greaves".into());
        sd.item_gold.insert("3006".into(), 1100);

        let opgg_summary = json!({
            "source": "OP.GG",
            "coreBuilds": [{ "itemIds": [3032, 3085, 3031], "items": ["Yun Tal Wildarrows", "Runaan's Hurricane", "Infinity Edge"] }],
            "boots": { "itemIds": [3006], "items": ["Berserker's Greaves"] }
        });
        let hint = extract_core_hint_from_opgg(&opgg_summary, &sd).expect("should extract OP.GG core");
        // Player owns B.F. Sword (1038, 1300g) with 1100g in bag -> Yun Tal (3000 - 1300 - 1100 = 600g needed!)
        let plan = compute_live_item_plan_with_context(
            600.0,
            "Jinx",
            "adc",
            1100,
            &[1038],
            &[],
            &sd,
            Some(&hint),
            Some(200),
            0,
            1,
            0,
        );
        assert_eq!(plan.core_source.as_deref(), Some("OP.GG"));
        assert_eq!(plan.options[0].item_id, 3032);
        assert_eq!(plan.options[0].name, "Yun Tal Wildarrows");
        assert_eq!(plan.options[0].tag, "OP.GG CORE");
        assert_eq!(plan.options[0].gold_needed, 600);
        assert!(plan.options[0].components.iter().any(|c| c.item_id == 1038 && c.owned));
        assert!(plan.options[0].components.iter().any(|c| c.item_id == 3144 && !c.owned && c.can_afford));
        assert_eq!(plan.options[1].item_id, 3085);
        assert_eq!(plan.options[1].name, "Runaan's Hurricane");
    }

    #[test]
    fn adapts_scoring_for_snowball_vs_behind_states() {
        let enemies = vec![
            LivePlayerGold {
                champion: "Darius".into(),
                position: "top".into(),
                is_me: false,
                item_gold: 5000,
                kills: 2,
                deaths: 1,
                assists: 1,
                cs: 130,
                item_ids: vec![3078],
            },
            LivePlayerGold {
                champion: "Jinx".into(),
                position: "adc".into(),
                is_me: false,
                item_gold: 4800,
                kills: 2,
                deaths: 1,
                assists: 2,
                cs: 135,
                item_ids: vec![3031],
            },
            LivePlayerGold {
                champion: "Lux".into(),
                position: "support".into(),
                is_me: false,
                item_gold: 3600,
                kills: 1,
                deaths: 1,
                assists: 4,
                cs: 20,
                item_ids: vec![6655],
            },
        ];
        // Snowballing with 700g shutdown -> player_state = "snowball", GA gets bounty protection boost
        let snow = compute_live_item_plan_with_context(
            1000.0,
            "Lucian",
            "adc",
            1500,
            &[3508, 6675, 1001],
            &enemies,
            &StaticData::default(),
            None,
            Some(1200),
            700,
            6,
            0,
        );
        assert_eq!(snow.player_state, "snowball");
        let ga_snow = snow.options.iter().find(|o| o.item_id == 3026).expect("GA should be in top 3 when snowballing");
        assert!(ga_snow.reason.contains("700g") || ga_snow.reason.contains("shutdown"));

        // Behind (-1000g lane diff, 0/4) -> player_state = "behind", triggers Plated Steelcaps at 60%+ AD
        let behind = compute_live_item_plan_with_context(
            1000.0,
            "Lucian",
            "adc",
            1000,
            &[3508, 6675, 1001],
            &enemies,
            &StaticData::default(),
            None,
            Some(-1000),
            0,
            0,
            4,
        );
        assert_eq!(behind.player_state, "behind");
        assert_eq!(behind.boot_rec.item_id, 3047); // Plated Steelcaps defensive boot
    }
}
