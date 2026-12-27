// Tact v0.6 — 5-Factor Draft Engine (Mastery + Recent WR + Pairwise OP.GG Counters +
// Duo/Comp Synergy + AD/AP Balance + Blind-Pick Safety) & Archetype-Aware Situational Build Pivots.
use crate::analysis::{round_dec, GameRecord};
use crate::riot::ChampionMastery;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    Ad,
    Ap,
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildArchetype {
    CritAdc,
    OnHitAdc,
    LethalityAd,
    ApCarry,
    AdBruiser,
    Tank,
    Enchanter,
}

#[derive(Debug, Clone)]
pub struct ChampTraits {
    pub dmg: DamageType,
    pub archetype: BuildArchetype,
    pub healing: bool,
    pub shielding: bool,
    pub hard_cc: bool,
    pub tank: bool,
    pub dive: bool,
    pub scaler: bool,
    pub early_bully: bool,
    pub blind_safe: bool,
    pub enchanter: bool,
    pub engage_supp: bool,
}

pub fn norm_champ(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

pub fn traits_of(name: &str) -> ChampTraits {
    let n = norm_champ(name);
    let in_list = |arr: &[&str]| arr.iter().any(|&x| x == n);

    let ap = in_list(&[
        "ahri", "akali", "alistar", "amumu", "anivia", "annie", "aurelionsol", "aurora", "azir",
        "bard", "brand", "braum", "cassiopeia", "chogath", "diana", "ekko", "elise", "evelynn",
        "fiddlesticks", "fizz", "galio", "gragas", "gwen", "heimerdinger", "hwei", "ivern",
        "janna", "karma", "karthus", "kassadin", "katarina", "kayle", "kennen", "leblanc", "leona",
        "lillia", "lissandra", "lulu", "lux", "malphite", "malzahar", "maokai", "mel", "milio",
        "mordekaiser", "morgana", "nami", "nautilus", "neeko", "nidalee", "nunuwillump", "nunu",
        "orianna", "rell", "renataglasc", "rumble", "ryze", "seraphine", "singed", "sona",
        "soraka", "swain", "sylas", "syndra", "tahmkench", "taliyah", "taric", "teemo", "thresh",
        "twistedfate", "veigar", "velkoz", "vex", "viktor", "vladimir", "xerath", "yuumi", "zac",
        "ziggs", "zilean", "zoe", "zyra",
    ]);
    let hybrid = in_list(&[
        "corki", "ezreal", "jax", "kaisa", "kogmaw", "shaco", "shyvana", "smolder", "twitch",
        "udyr", "varus", "volibear", "warwick", "yone",
    ]);
    let dmg = if hybrid {
        DamageType::Hybrid
    } else if ap {
        DamageType::Ap
    } else {
        DamageType::Ad
    };

    let healing = in_list(&[
        "aatrox", "briar", "darius", "drmundo", "fiora", "illaoi", "irelia", "kayn", "maokai",
        "milio", "nami", "nilah", "olaf", "samira", "senna", "seraphine", "sona", "soraka",
        "swain", "sylas", "trundle", "vladimir", "volibear", "warwick", "yuumi", "zac",
    ]);
    let shielding = in_list(&[
        "ambessa", "ivern", "janna", "karma", "leesin", "lulu", "lux", "milio", "mordekaiser",
        "nautilus", "orianna", "rakan", "riven", "seraphine", "sett", "shen", "sion", "tahmkench",
        "taric", "thresh", "udyr", "urgot", "viktor", "volibear", "yasuo", "yone", "yuumi",
    ]);
    let hard_cc = in_list(&[
        "ahri", "alistar", "amumu", "annie", "ashe", "blitzcrank", "braum", "galio", "leona",
        "lissandra", "lux", "malphite", "malzahar", "maokai", "morgana", "nautilus", "neeko",
        "ornn", "pantheon", "pyke", "rakan", "rammus", "rell", "renataglasc", "sejuani", "seraphine",
        "shen", "sion", "skarner", "syndra", "tahmkench", "taric", "thresh", "twistedfate", "varus",
        "veigar", "vi", "warwick", "zac", "zyra",
    ]);
    let tank = in_list(&[
        "alistar", "amumu", "braum", "chogath", "drmundo", "galio", "ksante", "leona", "malphite",
        "maokai", "nautilus", "ornn", "poppy", "rammus", "rell", "sejuani", "shen", "sion",
        "skarner", "tahmkench", "taric", "zac",
    ]);
    let dive = in_list(&[
        "akali", "ambessa", "briar", "camille", "diana", "ekko", "evelynn", "fizz", "hecarim",
        "irelia", "jarvaniv", "jax", "katarina", "kayn", "khazix", "leblanc", "leesin", "masteryi",
        "naafiri", "nocturne", "pantheon", "pyke", "qiyana", "rengar", "shaco", "talon", "vi",
        "viego", "wukong", "xinzhao", "yasuo", "yone", "zed",
    ]);
    let scaler = in_list(&[
        "aphelios", "aurelionsol", "azir", "belveth", "chogath", "gwen", "jinx", "kaisa",
        "karthus", "kassadin", "kayle", "kindred", "kogmaw", "masteryi", "nasus", "nilah",
        "senna", "sivir", "smolder", "sona", "syndra", "twitch", "vayne", "veigar", "viktor",
        "vladimir", "zeri",
    ]);
    let early_bully = in_list(&[
        "caitlyn", "darius", "draven", "elise", "kalista", "leblanc", "leesin", "lucian",
        "missfortune", "olaf", "pantheon", "pyke", "renekton", "rumble", "samira", "tristana",
        "trundle", "varus", "xinzhao",
    ]);
    let blind_safe = in_list(&[
        "ahri", "ashe", "caitlyn", "corki", "ezreal", "gragas", "jhin", "jinx", "kaisa",
        "karma", "leesin", "lulu", "lux", "missfortune", "nami", "nautilus", "orianna", "ornn",
        "renataglasc", "sejuani", "sivir", "syndra", "thresh", "varus", "vi", "viktor", "xayah",
    ]);
    let enchanter = in_list(&[
        "janna", "karma", "lulu", "milio", "nami", "renataglasc", "seraphine", "sona", "soraka",
        "yuumi",
    ]);
    let engage_supp = in_list(&[
        "alistar", "blitzcrank", "braum", "leona", "maokai", "nautilus", "pyke", "rakan", "rell",
        "tahmkench", "taric", "thresh",
    ]);

    let on_hit_adc = in_list(&["kaisa", "kogmaw", "vayne", "varus", "kalista", "twitch", "zeri"]);
    let crit_adc = in_list(&[
        "aphelios", "ashe", "caitlyn", "corki", "draven", "ezreal", "jhin", "jinx", "lucian",
        "missfortune", "nilah", "samira", "sivir", "smolder", "tristana", "xayah", "yunara",
    ]);
    let lethality_ad = in_list(&[
        "khazix", "naafiri", "pyke", "qiyana", "rengar", "shaco", "talon", "zed", "graves",
        "kayn", "pantheon",
    ]);

    let archetype = if on_hit_adc {
        BuildArchetype::OnHitAdc
    } else if crit_adc {
        BuildArchetype::CritAdc
    } else if lethality_ad {
        BuildArchetype::LethalityAd
    } else if enchanter {
        BuildArchetype::Enchanter
    } else if tank {
        BuildArchetype::Tank
    } else if ap {
        BuildArchetype::ApCarry
    } else {
        BuildArchetype::AdBruiser
    };

    ChampTraits {
        dmg,
        archetype,
        healing,
        shielding,
        hard_cc,
        tank,
        dive,
        scaler,
        early_bully,
        blind_safe,
        enchanter,
        engage_supp,
    }
}

/// Checks if a champion from Mastery v4 plausibly fits the player's assigned role
/// so we don't suggest Jungle Vi when queued for ADC.
pub fn fits_role(name: &str, role: &str) -> bool {
    let n = norm_champ(name);
    let in_list = |arr: &[&str]| arr.iter().any(|&x| x == n);
    match role {
        "adc" => in_list(&[
            "aphelios", "ashe", "caitlyn", "corki", "draven", "ezreal", "jhin", "jinx", "kaisa",
            "kalista", "kogmaw", "lucian", "missfortune", "nilah", "samira", "senna", "seraphine",
            "sivir", "smolder", "swain", "tristana", "twitch", "varus", "vayne", "xayah", "yasuo",
            "yunara", "zeri", "ziggs",
        ]),
        "support" => in_list(&[
            "alistar", "bard", "blitzcrank", "brand", "braum", "hwei", "janna", "karma", "leona",
            "lulu", "lux", "maokai", "mel", "milio", "morgana", "nami", "nautilus", "neeko",
            "pantheon", "poppy", "pyke", "rakan", "rell", "renataglasc", "senna", "seraphine",
            "shaco", "sona", "soraka", "swain", "tahmkench", "taric", "thresh", "velkoz", "xerath",
            "yuumi", "zilean", "zyra",
        ]),
        "jungle" => in_list(&[
            "amumu", "belveth", "briar", "diana", "ekko", "elise", "evelynn", "fiddlesticks",
            "gragas", "graves", "hecarim", "ivern", "jarvaniv", "jax", "karthus", "kayn",
            "khazix", "kindred", "leesin", "lillia", "maokai", "masteryi", "naafiri", "nidalee",
            "nocturne", "nunuwillump", "nunu", "pantheon", "poppy", "rammus", "reksai", "rengar",
            "sejuani", "shaco", "shyvana", "skarner", "taliyah", "trundle", "udyr", "vi", "viego",
            "volibear", "warwick", "wukong", "xinzhao", "zac", "zed", "zyra",
        ]),
        "mid" => in_list(&[
            "ahri", "akali", "akshan", "anivia", "annie", "aurelionsol", "aurora", "azir",
            "cassiopeia", "corki", "diana", "ekko", "fizz", "galio", "hwei", "irelia", "kassadin",
            "katarina", "leblanc", "lissandra", "lux", "malzahar", "mel", "naafiri", "neeko",
            "orianna", "pantheon", "qiyana", "ryze", "smolder", "swain", "sylas", "syndra",
            "taliyah", "talon", "tristana", "twistedfate", "veigar", "velkoz", "vex", "viktor",
            "vladimir", "xerath", "yasuo", "yone", "zed", "ziggs", "zoe",
        ]),
        "top" => in_list(&[
            "aatrox", "ambessa", "camille", "chogath", "darius", "drmundo", "fiora", "gangplank",
            "garen", "gnar", "gragas", "gwen", "heimerdinger", "illaoi", "irelia", "jax", "jayce",
            "kayle", "kennen", "kled", "ksante", "malphite", "mordekaiser", "nasus", "olaf",
            "ornn", "pantheon", "poppy", "quinn", "renekton", "riven", "rumble", "sett", "shen",
            "singed", "sion", "tahmkench", "teemo", "trundle", "tryndamere", "urgot", "vayne",
            "vladimir", "volibear", "warwick", "wukong", "yasuo", "yone", "yorick",
        ]),
        _ => true,
    }
}

/// Weighted role affinity for champion-to-role inference when LCU hides `assignedPosition`
/// (which Riot ALWAYS hides for the enemy team in Ranked Champ Select).
/// Returns +14 for primary meta role, +7 for secondary role (`fits_role`), 0 otherwise.
pub fn role_affinity(name: &str, role: &str) -> i32 {
    let n = norm_champ(name);
    if n.is_empty() {
        return 0;
    }
    let primary_match = match role {
        "adc" => matches!(
            n.as_str(),
            "aphelios" | "ashe" | "caitlyn" | "corki" | "draven" | "ezreal" | "jhin" | "jinx"
                | "kaisa" | "kalista" | "kogmaw" | "lucian" | "missfortune" | "nilah" | "samira"
                | "sivir" | "smolder" | "tristana" | "twitch" | "varus" | "xayah" | "yunara"
                | "zeri"
        ),
        "support" => matches!(
            n.as_str(),
            "alistar" | "bard" | "blitzcrank" | "braum" | "janna" | "karma" | "leona" | "lulu"
                | "milio" | "morgana" | "nami" | "nautilus" | "pyke" | "rakan" | "rell"
                | "renataglasc" | "senna" | "seraphine" | "sona" | "soraka" | "tahmkench"
                | "taric" | "thresh" | "yuumi" | "zilean" | "zyra"
        ),
        "jungle" => matches!(
            n.as_str(),
            "amumu" | "belveth" | "briar" | "diana" | "ekko" | "elise" | "evelynn"
                | "fiddlesticks" | "graves" | "hecarim" | "ivern" | "jarvaniv" | "karthus"
                | "kayn" | "khazix" | "kindred" | "leesin" | "lillia" | "masteryi" | "nidalee"
                | "nocturne" | "nunu" | "nunuwillump" | "rammus" | "reksai" | "rengar"
                | "sejuani" | "shaco" | "shyvana" | "skarner" | "udyr" | "vi" | "viego"
                | "warwick" | "wukong" | "xinzhao" | "zac"
        ),
        "mid" => matches!(
            n.as_str(),
            "ahri" | "akali" | "akshan" | "anivia" | "annie" | "aurelionsol" | "aurora" | "azir"
                | "cassiopeia" | "fizz" | "galio" | "hwei" | "kassadin" | "katarina" | "leblanc"
                | "lissandra" | "lux" | "malzahar" | "mel" | "naafiri" | "neeko" | "orianna"
                | "qiyana" | "ryze" | "sylas" | "syndra" | "taliyah" | "talon" | "twistedfate"
                | "veigar" | "velkoz" | "vex" | "viktor" | "vladimir" | "xerath" | "yasuo"
                | "yone" | "zed" | "ziggs" | "zoe"
        ),
        "top" => matches!(
            n.as_str(),
            "aatrox" | "ambessa" | "camille" | "chogath" | "darius" | "drmundo" | "fiora"
                | "gangplank" | "garen" | "gnar" | "gragas" | "gwen" | "heimerdinger" | "illaoi"
                | "irelia" | "jax" | "jayce" | "kayle" | "kennen" | "kled" | "ksante"
                | "malphite" | "mordekaiser" | "nasus" | "olaf" | "ornn" | "pantheon" | "poppy"
                | "quinn" | "renekton" | "riven" | "rumble" | "sett" | "shen" | "singed" | "sion"
                | "teemo" | "trundle" | "tryndamere" | "urgot" | "volibear" | "yorick"
        ),
        _ => false,
    };
    if primary_match {
        14
    } else if fits_role(name, role) {
        7
    } else {
        0
    }
}

/// Solves the optimal 1-to-1 role assignment across up to 5 team slots via exact 5! permutation
/// matching (120 states). Honors explicit LCU `assignedPosition`, locks Smite (`11`) to `jungle`,
/// and otherwise maximizes champion role affinity.
pub fn infer_team_roles(entries: &[(Option<&str>, &str, i64, i64)]) -> Vec<String> {
    const ROLES: [&str; 5] = ["top", "jungle", "mid", "adc", "support"];
    let n = entries.len().min(5);
    if n == 0 {
        return Vec::new();
    }

    let score_cell = |idx: usize, role: &str| -> i32 {
        let (champ, explicit_role, s1, s2) = entries[idx];
        let mut s = 0i32;
        if !explicit_role.is_empty() && ROLES.contains(&explicit_role) {
            if explicit_role == role {
                s += 1000;
            } else {
                s -= 1000;
            }
        }
        // Smite (spell ID 11) is a hard signal for Jungle.
        if s1 == 11 || s2 == 11 {
            if role == "jungle" {
                s += 500;
            } else {
                s -= 500;
            }
        }
        if let Some(ch) = champ.map(str::trim).filter(|c| !c.is_empty()) {
            s += role_affinity(ch, role);
        }
        // Tiny tie-breaker preserving original order when slots are blind/unpicked
        let role_pos = ROLES.iter().position(|&r| r == role).unwrap_or(0);
        if role_pos == idx {
            s += 1;
        }
        s
    };

    // Exact backtracking over permutations of the 5 standard roles for `n` entries.
    let mut best_score = i32::MIN;
    let mut best_perm: Vec<usize> = (0..n).collect();
    let mut cur_perm: Vec<usize> = Vec::with_capacity(n);
    let mut used = [false; 5];

    fn dfs(
        idx: usize,
        n: usize,
        cur_score: i32,
        used: &mut [bool; 5],
        cur_perm: &mut Vec<usize>,
        best_score: &mut i32,
        best_perm: &mut Vec<usize>,
        score_fn: &dyn Fn(usize, &str) -> i32,
    ) {
        if idx == n {
            if cur_score > *best_score {
                *best_score = cur_score;
                *best_perm = cur_perm.clone();
            }
            return;
        }
        for r_idx in 0..5 {
            if used[r_idx] {
                continue;
            }
            used[r_idx] = true;
            cur_perm.push(r_idx);
            let delta = score_fn(idx, ROLES[r_idx]);
            dfs(idx + 1, n, cur_score + delta, used, cur_perm, best_score, best_perm, score_fn);
            cur_perm.pop();
            used[r_idx] = false;
        }
    }

    dfs(0, n, 0, &mut used, &mut cur_perm, &mut best_score, &mut best_perm, &score_cell);

    let mut out: Vec<String> = best_perm.into_iter().map(|r_idx| ROLES[r_idx].to_string()).collect();
    // If more than 5 entries were ever passed, preserve fallback order for extras
    for i in n..entries.len() {
        out.push(ROLES[i % 5].to_string());
    }
    out
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DraftSlot {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub champion: Option<String>,
    #[serde(default)]
    pub locked: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftInput {
    pub my_role: String,
    pub my_champion: Option<String>,
    pub enemy_laner: Option<String>,
    #[serde(default)]
    pub allies: Vec<String>,
    #[serde(default)]
    pub enemies: Vec<String>,
    #[serde(default)]
    pub bans: Vec<String>,
    #[serde(default)]
    pub ally_slots: Vec<DraftSlot>,
    #[serde(default)]
    pub enemy_slots: Vec<DraftSlot>,
    #[serde(default)]
    pub style: Option<String>,
}

/// Optional live OP.GG pairwise matchup data fetched in parallel for top candidate picks.
#[derive(Debug, Clone, Default)]
pub struct CandidateMatchupSignal {
    pub head_to_head_wr: Option<f64>,
    pub head_to_head_games: i64,
    pub lane_advantage: Option<String>,
}

/// Returns up to `limit` candidate champions for this role from recent records + Mastery v4
/// so the caller can fetch parallel OP.GG matchup data before running `analyze_draft`.
pub fn candidate_pool_for_role(
    input: &DraftInput,
    records: &[GameRecord],
    masteries: &[ChampionMastery],
    limit: usize,
) -> Vec<String> {
    let role = input.my_role.trim().to_lowercase();
    let my_champ_norm = input.my_champion.as_deref().map(norm_champ);
    let unavailable: HashSet<String> = input
        .bans
        .iter()
        .chain(input.allies.iter())
        .chain(input.enemies.iter())
        .map(|s| norm_champ(s))
        .filter(|s| !s.is_empty())
        .collect();

    let mut scores: HashMap<String, (String, f64)> = HashMap::new();
    for g in records.iter().filter(|r| !r.remake) {
        if g.role.as_deref() != Some(role.as_str()) {
            continue;
        }
        let k = norm_champ(&g.champion);
        if unavailable.contains(&k) && my_champ_norm.as_deref() != Some(k.as_str()) {
            continue;
        }
        let e = scores.entry(k).or_insert((g.champion.clone(), 0.0));
        e.1 += 10.0 + if g.win { 3.0 } else { 0.0 };
    }

    for m in masteries {
        if !fits_role(&m.champion, &role) {
            continue;
        }
        let k = norm_champ(&m.champion);
        if unavailable.contains(&k) && my_champ_norm.as_deref() != Some(k.as_str()) {
            continue;
        }
        let pts_bonus = ((m.points as f64 / 20_000.0).min(8.0)) + (m.level.min(10) as f64) * 0.4;
        let e = scores.entry(k).or_insert((m.champion.clone(), 0.0));
        e.1 += pts_bonus;
    }

    let mut list: Vec<(String, f64)> = scores.into_values().collect();
    list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    list.into_iter().take(limit).map(|(c, _)| c).collect()
}

pub fn analyze_draft(
    input: &DraftInput,
    records: &[GameRecord],
    masteries: &[ChampionMastery],
    opgg_data: Option<&Value>,
    candidate_signals: &HashMap<String, CandidateMatchupSignal>,
    active_focuses: &[Value],
) -> Value {
    let role = input.my_role.trim().to_lowercase();
    let my_champ = input
        .my_champion
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let my_champ_norm = my_champ.map(norm_champ);

    // 1. Analyze ally damage profile (excluding my_champ slot for clean damage-ratio checks)
    let mut ally_ad = 0usize;
    let mut ally_ap = 0usize;
    let mut ally_hybrid = 0usize;
    let mut ally_tanks = 0usize;
    let mut ally_cc = 0usize;
    let mut ally_has_enchanter = false;
    let mut ally_has_engage = false;
    let mut ally_names_norm: HashSet<String> = HashSet::new();

    for a in &input.allies {
        let name = a.trim();
        if name.is_empty() {
            continue;
        }
        let an = norm_champ(name);
        ally_names_norm.insert(an.clone());
        let t = traits_of(name);
        if t.enchanter {
            ally_has_enchanter = true;
        }
        if t.engage_supp {
            ally_has_engage = true;
        }
        match t.dmg {
            DamageType::Ad => ally_ad += 1,
            DamageType::Ap => ally_ap += 1,
            DamageType::Hybrid => ally_hybrid += 1,
        }
        if t.tank {
            ally_tanks += 1;
        }
        if t.hard_cc {
            ally_cc += 1;
        }
    }

    // Also compute allies excluding my own champion when scoring alternative picks
    let mut other_ally_ad = 0usize;
    let mut other_ally_ap = 0usize;
    for a in &input.allies {
        let an = norm_champ(a);
        if an.is_empty() || my_champ_norm.as_deref() == Some(an.as_str()) {
            continue;
        }
        match traits_of(a).dmg {
            DamageType::Ad => other_ally_ad += 1,
            DamageType::Ap => other_ally_ap += 1,
            DamageType::Hybrid => {
                other_ally_ad += 1;
                other_ally_ap += 1;
            }
        }
    }

    // 2. Analyze enemy threats
    let mut healers = Vec::new();
    let mut shielders = Vec::new();
    let mut hard_cc = Vec::new();
    let mut tanks = Vec::new();
    let mut divers = Vec::new();
    let mut scalers = Vec::new();
    let mut enemy_ap = 0usize;
    let mut enemy_ad = 0usize;

    for e in &input.enemies {
        let name = e.trim();
        if name.is_empty() {
            continue;
        }
        let t = traits_of(name);
        if t.healing {
            healers.push(name.to_string());
        }
        if t.shielding {
            shielders.push(name.to_string());
        }
        if t.hard_cc {
            hard_cc.push(name.to_string());
        }
        if t.tank {
            tanks.push(name.to_string());
        }
        if t.dive {
            divers.push(name.to_string());
        }
        if t.scaler {
            scalers.push(name.to_string());
        }
        match t.dmg {
            DamageType::Ap => enemy_ap += 1,
            DamageType::Ad => enemy_ad += 1,
            DamageType::Hybrid => {
                enemy_ap += 1;
                enemy_ad += 1;
            }
        }
    }

    let mut threats = Vec::new();
    if !healers.is_empty() {
        threats.push(json!({
            "kind": "healing",
            "label": "Heavy Sustain / Healing",
            "severity": if healers.len() >= 2 { "high" } else { "medium" },
            "champions": healers,
        }));
    }
    let heavy_armor_threat = tanks.len() >= 2 || (tanks.len() == 1 && (ally_ad + ally_hybrid) >= 3);
    if heavy_armor_threat {
        threats.push(json!({
            "kind": "tanks",
            "label": "Armor-Stacking Frontline",
            "severity": if tanks.len() >= 2 { "high" } else { "medium" },
            "champions": tanks,
        }));
    }
    if hard_cc.len() >= 2 {
        threats.push(json!({
            "kind": "cc",
            "label": "Pick & Hard CC Threat",
            "severity": if hard_cc.len() >= 3 { "high" } else { "medium" },
            "champions": hard_cc,
        }));
    }
    if divers.len() >= 2 {
        threats.push(json!({
            "kind": "dive",
            "label": "Backline Dive / Assassins",
            "severity": if divers.len() >= 3 { "high" } else { "medium" },
            "champions": divers,
        }));
    }
    if shielders.len() >= 2 {
        threats.push(json!({
            "kind": "shields",
            "label": "Heavy Shielding",
            "severity": "medium",
            "champions": shielders,
        }));
    }
    if enemy_ap >= 3 {
        threats.push(json!({
            "kind": "ap_burst",
            "label": "Heavy Magic Damage",
            "severity": "high",
            "champions": input.enemies.iter().filter(|e| traits_of(e).dmg == DamageType::Ap).cloned().collect::<Vec<_>>(),
        }));
    }
    if enemy_ad >= 4 {
        threats.push(json!({
            "kind": "ad_heavy",
            "label": "Heavy Physical Damage",
            "severity": "medium",
            "champions": input.enemies.iter().filter(|e| matches!(traits_of(e).dmg, DamageType::Ad | DamageType::Hybrid)).cloned().collect::<Vec<_>>(),
        }));
    }

    // 3. Archetype-aware situational item pivots (with Last Whisper / Terminus exclusivity fixed!)
    let mut pivots = Vec::new();
    let is_adc = role == "adc";
    let my_traits = my_champ.map(traits_of);
    let my_arch = my_traits
        .as_ref()
        .map(|t| t.archetype)
        .unwrap_or(if is_adc {
            BuildArchetype::CritAdc
        } else {
            BuildArchetype::AdBruiser
        });
    let my_dmg = my_traits
        .as_ref()
        .map(|t| t.dmg)
        .unwrap_or(DamageType::Ad);

    let need_heal_cut = !healers.is_empty();
    let need_armor_pen = heavy_armor_threat && my_dmg != DamageType::Ap;

    // Combined Last Whisper rule: never recommend both LDR and Mortal Reminder simultaneously!
    if need_heal_cut && need_armor_pen && matches!(my_arch, BuildArchetype::CritAdc | BuildArchetype::LethalityAd) {
        pivots.push(json!({
            "priority": "high",
            "category": "Anti-Heal + Armor Pen (1 Slot)",
            "item": "Executioner's Calling (800g) → Mortal Reminder (3rd item)",
            "when": "Sit on 800g Executioner's after 1st–2nd item; finish Mortal Reminder 3rd (skip LDR)",
            "reason": format!(
                "Mortal Reminder and LDR are mutually exclusive — Mortal solves both {}'s healing and {}'s armor in one slot.",
                healers.join(", "),
                tanks.join(", ")
            ),
        }));
    } else if need_heal_cut && need_armor_pen && my_arch == BuildArchetype::OnHitAdc {
        // Terminus and Mortal Reminder share the % Armor Pen unique passive and CANNOT both be bought!
        pivots.push(json!({
            "priority": "high",
            "category": "Anti-Tank (On-Hit Pen)",
            "item": "Terminus (3rd item) + Blade of the Ruined King",
            "when": "3rd item spike — dual pen shreds armor & MR without sacrificing on-hit DPS",
            "reason": format!("{} will stack armor early — build Terminus instead of Last Whisper items.", tanks.join(", ")),
        }));
        pivots.push(json!({
            "priority": if healers.len() >= 2 { "high" } else { "medium" },
            "category": "Anti-Heal (No Mortal Conflict)",
            "item": if my_dmg == DamageType::Hybrid {
                "Executioner's Calling (800g) or Oblivion Orb — do NOT upgrade to Mortal"
            } else {
                "Executioner's Calling (800g) — sit on component (do NOT upgrade to Mortal)"
            },
            "when": "Sit on 800g component if needed; never finish Mortal Reminder alongside Terminus",
            "reason": format!(
                "Mortal Reminder conflicts with Terminus (% Armor Pen passive) — sit on 800g anti-heal vs {} or let AP/support apply Grievous Wounds.",
                healers.join(", ")
            ),
        }));
    } else {
        if need_heal_cut {
            let item = match my_arch {
                BuildArchetype::ApCarry | BuildArchetype::Enchanter => "Oblivion Orb (800g) → Morellonomicon",
                BuildArchetype::Tank => "Bramble Vest (800g) → Thornmail",
                BuildArchetype::AdBruiser => "Executioner's Calling (800g) → Chempunk Chainsword",
                BuildArchetype::OnHitAdc => "Executioner's Calling (800g) — sit on component if building Terminus",
                _ => "Executioner's Calling (800g) → Mortal Reminder",
            };
            pivots.push(json!({
                "priority": if healers.len() >= 2 { "high" } else { "medium" },
                "category": "Anti-Heal",
                "item": item,
                "when": "Sit on 800g component after 1st core item if enemy sustain is winning fights",
                "reason": format!("Cuts healing from {} in skirmishes and dragon fights.", healers.join(", ")),
            }));
        }
        if need_armor_pen {
            let (item, when) = match my_arch {
                BuildArchetype::OnHitAdc => (
                    "Terminus (3rd item) + Blade of the Ruined King",
                    "3rd item spike — dual pen shreds armor & MR without sacrificing on-hit DPS",
                ),
                BuildArchetype::LethalityAd => (
                    "Serylda's Grudge / Lord Dominik's Regards (3rd item)",
                    "3rd item spike before tanks finish 2 armor items",
                ),
                BuildArchetype::AdBruiser => (
                    "Black Cleaver / Serylda's Grudge",
                    "2nd–3rd item to shred armor for your whole AD team",
                ),
                _ => (
                    "Lord Dominik's Regards (3rd item) + Cut Down rune",
                    "3rd item spike (do not delay to 4th)",
                ),
            };
            pivots.push(json!({
                "priority": "high",
                "category": "Anti-Tank",
                "item": item,
                "when": when,
                "reason": format!("{} will stack armor early against your comp.", tanks.join(", ")),
            }));
        } else if heavy_armor_threat && my_dmg == DamageType::Ap {
            pivots.push(json!({
                "priority": "high",
                "category": "Anti-Tank (AP)",
                "item": "Liandry's Torment + Void Staff / Cryptbloom",
                "when": "2nd–3rd item once frontline builds MR",
                "reason": format!("%HP burn + Magic Pen melts {} in front-to-back fights.", tanks.join(", ")),
            }));
        }
    }

    if shielders.len() >= 2 && matches!(my_arch, BuildArchetype::LethalityAd | BuildArchetype::AdBruiser) {
        pivots.push(json!({
            "priority": "medium",
            "category": "Anti-Shield",
            "item": "Serpent's Fang (2500g)",
            "when": "2nd–3rd item against double-shield comps",
            "reason": format!("Cuts 50% of shields from {} in teamfights.", shielders.join(", ")),
        }));
    }

    if hard_cc.iter().any(|c| {
        matches!(
            norm_champ(c).as_str(),
            "malzahar" | "lissandra" | "amumu" | "ashe" | "leona" | "morgana" | "twistedfate"
        )
    }) || hard_cc.len() >= 3
    {
        pivots.push(json!({
            "priority": "high",
            "category": "CC Survival",
            "item": if is_adc {
                "Cleanse (summoner) or Quicksilver Sash (1300g) → Mercurial Scimitar"
            } else {
                "Mercury's Treads / Banshee's Veil / Cleanse"
            },
            "when": "Cleanse in Champ Select, or sit on QSS after 2 core items",
            "reason": format!("Key pick CC from {} can end fights instantly if you get caught.", hard_cc.join(", ")),
        }));
    }

    if enemy_ap >= 3 {
        let mr_item = match my_arch {
            BuildArchetype::OnHitAdc => "Wit's End (3rd item) or Terminus",
            BuildArchetype::ApCarry => "Banshee's Veil / Mercury's Treads",
            BuildArchetype::Tank => "Kaenic Rookern / Force of Nature",
            _ => "Hexdrinker (1300g) → Maw of Malmortius",
        };
        pivots.push(json!({
            "priority": "medium",
            "category": "Magic Resist",
            "item": mr_item,
            "when": "After 2 core items if enemy AP is fed",
            "reason": "3+ magic damage threats — one MR slot massively increases effective HP.",
        }));
    }

    if enemy_ad >= 4 {
        let armor_item = match my_arch {
            BuildArchetype::ApCarry => "Zhonya's Hourglass + Plated Steelcaps",
            BuildArchetype::OnHitAdc => "Zhonya's Hourglass / Guardian Angel / Plated Steelcaps",
            BuildArchetype::Tank => "Frozen Heart / Thornmail + Plated Steelcaps",
            _ => "Plated Steelcaps (if behind) or Guardian Angel (4th)",
        };
        pivots.push(json!({
            "priority": "medium",
            "category": "Armor Value",
            "item": armor_item,
            "when": "Defensive boots if pressured, or 4th item into full-AD skirmishes",
            "reason": "4+ physical damage threats — armor gets huge value across the entire enemy team.",
        }));
    }

    if divers.len() >= 2 && is_adc {
        let anti_dive = match my_arch {
            BuildArchetype::OnHitAdc => "Zhonya's Hourglass (hybrid) or Guardian Angel + Barrier/Exhaust",
            _ => "Guardian Angel / Bloodthirster (plus Barrier/Exhaust)",
        };
        pivots.push(json!({
            "priority": "medium",
            "category": "Anti-Dive",
            "item": anti_dive,
            "when": "3rd–4th item once teamfights start",
            "reason": format!("{} want to jump directly onto you — hold dash/Flash for their engage.", divers.join(", ")),
        }));
    }

    // 4. 5-Factor Draft Scorer (Personal Comfort/Mastery + OP.GG Counter + Synergy + AD/AP Balance + Blind Safety)
    let unavailable: HashSet<String> = input
        .bans
        .iter()
        .chain(input.allies.iter())
        .chain(input.enemies.iter())
        .map(|s| norm_champ(s))
        .filter(|s| !s.is_empty())
        .collect();

    let mastery_map: HashMap<String, &ChampionMastery> = masteries
        .iter()
        .map(|m| (norm_champ(&m.champion), m))
        .collect();

    // Aggregate recent stats per champion in this role
    let mut recent_pool: HashMap<String, (String, usize, usize, f64, f64)> = HashMap::new();
    for g in records.iter().filter(|r| !r.remake) {
        if g.role.as_deref() != Some(role.as_str()) {
            continue;
        }
        let k = norm_champ(&g.champion);
        let e = recent_pool
            .entry(k)
            .or_insert((g.champion.clone(), 0, 0, 0.0, 0.0));
        e.1 += 1;
        if g.win {
            e.2 += 1;
        }
        e.3 += (g.kills + g.assists) as f64 / (g.deaths.max(1) as f64);
        e.4 += g.gold_diff_at_15.unwrap_or(0.0);
    }

    // Merge Mastery v4 picks that fit this role so your deep comfort pool is always included
    for m in masteries {
        if !fits_role(&m.champion, &role) || m.points < 10_000 {
            continue;
        }
        let k = norm_champ(&m.champion);
        recent_pool
            .entry(k)
            .or_insert((m.champion.clone(), 0, 0, 0.0, 0.0));
    }

    let enemy_lane = input
        .enemy_laner
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let style = input
        .style
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| matches!(s.as_str(), "lane" | "balanced" | "team"))
        .unwrap_or_else(|| "balanced".to_string());
    let (lane_w, team_w) = match style.as_str() {
        "lane" => (1.35_f64, 0.70_f64),
        "team" => (0.75_f64, 1.40_f64),
        _ => (1.0_f64, 1.0_f64),
    };

    let mut recommendations: Vec<(f64, Value)> = Vec::new();
    for (k, (champ, games, wins, kda_sum, gd15_sum)) in recent_pool {
        if unavailable.contains(&k) && my_champ_norm.as_deref() != Some(k.as_str()) {
            continue;
        }
        let t = traits_of(&champ);
        let mast = mastery_map.get(&k).copied();
        let mut pred_wr = 50.0_f64;
        let mut factors: Vec<Value> = Vec::new();
        let mut reasons: Vec<String> = Vec::new();

        // Factor 1: Personal Comfort & Mastery (Bayesian shrinkage toward 50% with prior_n=8)
        let mut comfort_delta = 0.0_f64;
        if games > 0 {
            let raw_wr = 100.0 * wins as f64 / games as f64;
            let shrunk_wr = (wins as f64 + 4.0) / (games as f64 + 8.0) * 100.0;
            let avg_kda = kda_sum / games as f64;
            let avg_gd15 = gd15_sum / games as f64;
            comfort_delta += (shrunk_wr - 50.0) * 0.45;
            if avg_gd15 >= 450.0 {
                comfort_delta += 0.8;
            }
            reasons.push(format!(
                "{}W–{}L ({:.0}% WR, {:.1} KDA) in recent {}",
                wins,
                games - wins,
                raw_wr,
                avg_kda,
                role.to_uppercase()
            ));
        }
        if let Some(m) = mast {
            let exp_bonus = ((m.points as f64 / 50_000.0).min(1.6)) + if m.level >= 7 { 0.4 } else { 0.0 };
            comfort_delta += exp_bonus;
            if games == 0 {
                reasons.push(format!(
                    "Mastery Lv {} ({:.0}k pts) comfort pick",
                    m.level,
                    m.points as f64 / 1000.0
                ));
            }
        }
        comfort_delta = round_dec(comfort_delta.clamp(-3.5, 4.5), 1);
        if comfort_delta.abs() >= 0.2 {
            pred_wr += comfort_delta;
            factors.push(json!({ "label": "Comfort / Mastery", "delta": comfort_delta }));
        }

        // Factor 2: Live OP.GG Counter / Matchup WR vs Enemy Laner
        if let (Some(opp), Some(sig)) = (enemy_lane, candidate_signals.get(&k)) {
            if let Some(h2h_wr) = sig.head_to_head_wr {
                let mu_delta = round_dec(((h2h_wr - 50.0) * 0.65 * lane_w).clamp(-4.2, 4.2), 1);
                pred_wr += mu_delta;
                factors.push(json!({
                    "label": format!("vs {opp} (OP.GG)"),
                    "delta": mu_delta,
                }));
                reasons.push(format!(
                    "OP.GG matchup vs {opp}: {:.1}% WR ({}g)",
                    h2h_wr, sig.head_to_head_games
                ));
            }
        } else if enemy_lane.is_none() {
            // Factor 5 (when enemy not shown): Blind-pick safety
            let blind_delta = round_dec((if t.blind_safe { 1.1 } else { -0.4 }) * lane_w, 1);
            pred_wr += blind_delta;
            factors.push(json!({
                "label": if t.blind_safe { "Safe Blind Pick" } else { "Counter-Prone Blind" },
                "delta": blind_delta,
            }));
        }

        if style == "lane" && t.early_bully {
            pred_wr += 0.6;
            factors.push(json!({ "label": "Lane Bully Edge", "delta": 0.6 }));
        }

        // Factor 3: Team AD/AP Damage Ratio (staying inside 20–80% AD green zone)
        let raw_dmg_delta = if other_ally_ad >= 3 && other_ally_ap == 0 {
            match t.dmg {
                DamageType::Ap => 2.2,
                DamageType::Hybrid => 1.5,
                DamageType::Ad => -0.9,
            }
        } else if other_ally_ap >= 3 && other_ally_ad == 0 {
            match t.dmg {
                DamageType::Ad => 2.4, // Full AP loses harder than full AD
                DamageType::Hybrid => 1.3,
                DamageType::Ap => -1.2,
            }
        } else {
            0.0
        };
        let dmg_delta = round_dec(raw_dmg_delta * team_w, 1);
        if dmg_delta != 0.0 {
            pred_wr += dmg_delta;
            let lbl = if dmg_delta > 0.0 {
                "Fixes AD/AP Balance"
            } else {
                "One-Dimensional Damage"
            };
            factors.push(json!({ "label": lbl, "delta": dmg_delta }));
            if dmg_delta > 0.0 {
                reasons.push("Balances your team's AD/AP damage profile".to_string());
            }
        }

        // Factor 4: Bot-lane & Comp Synergy
        let mut syn_delta = 0.0_f64;
        if is_adc {
            if k == "lucian" && (ally_names_norm.contains("nami") || ally_names_norm.contains("milio") || ally_has_enchanter) {
                syn_delta += 1.6;
                reasons.push("High bot-lane synergy with your Enchanter support".to_string());
            } else if matches!(k.as_str(), "kaisa" | "samira" | "draven" | "tristana") && ally_has_engage {
                syn_delta += 1.4;
                reasons.push("High all-in synergy with your Engage support".to_string());
            } else if matches!(k.as_str(), "jinx" | "kogmaw" | "twitch" | "vayne") && ally_has_enchanter {
                syn_delta += 1.3;
                reasons.push("Hypercarry peel synergy with your Enchanter support".to_string());
            }
        }
        if !scalers.is_empty() && t.early_bully {
            syn_delta += 0.9;
            reasons.push(format!("Early lane pressure to punish {}", scalers.join("/")));
        }
        if !tanks.is_empty() && matches!(t.archetype, BuildArchetype::OnHitAdc) {
            syn_delta += 1.2;
            reasons.push("High tank-shredding DPS into enemy frontline".to_string());
        }
        syn_delta = round_dec((syn_delta * team_w).clamp(-2.5, 3.6), 1);
        if syn_delta.abs() >= 0.2 {
            pred_wr += syn_delta;
            factors.push(json!({ "label": "Comp & Lane Synergy", "delta": syn_delta }));
        }

        let final_wr = round_dec(pred_wr.clamp(42.0, 62.0), 1);
        recommendations.push((
            final_wr,
            json!({
                "champion": champ,
                "predictedWinRate": final_wr,
                "games": games,
                "masteryLevel": mast.map(|m| m.level),
                "masteryPoints": mast.map(|m| m.points),
                "winRate": if games > 0 { json!((100.0 * wins as f64 / games as f64).round() as i64) } else { Value::Null },
                "factors": factors,
                "reasons": reasons,
            }),
        ));
    }

    recommendations.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    recommendations.truncate(4);

    // 5. Deterministic 3-Phase Pre-Game Plan
    let champ_label = my_champ.unwrap_or("your pick");
    let early_plan = if let Some(mu) = opgg_data {
        let adv = mu["laneAdvantage"].as_str().unwrap_or("");
        let style = mu["playStyle"].as_str().unwrap_or("");
        let tip = mu["tip"].as_str().unwrap_or("");
        let mut s = String::new();
        if !adv.is_empty() {
            s.push_str(&format!("Lane advantage: {adv}. "));
        }
        if !style.is_empty() {
            s.push_str(&format!("Recommended tempo: {style}. "));
        }
        if !tip.is_empty() {
            s.push_str(tip);
        } else if my_traits.as_ref().map(|x| x.early_bully).unwrap_or(false) {
            s.push_str("Play for level-2 push and short trades, but drop your first ward around 2:55 before the enemy jungler finishes their first clear.");
        } else {
            s.push_str("Prioritize clean CS through level 6 (target 70+ @ 10m) and trade around enemy cooldowns.");
        }
        s
    } else if my_traits.as_ref().map(|x| x.early_bully).unwrap_or(false) {
        format!(
            "{champ_label} spikes early{} — fight for level-2 push and punish CS, but drop a river/tri-bush ward at ~2:55 before extending.",
            enemy_lane.map(|e| format!(" into {e}")).unwrap_or_default()
        )
    } else {
        format!(
            "Focus on clean CS @ 10 (70+) and avoid coin-flip skirmishes before your 1-item spike{}.",
            enemy_lane.map(|e| format!(" vs {e}")).unwrap_or_default()
        )
    };

    let mid_plan = if !scalers.is_empty() {
        format!(
            "Enemy scaling threats ({}) — rotate mid after first bot tower (~13–15m), swap to Farsight (Blue), and force Dragon/Herald fights on your 2-item spike.",
            scalers.join(", ")
        )
    } else if !divers.is_empty() {
        format!(
            "Enemy dive threats ({}) punish solo sidelaning — catch side waves only up to river, stay mid with your support, and hold defensive mobility until they commit.",
            divers.join(", ")
        )
    } else {
        "Rotate mid once bot tower falls, shove mid wave 60s before Dragon/Baron, and avoid unwarded river face-checks with a bounty.".to_string()
    };

    let win_con = if !pivots.is_empty() {
        let first_p = &pivots[0];
        format!(
            "Key item pivot: {} ({}). Protect your shutdown between 14:00–25:00.",
            first_p["item"].as_str().unwrap_or(""),
            first_p["category"].as_str().unwrap_or("")
        )
    } else {
        "Play around objective timers (shove mid → base → setup vision 30s early) and convert early gold leads without gifting shutdowns.".to_string()
    };

    let focus_reminders: Vec<String> = active_focuses
        .iter()
        .filter_map(|f| {
            let title = f["title"].as_str()?;
            let rule = f["rule"].as_str().unwrap_or("");
            Some(format!("{title}: {rule}"))
        })
        .collect();

    let comp_warnings: Vec<String> = {
        let mut w = Vec::new();
        if ally_ad >= 4 && ally_ap == 0 && ally_hybrid == 0 {
            w.push("Full AD team comp — enemy frontline will stack armor early.".to_string());
        } else if ally_ap >= 4 && ally_ad == 0 && ally_hybrid == 0 {
            w.push("Full AP team comp — enemy team gets huge value from Magic Resist.".to_string());
        }
        if ally_tanks == 0 && input.allies.len() >= 4 {
            w.push("Low frontline — play front-to-back around vision rather than blind engages.".to_string());
        }
        if input.allies.len() >= 4 && (ally_cc == 0 || (ally_cc == 1 && !ally_has_engage)) {
            w.push("Low hard CC — play around objective setups rather than chasing picks.".to_string());
        }
        w
    };

    // 6. 5v5 Synergy & Counter Matrix + Selected Pick Summary Card
    let active_champ: Option<String> = my_champ
        .map(String::from)
        .or_else(|| {
            recommendations
                .first()
                .and_then(|(_, v)| v["champion"].as_str().map(String::from))
        });

    let active_norm = active_champ.as_deref().map(norm_champ).unwrap_or_default();
    let active_traits = active_champ.as_deref().map(traits_of);

    let standard_roles = ["top", "jungle", "mid", "adc", "support"];

    let normalize_slots = |provided: &[DraftSlot], fallback_list: &[String], anchor_champ: Option<&str>| -> Vec<(String, Option<String>, bool)> {
        if !provided.is_empty() {
            let needs_infer = provided
                .iter()
                .any(|s| !standard_roles.contains(&s.role.trim().to_lowercase().as_str()));
            if needs_infer {
                let entries: Vec<(Option<&str>, String, bool)> = provided
                    .iter()
                    .take(5)
                    .map(|s| {
                        (
                            s.champion.as_deref().map(str::trim).filter(|x| !x.is_empty()),
                            s.role.trim().to_lowercase(),
                            s.locked,
                        )
                    })
                    .collect();
                let infer_input: Vec<(Option<&str>, &str, i64, i64)> = entries
                    .iter()
                    .map(|(ch, r, _)| (*ch, r.as_str(), 0, 0))
                    .collect();
                let inferred = infer_team_roles(&infer_input);
                let mut by_role: HashMap<String, (Option<String>, bool)> = HashMap::new();
                for ((ch, _, locked), inf_role) in entries.into_iter().zip(inferred.into_iter()) {
                    by_role.insert(inf_role, (ch.map(String::from), locked));
                }
                return standard_roles
                    .iter()
                    .map(|&r| {
                        let (ch, locked) = by_role.remove(r).unwrap_or((None, false));
                        (r.to_string(), ch, locked)
                    })
                    .collect();
            }

            let mut by_role: HashMap<String, (Option<String>, bool)> = HashMap::new();
            for s in provided {
                let r = s.role.trim().to_lowercase();
                let ch = s.champion.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(String::from);
                if standard_roles.contains(&r.as_str()) {
                    by_role.insert(r, (ch, s.locked));
                }
            }
            return standard_roles
                .iter()
                .map(|&r| {
                    let (ch, locked) = by_role.remove(r).unwrap_or((None, false));
                    (r.to_string(), ch, locked)
                })
                .collect();
        }

        // Fallback: use exact role-affinity solver with anchor_champ pinned to `role`
        let mut names: Vec<(String, String)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        if let Some(ac) = anchor_champ {
            let trimmed = ac.trim();
            if !trimmed.is_empty() && seen.insert(norm_champ(trimmed)) {
                names.push((trimmed.to_string(), role.clone()));
            }
        }
        for name in fallback_list {
            let trimmed = name.trim();
            if !trimmed.is_empty() && seen.insert(norm_champ(trimmed)) {
                names.push((trimmed.to_string(), String::new()));
            }
        }
        let infer_input: Vec<(Option<&str>, &str, i64, i64)> = names
            .iter()
            .take(5)
            .map(|(ch, r)| (Some(ch.as_str()), r.as_str(), 0, 0))
            .collect();
        let inferred = infer_team_roles(&infer_input);
        let mut by_role: HashMap<String, String> = HashMap::new();
        for ((ch, _), inf_r) in names.into_iter().take(5).zip(inferred.into_iter()) {
            by_role.insert(inf_r, ch);
        }
        standard_roles
            .iter()
            .map(|&r| {
                let ch = by_role.remove(r);
                let locked = ch.is_some();
                (r.to_string(), ch, locked)
            })
            .collect()
    };

    let ally_lineup = normalize_slots(&input.ally_slots, &input.allies, active_champ.as_deref());
    let enemy_lineup = normalize_slots(&input.enemy_slots, &input.enemies, enemy_lane);

    let score_ally_synergy = |ally_name: Option<&str>, ally_role: &str| -> (f64, String, bool) {
        let Some(ally) = ally_name else {
            return (2.5, "Blind avg".to_string(), true);
        };
        let Some(ref mt) = active_traits else {
            return (2.5, "Baseline".to_string(), false);
        };
        let at = traits_of(ally);
        let mut s = 2.6_f64;
        let mut tag = "Balanced".to_string();

        if role == "adc" && ally_role == "support" {
            if active_norm == "lucian" && (norm_champ(ally) == "nami" || norm_champ(ally) == "milio" || at.enchanter) {
                s += 1.7;
                tag = "Signature duo".to_string();
            } else if matches!(active_norm.as_str(), "kaisa" | "samira" | "draven" | "tristana" | "lucian") && at.engage_supp {
                s += 1.4;
                tag = "All-in duo".to_string();
            } else if matches!(active_norm.as_str(), "jinx" | "kogmaw" | "twitch" | "vayne" | "smolder") && at.enchanter {
                s += 1.4;
                tag = "Peel duo".to_string();
            } else if mt.early_bully && at.early_bully {
                s += 0.9;
                tag = "Lane bully".to_string();
            } else if mt.scaler && at.scaler {
                s -= 0.5;
                tag = "Slow lane".to_string();
            }
        } else {
            if at.tank && matches!(mt.archetype, BuildArchetype::CritAdc | BuildArchetype::OnHitAdc | BuildArchetype::ApCarry) {
                s += 0.9;
                tag = "Frontline".to_string();
            }
            if at.hard_cc && !mt.tank {
                s += 0.6;
                if tag == "Balanced" {
                    tag = "CC setup".to_string();
                }
            }
            if at.enchanter && matches!(mt.archetype, BuildArchetype::CritAdc | BuildArchetype::OnHitAdc) {
                s += 0.7;
                if tag == "Balanced" {
                    tag = "Peel buff".to_string();
                }
            }
            match (mt.dmg, at.dmg) {
                (DamageType::Ad, DamageType::Ap) | (DamageType::Ap, DamageType::Ad) => {
                    s += 0.5;
                    if tag == "Balanced" {
                        tag = "Mixed dmg".to_string();
                    }
                }
                (DamageType::Ad, DamageType::Ad) if ally_ad >= 4 && ally_ap == 0 => {
                    s -= 0.7;
                    tag = "Full AD risk".to_string();
                }
                (DamageType::Ap, DamageType::Ap) if ally_ap >= 4 && ally_ad == 0 => {
                    s -= 0.8;
                    tag = "Full AP risk".to_string();
                }
                _ => {}
            }
            if mt.early_bully && at.early_bully {
                s += 0.4;
                if tag == "Balanced" {
                    tag = "Early tempo".to_string();
                }
            }
        }
        (round_dec(s.clamp(0.8, 4.9), 1), tag, false)
    };

    let opgg_h2h_wr: Option<f64> = opgg_data
        .and_then(|v| v["headToHead"]["winRate"].as_f64())
        .or_else(|| candidate_signals.get(&active_norm).and_then(|s| s.head_to_head_wr));

    let score_enemy_counter = |enemy_name: Option<&str>, enemy_role: &str| -> (f64, String, bool) {
        let Some(enemy) = enemy_name else {
            let blind_s = if active_traits.as_ref().map(|t| t.blind_safe).unwrap_or(false) {
                3.1
            } else {
                2.3
            };
            return (blind_s, "Blind avg".to_string(), true);
        };
        let is_lane_opp = enemy_role == role;
        if is_lane_opp {
            if let Some(wr) = opgg_h2h_wr {
                let s = round_dec((2.6 + (wr - 50.0) * 0.25).clamp(0.7, 4.9), 1);
                return (s, format!("{wr:.1}% OP.GG"), false);
            }
        }
        let Some(ref mt) = active_traits else {
            return (2.5, "Even".to_string(), false);
        };
        let et = traits_of(enemy);
        let mut s = 2.6_f64;
        let mut tag = "Skill matchup".to_string();

        if matches!(mt.archetype, BuildArchetype::OnHitAdc) && et.tank {
            s += 1.2;
            tag = "Tank shred".to_string();
        } else if matches!(mt.archetype, BuildArchetype::CritAdc | BuildArchetype::LethalityAd) && et.tank {
            s -= 0.5;
            tag = "Armor stack".to_string();
        }
        if mt.early_bully && et.scaler {
            s += 0.9;
            tag = "Punish early".to_string();
        } else if mt.scaler && et.early_bully {
            s -= 0.7;
            tag = "Early threat".to_string();
        }
        if et.dive && matches!(mt.archetype, BuildArchetype::CritAdc | BuildArchetype::OnHitAdc | BuildArchetype::ApCarry | BuildArchetype::Enchanter) {
            s -= 0.8;
            tag = "Dive risk".to_string();
        }
        if et.hard_cc && matches!(mt.archetype, BuildArchetype::CritAdc | BuildArchetype::OnHitAdc) {
            s -= 0.4;
            if tag == "Skill matchup" {
                tag = "Pick CC".to_string();
            }
        }
        if (mt.hard_cc || mt.engage_supp) && (et.dive || et.scaler) {
            s += 0.7;
            if tag == "Skill matchup" {
                tag = "Lockdown".to_string();
            }
        }
        if et.healing && !mt.healing {
            s -= 0.3;
            if tag == "Skill matchup" {
                tag = "Sustain".to_string();
            }
        }
        (round_dec(s.clamp(0.7, 4.9), 1), tag, false)
    };

    let mut matrix_rows = Vec::with_capacity(5);
    let mut syn_scores: Vec<f64> = Vec::new();
    let mut ctr_scores: Vec<f64> = Vec::new();
    let mut lane_counter_score = 2.6_f64;

    for i in 0..5 {
        let r = standard_roles[i];
        let (_, ref ally_ch, ally_locked) = ally_lineup[i];
        let (_, ref enemy_ch, enemy_locked) = enemy_lineup[i];
        let is_me = r == role;
        let is_lane_opp = r == role;

        let ally_cell = if is_me {
            json!({
                "champion": active_champ,
                "isMe": true,
                "locked": ally_locked,
                "blind": active_champ.is_none(),
                "score": Value::Null,
                "tag": "Your pick",
            })
        } else {
            let (sc, tag, blind) = score_ally_synergy(ally_ch.as_deref(), r);
            syn_scores.push(sc);
            json!({
                "champion": ally_ch,
                "isMe": false,
                "locked": ally_locked,
                "blind": blind,
                "score": sc,
                "tag": tag,
            })
        };

        let (c_sc, c_tag, c_blind) = score_enemy_counter(enemy_ch.as_deref(), r);
        ctr_scores.push(c_sc);
        if is_lane_opp {
            lane_counter_score = c_sc;
        }
        let enemy_cell = json!({
            "champion": enemy_ch,
            "isLaneOpp": is_lane_opp,
            "locked": enemy_locked,
            "blind": c_blind,
            "score": c_sc,
            "tag": c_tag,
        });

        matrix_rows.push(json!({
            "role": r,
            "ally": ally_cell,
            "enemy": enemy_cell,
        }));
    }

    let syn_avg = if syn_scores.is_empty() {
        2.5
    } else {
        round_dec(syn_scores.iter().sum::<f64>() / syn_scores.len() as f64, 1)
    };
    let ctr_avg = if ctr_scores.is_empty() {
        2.5
    } else {
        round_dec(ctr_scores.iter().sum::<f64>() / ctr_scores.len() as f64, 1)
    };

    // Derive selected champion summary metrics
    let active_rec = recommendations
        .iter()
        .find(|(_, v)| v["champion"].as_str().map(norm_champ).as_deref() == Some(active_norm.as_str()));
    let active_pred_wr = active_rec
        .and_then(|(wr, _)| Some(*wr))
        .unwrap_or_else(|| round_dec((46.0 + (syn_avg + ctr_avg) * 1.1).clamp(44.0, 58.0), 1));
    let overall_score = round_dec(((active_pred_wr - 43.0) / 14.0 * 4.0 + 0.7).clamp(0.8, 4.9), 1);

    let mut laning_score = lane_counter_score;
    if let Some(ref mt) = active_traits {
        if mt.early_bully {
            laning_score += 0.5;
        }
        if mt.scaler && !mt.early_bully {
            laning_score -= 0.3;
        }
    }
    if role == "adc" {
        if let Some(sup_syn) = matrix_rows[4]["ally"]["score"].as_f64() {
            laning_score = (laning_score * 0.65) + (sup_syn * 0.35);
        }
    }
    let laning_score = round_dec(laning_score.clamp(0.8, 4.9), 1);

    let (personal_games, personal_wins) = records
        .iter()
        .filter(|g| !g.remake && norm_champ(&g.champion) == active_norm)
        .fold((0usize, 0usize), |(g_cnt, w_cnt), g| {
            (g_cnt + 1, w_cnt + if g.win { 1 } else { 0 })
        });
    let personal_wr = if personal_games > 0 {
        Some(round_dec(100.0 * personal_wins as f64 / personal_games as f64, 1))
    } else {
        None
    };
    let active_mast = mastery_map.get(&active_norm).copied();
    let ad_weight = ally_ad as f64 + 0.5 * ally_hybrid as f64;
    let total_dmg_slots = (ally_ad + ally_ap + ally_hybrid).max(1) as f64;
    let ad_ratio_pct = round_dec(100.0 * ad_weight / total_dmg_slots, 1);

    let ally_early_cnt = ally_lineup
        .iter()
        .filter_map(|(_, ch, _)| ch.as_deref())
        .filter(|c| traits_of(c).early_bully)
        .count() as f64;
    let enemy_early_cnt = enemy_lineup
        .iter()
        .filter_map(|(_, ch, _)| ch.as_deref())
        .filter(|c| traits_of(c).early_bully)
        .count() as f64;
    let early_strength = round_dec((2.6 + (ally_early_cnt - enemy_early_cnt) * 0.65).clamp(0.8, 4.9), 1);

    // 7. Ban Phase Recommendations (Top 10 Role Bans + Top 10 Overall Bans, excluding already banned/picked/my main)
    let role_ban_pool: &[&str] = match role.as_str() {
        "adc" => &[
            "Caitlyn", "Draven", "Smolder", "Jinx", "Miss Fortune", "Xayah", "Twitch", "Sivir",
            "Zeri", "Samira", "Nilah", "Kog'Maw",
        ],
        "support" => &[
            "Blitzcrank", "Nautilus", "Thresh", "Lux", "Morgana", "Pyke", "Lulu", "Milio",
            "Soraka", "Leona", "Zyra", "Nami",
        ],
        "jungle" => &[
            "Viego", "Amumu", "Nocturne", "Kayn", "Master Yi", "Briar", "Shaco", "Lee Sin",
            "Kha'Zix", "Evelynn", "Graves", "Ekko",
        ],
        "mid" => &[
            "Zed", "Yasuo", "Yone", "Malzahar", "Syndra", "Ahri", "Sylas", "LeBlanc",
            "Katarina", "Fizz", "Viktor", "Mel",
        ],
        "top" => &[
            "Darius", "Aatrox", "Mordekaiser", "Ambessa", "Illaoi", "Yorick", "Jax", "Fiora",
            "Riven", "Malphite", "Sett", "Garen",
        ],
        _ => &[
            "Caitlyn", "Draven", "Smolder", "Jinx", "Blitzcrank", "Zed", "Yone", "Darius",
            "Viego", "Lux",
        ],
    };
    let overall_ban_pool: &[&str] = &[
        "Mel", "Yone", "Lux", "Amumu", "Darius", "Zed", "Smolder", "Viego", "Blitzcrank",
        "Draven", "Malzahar", "Aatrox", "Yasuo", "Nocturne",
    ];
    let filter_bans = |pool: &[&str]| -> Vec<Value> {
        pool.iter()
            .filter(|&&c| {
                let nk = norm_champ(c);
                !unavailable.contains(&nk) && my_champ_norm.as_deref() != Some(nk.as_str())
            })
            .take(10)
            .enumerate()
            .map(|(i, &c)| json!({ "rank": i + 1, "champion": c }))
            .collect()
    };
    let ban_recommendations = json!({
        "roleBans": filter_bans(role_ban_pool),
        "overallBans": filter_bans(overall_ban_pool),
    });

    let mut opgg_out = opgg_data.cloned().unwrap_or(Value::Null);
    let enemy_laner_bully = enemy_lane.map(|e| traits_of(e).early_bully).unwrap_or(false);
    let rune_adaptations = if !opgg_out.is_null() {
        adapt_opgg_runes_for_comp(&mut opgg_out, tanks.len(), hard_cc.len(), enemy_laner_bully)
    } else {
        Vec::new()
    };

    json!({
        "role": role,
        "style": style,
        "myChampion": my_champ,
        "activeChampion": active_champ,
        "enemyLaner": enemy_lane,
        "selectedSummary": {
            "champion": active_champ,
            "overallScore": overall_score,
            "predictedWinRate": active_pred_wr,
            "laningScore": laning_score,
            "masteryPoints": active_mast.map(|m| m.points),
            "masteryLevel": active_mast.map(|m| m.level),
            "personalWr": personal_wr,
            "personalGames": personal_games,
            "synergyAvg": syn_avg,
            "counterAvg": ctr_avg,
            "adRatioPct": ad_ratio_pct,
            "earlyStrength": early_strength,
        },
        "matchupMatrix": matrix_rows,
        "banRecommendations": ban_recommendations,
        "teamProfile": {
            "ad": ally_ad,
            "ap": ally_ap,
            "hybrid": ally_hybrid,
            "tanks": ally_tanks,
            "hardCc": ally_cc,
            "adRatioPct": ad_ratio_pct,
            "warnings": comp_warnings,
        },
        "enemyThreats": threats,
        "situationalPivots": pivots,
        "recommendations": recommendations.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
        "opgg": opgg_out,
        "runeAdaptations": rune_adaptations,
        "gamePlan": {
            "early": early_plan,
            "mid": mid_plan,
            "winCondition": win_con,
            "focusReminders": focus_reminders,
        },
    })
}

/// Adapts OP.GG minor runes and defensive stat shards to the live enemy team comp so 1-click LCU
/// rune import automatically applies anti-tank / anti-CC / anti-bully tweaks.
pub(crate) fn adapt_opgg_runes_for_comp(
    opgg: &mut Value,
    enemy_tanks: usize,
    enemy_hard_cc: usize,
    enemy_laner_is_bully: bool,
) -> Vec<String> {
    let mut notes = Vec::new();
    let Some(runes) = opgg.get_mut("runes").and_then(|v| v.as_object_mut()) else {
        return notes;
    };

    // 1. Precision Row 3: Cut Down (8017) vs Coup de Grace (8014)
    if let Some(primary) = runes.get_mut("primary").and_then(|v| v.as_array_mut()) {
        if enemy_tanks >= 2 {
            if let Some(slot) = primary.iter_mut().find(|x| x.as_str() == Some("Coup de Grace")) {
                *slot = json!("Cut Down");
                if let Some(ids) = runes.get_mut("primaryIds").and_then(|v| v.as_array_mut()) {
                    for id in ids.iter_mut() {
                        if id.as_i64() == Some(8014) {
                            *id = json!(8017);
                        }
                    }
                }
                notes.push("Cut Down (2+ tanks)".to_string());
            }
        } else if enemy_tanks == 0 {
            if let Some(slot) = primary.iter_mut().find(|x| x.as_str() == Some("Cut Down")) {
                *slot = json!("Coup de Grace");
                if let Some(ids) = runes.get_mut("primaryIds").and_then(|v| v.as_array_mut()) {
                    for id in ids.iter_mut() {
                        if id.as_i64() == Some(8017) {
                            *id = json!(8014);
                        }
                    }
                }
                notes.push("Coup de Grace (0 tanks)".to_string());
            }
        }
    }

    // 2. Defensive Stat Shard (Row 3): 5013 Tenacity & Slow Resist vs 5011 Flat HP vs 5001 Scaling HP
    let target_shard: Option<(i64, &str)> = if enemy_hard_cc >= 3 {
        Some((5013, "Tenacity shard (3+ CC)"))
    } else if enemy_laner_is_bully {
        Some((5011, "Flat HP shard (lane bully)"))
    } else {
        None
    };

    if let Some((shard_id, note)) = target_shard {
        let mut shards: Vec<i64> = runes
            .get("statModIds")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
            .unwrap_or_default();
        if shards.len() >= 3 {
            if shards[2] != shard_id {
                shards[2] = shard_id;
                runes.insert("statModIds".to_string(), json!(shards));
                notes.push(note.to_string());
            }
        } else {
            runes.insert("statModIds".to_string(), json!([5005, 5008, shard_id]));
            notes.push(note.to_string());
        }
    }

    if !notes.is_empty() {
        runes.insert("adaptations".to_string(), json!(notes));
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_game(champ: &str, role: &str, win: bool, gd15: f64) -> GameRecord {
        GameRecord {
            match_id: "NA1_1".into(),
            start: 1_700_000_000_000,
            end: 1_700_001_680_000,
            queue: "ranked_solo".into(),
            remake: false,
            win,
            champion: champ.into(),
            role: Some(role.into()),
            minutes: 28.0,
            kills: 8,
            deaths: 2,
            assists: 6,
            cs_per_min: 7.5,
            gold_per_min: 465.0,
            damage_per_min: 1000.0,
            damage_share: Some(30.0),
            kill_participation: Some(65.0),
            vision_per_min: 0.85,
            control_wards: 2,
            time_dead_pct: 4.5,
            kda: "8/2/6".into(),
            vs: Some("Jinx".into()),
            cs_at_10: Some(74.0),
            cs_diff_at_10: Some(8.0),
            gold_diff_at_10: Some(450.0),
            gold_diff_at_15: Some(gd15),
            xp_diff_at_15: Some(300.0),
            team_gold_diff_at_15: Some(1200.0),
            death_events: None,
        }
    }

    #[test]
    fn combines_mortal_reminder_instead_of_recommending_both_last_whisper_items() {
        let input = DraftInput {
            my_role: "adc".into(),
            my_champion: Some("Lucian".into()),
            enemy_laner: Some("Smolder".into()),
            allies: vec!["Garen".into(), "Viego".into(), "Zed".into(), "Lucian".into(), "Nami".into()],
            enemies: vec!["Aatrox".into(), "Amumu".into(), "Malzahar".into(), "Smolder".into(), "Soraka".into()],
            bans: vec!["Caitlyn".into()],
            ally_slots: vec![],
            enemy_slots: vec![],
            style: None,
        };
        let recs = vec![sample_game("Lucian", "adc", true, 900.0)];
        let res = analyze_draft(&input, &recs, &[], None, &HashMap::new(), &[]);
        let pivots = res["situationalPivots"].as_array().unwrap();
        let cats: Vec<&str> = pivots.iter().filter_map(|p| p["category"].as_str()).collect();
        assert!(cats.iter().any(|c| c.contains("Anti-Heal + Armor Pen")));
        assert!(!cats.contains(&"Anti-Tank"));
        assert!(cats.contains(&"CC Survival"));

        // Verify 5v5 matrix, ban recommendations & summary are generated cleanly
        let matrix = res["matchupMatrix"].as_array().unwrap();
        assert_eq!(matrix.len(), 5);
        assert_eq!(matrix[3]["ally"]["isMe"], true);
        assert!(matrix[3]["ally"]["score"].is_null());
        assert!(matrix[4]["ally"]["score"].as_f64().unwrap() >= 4.0); // Lucian + Nami signature duo
        assert!(res["selectedSummary"]["synergyAvg"].as_f64().unwrap() > 2.5);
        let role_bans = res["banRecommendations"]["roleBans"].as_array().unwrap();
        assert!(!role_bans.is_empty());
        assert!(role_bans.iter().all(|b| b["champion"] != "Caitlyn")); // already banned
    }

    #[test]
    fn uses_mastery_and_opgg_counter_signal_in_five_factor_predictions() {
        let input = DraftInput {
            my_role: "adc".into(),
            my_champion: None,
            enemy_laner: Some("Smolder".into()),
            allies: vec!["Garen".into(), "Viego".into(), "Zed".into(), "Nautilus".into()],
            enemies: vec!["Ornn".into(), "Amumu".into(), "Smolder".into()],
            bans: vec!["Lucian".into()],
            ally_slots: vec![],
            enemy_slots: vec![],
            style: Some("lane".into()),
        };
        let masteries = vec![
            ChampionMastery { champion_id: 145, champion: "Kai'Sa".into(), level: 7, points: 95_000 },
            ChampionMastery { champion_id: 236, champion: "Lucian".into(), level: 7, points: 120_000 },
        ];
        let mut signals = HashMap::new();
        signals.insert(
            "kaisa".into(),
            CandidateMatchupSignal {
                head_to_head_wr: Some(53.4),
                head_to_head_games: 1800,
                lane_advantage: Some("Kai'Sa".into()),
            },
        );
        let res = analyze_draft(&input, &[], &masteries, None, &signals, &[]);
        let list = res["recommendations"].as_array().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["champion"], "Kai'Sa");
        assert!(list[0]["predictedWinRate"].as_f64().unwrap() > 54.0);
        let factors = list[0]["factors"].as_array().unwrap();
        assert!(factors.len() >= 3);
        assert_eq!(res["selectedSummary"]["champion"], "Kai'Sa");
        assert!(res["matchupMatrix"][3]["enemy"]["score"].as_f64().unwrap() >= 3.3);
    }

    #[test]
    fn style_tilts_lane_vs_team_weights() {
        // Full-AD allies + enemy frontline tanks: Kai'Sa gets huge Team Comp / AD-AP fix bonus,
        // while Lucian (early bully + strong OP.GG lane counter) gets huge Lane bonus.
        let make_input = |style: &str| DraftInput {
            my_role: "adc".into(),
            my_champion: None,
            enemy_laner: Some("Smolder".into()),
            allies: vec!["Garen".into(), "Viego".into(), "Zed".into(), "Nautilus".into()],
            enemies: vec!["Ornn".into(), "Amumu".into(), "Smolder".into()],
            bans: vec![],
            ally_slots: vec![],
            enemy_slots: vec![],
            style: Some(style.into()),
        };
        let masteries = vec![
            ChampionMastery { champion_id: 236, champion: "Lucian".into(), level: 7, points: 80_000 },
            ChampionMastery { champion_id: 145, champion: "Kai'Sa".into(), level: 7, points: 80_000 },
        ];
        let mut signals = HashMap::new();
        signals.insert(
            "lucian".into(),
            CandidateMatchupSignal {
                head_to_head_wr: Some(55.0),
                head_to_head_games: 2000,
                lane_advantage: Some("Lucian".into()),
            },
        );
        signals.insert(
            "kaisa".into(),
            CandidateMatchupSignal {
                head_to_head_wr: Some(50.2),
                head_to_head_games: 1800,
                lane_advantage: None,
            },
        );

        let lane_res = analyze_draft(&make_input("lane"), &[], &masteries, None, &signals, &[]);
        let team_res = analyze_draft(&make_input("team"), &[], &masteries, None, &signals, &[]);

        let find_wr = |res: &Value, champ: &str| -> f64 {
            res["recommendations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["champion"] == champ)
                .unwrap()["predictedWinRate"]
                .as_f64()
                .unwrap()
        };

        let lucian_lane = find_wr(&lane_res, "Lucian");
        let lucian_team = find_wr(&team_res, "Lucian");
        let kaisa_lane = find_wr(&lane_res, "Kai'Sa");
        let kaisa_team = find_wr(&team_res, "Kai'Sa");

        assert_eq!(lane_res["style"], "lane");
        assert_eq!(team_res["style"], "team");
        assert!(lucian_lane > lucian_team, "Lane style should boost Lucian ({lucian_lane} vs {lucian_team})");
        assert!(kaisa_team > kaisa_lane, "Team style should boost Kai'Sa ({kaisa_team} vs {kaisa_lane})");
    }

    #[test]
    fn adapts_minor_runes_and_shards_for_tanks_and_cc() {
        let mut opgg_tanks = json!({
            "runes": {
                "primary": ["Presence of Mind", "Legend: Bloodline", "Coup de Grace"],
                "primaryIds": [8005, 8009, 9103, 8014],
                "statModIds": [5005, 5008, 5001]
            }
        });
        let notes = adapt_opgg_runes_for_comp(&mut opgg_tanks, 2, 3, false);
        assert!(notes.iter().any(|n| n.contains("Cut Down")));
        assert!(notes.iter().any(|n| n.contains("Tenacity")));
        assert_eq!(opgg_tanks["runes"]["primary"][2], "Cut Down");
        assert_eq!(opgg_tanks["runes"]["primaryIds"][3], 8017);
        assert_eq!(opgg_tanks["runes"]["statModIds"][2], 5013);

        let mut opgg_squishy = json!({
            "runes": {
                "primary": ["Presence of Mind", "Legend: Bloodline", "Cut Down"],
                "primaryIds": [8005, 8009, 9103, 8017],
                "statModIds": [5005, 5008, 5001]
            }
        });
        let notes2 = adapt_opgg_runes_for_comp(&mut opgg_squishy, 0, 1, true);
        assert!(notes2.iter().any(|n| n.contains("Coup de Grace")));
        assert!(notes2.iter().any(|n| n.contains("Flat HP")));
        assert_eq!(opgg_squishy["runes"]["primary"][2], "Coup de Grace");
        assert_eq!(opgg_squishy["runes"]["primaryIds"][3], 8014);
        assert_eq!(opgg_squishy["runes"]["statModIds"][2], 5011);
    }

    #[test]
    fn infers_enemy_roles_for_exact_live_champ_select_comp() {
        // Exact scrambled enemy pick order from live Ranked Champ Select where LCU hides enemy assignedPosition:
        let scrambled = [
            (Some("Miss Fortune"), "", 0, 0),
            (Some("Syndra"), "", 0, 0),
            (Some("Kayn"), "", 0, 0),
            (Some("Trundle"), "", 0, 0),
            (Some("Tahm Kench"), "", 0, 0),
        ];
        let roles = infer_team_roles(&scrambled);
        assert_eq!(roles, vec!["adc", "mid", "jungle", "top", "support"]);

        // Smite (spell ID 11) must hard-lock Jungle even for flex champs
        let with_smite = [
            (Some("Gangplank"), "", 4, 12),
            (Some("Ekko"), "", 4, 11),
            (Some("Naafiri"), "", 4, 14),
            (Some("Kai'Sa"), "", 4, 21),
            (Some("Leona"), "", 4, 14),
        ];
        assert_eq!(
            infer_team_roles(&with_smite),
            vec!["top", "jungle", "mid", "adc", "support"]
        );
    }

    #[test]
    fn on_hit_adc_avoids_mortal_reminder_plus_terminus_conflict_and_leona_is_not_low_cc() {
        let input = DraftInput {
            my_role: "adc".into(),
            my_champion: Some("Kai'Sa".into()),
            enemy_laner: Some("Miss Fortune".into()),
            allies: vec![
                "Gangplank".into(),
                "Ekko".into(),
                "Naafiri".into(),
                "Kai'Sa".into(),
                "Leona".into(),
            ],
            enemies: vec![
                "Trundle".into(),
                "Kayn".into(),
                "Syndra".into(),
                "Miss Fortune".into(),
                "Tahm Kench".into(),
            ],
            bans: vec![],
            ally_slots: vec![],
            enemy_slots: vec![],
            style: Some("balanced".into()),
        };
        let res = analyze_draft(&input, &[], &[], None, &HashMap::new(), &[]);
        // Damage profile counts must sum to 5 (2 AD + 2 AP + 1 Hybrid = 5, 1 Tank)
        assert_eq!(res["teamProfile"]["ad"], 2);
        assert_eq!(res["teamProfile"]["ap"], 2);
        assert_eq!(res["teamProfile"]["hybrid"], 1);
        assert_eq!(res["teamProfile"]["tanks"], 1);

        // Leona engage support should NEVER trigger "Low hard CC"
        let warnings = res["teamProfile"]["warnings"].as_array().unwrap();
        assert!(warnings.iter().all(|w| !w.as_str().unwrap_or("").contains("Low hard CC")));

        // On-Hit Kai'Sa should NOT be told to finish Mortal Reminder alongside Terminus
        let pivots = res["situationalPivots"].as_array().unwrap();
        let items: Vec<&str> = pivots.iter().filter_map(|p| p["item"].as_str()).collect();
        assert!(items.iter().any(|i| i.contains("Terminus")));
        assert!(items.iter().all(|i| !i.contains("→ Mortal Reminder")));

        // Matrix must place Miss Fortune at ADC (row 3) and Trundle at TOP (row 0)
        let matrix = res["matchupMatrix"].as_array().unwrap();
        assert_eq!(matrix[0]["enemy"]["champion"], "Trundle");
        assert_eq!(matrix[1]["enemy"]["champion"], "Kayn");
        assert_eq!(matrix[2]["enemy"]["champion"], "Syndra");
        assert_eq!(matrix[3]["enemy"]["champion"], "Miss Fortune");
        assert_eq!(matrix[4]["enemy"]["champion"], "Tahm Kench");
    }
}
