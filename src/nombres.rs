//! Écriture des grands nombres (1,25 k, 3,4 M...) et des durées.

const SUFFIXES: [&str; 11] = ["", " k", " M", " G", " T", " P", " E", " Z", " Y", " R", " Q"];

/// Un montant, court : `950`, `12,3 k`, `4,56 M`... (virgule à la française).
pub fn court(v: f64) -> String {
    if !v.is_finite() {
        return "∞".into();
    }
    if v < 1000.0 {
        return format!("{}", v.max(0.0).floor() as u64);
    }
    let e = ((v.log10() / 3.0).floor() as usize).min(SUFFIXES.len() - 1);
    let m = v / 10f64.powi(3 * e as i32);
    let txt = if m < 10.0 {
        format!("{:.2}", (m * 100.0).floor() / 100.0)
    } else if m < 100.0 {
        format!("{:.1}", (m * 10.0).floor() / 10.0)
    } else {
        format!("{:.0}", m.floor())
    };
    format!("{}{}", txt.replace('.', ","), SUFFIXES[e])
}

/// Une durée en secondes : `42 s`, `5 min 03 s`, `2 h 13 min`.
pub fn duree(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s < 60 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min {:02} s", s / 60, s % 60)
    } else {
        format!("{} h {:02} min", s / 3600, (s % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn montants() {
        assert_eq!(court(0.0), "0");
        assert_eq!(court(999.9), "999");
        assert_eq!(court(1234.0), "1,23 k");
        assert_eq!(court(45_600.0), "45,6 k");
        assert_eq!(court(7_890_000.0), "7,89 M");
        assert_eq!(duree(3725.0), "1 h 02 min");
    }
}
