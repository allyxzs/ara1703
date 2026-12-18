
//! Training-load core: session-RPE (Foster) weekly load, monotony, strain,
//! acute:chronic workload ratio (ACWR) and a recovery-balance score.
#[derive(Clone, Copy, Debug)]
pub struct Session { pub day: usize, pub minutes: f64, pub rpe: f64 }
impl Session { pub fn load(&self) -> f64 { self.minutes.max(0.0) * self.rpe.clamp(0.0, 10.0) } }

#[derive(Clone, Debug)]
pub struct Report {
    pub daily: [f64; 7], pub total: f64, pub monotony: f64, pub strain: f64,
    pub acwr: f64, pub rest_days: usize, pub hard_days: usize,
    pub zone: &'static str, pub balance: f64, pub recommendation: &'static str,
}

pub fn analyze(sessions: &[Session], chronic: f64) -> Report {
    let mut daily = [0.0f64; 7];
    let mut hard = [false; 7];
    for s in sessions {
        if s.day < 7 { daily[s.day] += s.load(); if s.rpe >= 8.0 { hard[s.day] = true; } }
    }
    let total: f64 = daily.iter().sum();
    let mean = total / 7.0;
    let var = daily.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / 7.0;
    let sd = var.sqrt();
    let monotony = if sd > 0.0 { mean / sd } else { 0.0 };
    let strain = total * monotony;
    let acwr = if chronic > 0.0 { total / chronic } else { 0.0 };
    let rest_days = daily.iter().filter(|d| **d == 0.0).count();
    let hard_days = hard.iter().filter(|h| **h).count();
    let (zone, recommendation) = if acwr < 0.8 { ("under", "build") }
        else if acwr <= 1.3 { ("sweet", "hold") }
        else if acwr <= 1.5 { ("caution", "ease") } else { ("risk", "cut") };
    // Balance: rest days and load variety help; monotony and ACWR extremes hurt.
    let mut balance = 55.0 + rest_days as f64 * 9.0 - (monotony - 1.0).max(0.0) * 14.0
        - (acwr - 1.05).abs() * 42.0 - (hard_days as f64 - 2.0).max(0.0) * 6.0;
    balance = balance.clamp(0.0, 100.0);
    Report { daily, total, monotony, strain, acwr, rest_days, hard_days, zone, balance, recommendation }
}

pub fn demo_sessions() -> Vec<Session> {
    vec![
        Session{day:0,minutes:60.0,rpe:7.0}, Session{day:2,minutes:80.0,rpe:7.0},
        Session{day:3,minutes:45.0,rpe:8.0}, Session{day:5,minutes:120.0,rpe:7.5},
        Session{day:6,minutes:40.0,rpe:5.0},
    ]
}
pub const DEMO_CHRONIC: f64 = 2100.0;

/// Synthetic week from page form values (sessions spread over the week).
pub fn synthetic_week(avg_minutes: f64, avg_rpe: f64, sessions: usize) -> Vec<Session> {
    let days = [0usize, 2, 3, 5, 6, 1, 4];
    let factors = [1.0, 1.25, 0.75, 1.8, 0.6, 0.9, 0.8];
    (0..sessions.min(7)).map(|i| Session {
        day: days[i], minutes: avg_minutes * factors[i],
        rpe: (avg_rpe + if i == 3 { 0.5 } else if i == 4 { -2.0 } else { 0.0 }).clamp(1.0, 10.0),
    }).collect()
}

fn num_after(text: &str, key: &str, from: usize) -> Option<(f64, usize)> {
    let pat = format!("\"{}\"", key);
    let i = text[from..].find(&pat)? + from + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok().map(|v| (v, i + colon + 1 + (rest[colon+1..].len() - s.len()) + end))
}

/// Parse {"chronic":2100,"sessions":[{"day":0,"minutes":60,"rpe":7},...]}
pub fn parse_input(text: &str) -> (Vec<Session>, f64) {
    let chronic = num_after(text, "chronic", 0).map(|(v, _)| v).unwrap_or(DEMO_CHRONIC);
    let mut sessions = Vec::new();
    let mut pos = 0;
    while let Some((day, p1)) = num_after(text, "day", pos) {
        let (minutes, p2) = num_after(text, "minutes", p1).unwrap_or((0.0, p1));
        let (rpe, p3) = num_after(text, "rpe", p2).unwrap_or((0.0, p2));
        sessions.push(Session { day: day as usize, minutes, rpe });
        pos = p3;
    }
    (sessions, chronic)
}

pub fn report_json(r: &Report) -> String {
    let labels = ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"];
    let values: Vec<String> = r.daily.iter().map(|d| format!("{}", d.round() as i64)).collect();
    let labs: Vec<String> = labels.iter().map(|l| format!("\"{}\"", l)).collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"total\",\"v\":\"{}\"}},{{\"k\":\"acwr\",\"v\":\"{:.2}\"}},{{\"k\":\"monotony\",\"v\":\"{:.2}\"}},{{\"k\":\"strain\",\"v\":\"{}\"}}],\"rows\":[{{\"k\":\"zone\",\"v\":\"@z_{}\"}},{{\"k\":\"rest\",\"v\":\"{}\"}},{{\"k\":\"hard\",\"v\":\"{}\"}},{{\"k\":\"balance\",\"v\":\"{:.0}\"}},{{\"k\":\"recommendation\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}}}}",
        r.total.round() as i64, r.acwr, r.monotony, r.strain.round() as i64,
        r.zone, r.rest_days, r.hard_days, r.balance, r.recommendation,
        values.join(","), labs.join(","))
}
pub fn demo_json() -> String { report_json(&analyze(&demo_sessions(), DEMO_CHRONIC)) }
