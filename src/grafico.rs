
use crate::nucleo::{analyze, demo_sessions, DEMO_CHRONIC};
/// Deterministic staircase chart of the demo week's daily load.
pub fn grafico_svg() -> String {
    let r = analyze(&demo_sessions(), DEMO_CHRONIC);
    let labels = ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"];
    let mx = r.daily.iter().cloned().fold(1.0f64, f64::max);
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\"><rect width=\"760\" height=\"420\" rx=\"24\" fill=\"#0b0f17\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#ebf0f8\">ARA 1703 — Daily training load (AU)</text>");
    for (i, d) in r.daily.iter().enumerate() {
        let h = 20.0 + d / mx * 250.0;
        let x = 44.0 + i as f64 * 100.0;
        s += &format!("<rect x=\"{:.0}\" y=\"{:.0}\" width=\"76\" height=\"{:.0}\" rx=\"10\" fill=\"#f472b6\" opacity=\"{:.2}\"/><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"700\" fill=\"#ebf0f8\" text-anchor=\"middle\">{:.0}</text><text x=\"{:.0}\" y=\"392\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#94a3b8\" text-anchor=\"middle\">{}</text>",
            x, 360.0 - h, h, 0.4 + i as f64 * 0.09, x + 38.0, 348.0 - h, d, x + 38.0, labels[i]);
    }
    s += &format!("<text x=\"36\" y=\"92\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#94a3b8\">Weekly load {:.0} AU · ACWR {:.2} · monotony {:.2}</text></svg>\n", r.total, r.acwr, r.monotony);
    s
}
