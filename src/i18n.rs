//! Langues et formatage des nombres.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
}

impl Lang {
    /// Choisit entre deux variantes (texte statique, String, etc.).
    pub fn t<T>(self, fr: T, en: T) -> T {
        match self {
            Lang::Fr => fr,
            Lang::En => en,
        }
    }

    pub fn toggle(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En => Lang::Fr,
        }
    }

    pub fn parse(s: &str) -> Option<Lang> {
        match s.to_ascii_lowercase().as_str() {
            "fr" | "francais" | "français" => Some(Lang::Fr),
            "en" | "english" | "anglais" => Some(Lang::En),
            _ => None,
        }
    }
}

/// Paire de textes statiques (français, anglais).
pub type Tr = [&'static str; 2];

pub fn tr(l: Lang, t: &Tr) -> &'static str {
    l.t(t[0], t[1])
}

fn group_thousands(int: u64, sep: char) -> String {
    let digits = int.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub fn decimal(l: Lang, n: f64, dec: usize) -> String {
    let s = format!("{n:.dec$}");
    if l == Lang::Fr { s.replace('.', ",") } else { s }
}

/// Entier lisible : 12 345 / 12,345 puis 1,23 M / 1.23 M…
pub fn num(l: Lang, n: f64) -> String {
    let n = if n.is_finite() { n } else { 0.0 };
    let units: &[(f64, &str)] = match l {
        Lang::Fr => &[(1e15, "Bd"), (1e12, "Bn"), (1e9, "Md"), (1e6, "M")],
        Lang::En => &[(1e15, "Qa"), (1e12, "T"), (1e9, "B"), (1e6, "M")],
    };
    for (v, u) in units {
        if n.abs() >= *v {
            return format!("{} {u}", decimal(l, n / v, 2));
        }
    }
    let sep = l.t(' ', ',');
    let s = group_thousands(n.abs().floor() as u64, sep);
    if n < 0.0 { format!("-{s}") } else { s }
}

/// Nombre avec décimales pour les petites valeurs (taux par seconde…).
pub fn rate(l: Lang, n: f64) -> String {
    if n.abs() < 10.0 {
        decimal(l, n, 1)
    } else {
        num(l, n)
    }
}

pub fn money(l: Lang, n: f64) -> String {
    let body = if n.abs() >= 1e6 {
        num(l, n)
    } else if n.abs() >= 1000.0 {
        let sep = l.t(' ', ',');
        let int = group_thousands(n.abs().floor() as u64, sep);
        let cents = ((n.abs().fract()) * 100.0).floor() as u64;
        let s = format!("{int}{}{cents:02}", l.t(',', '.'));
        if n < 0.0 { format!("-{s}") } else { s }
    } else {
        decimal(l, n, 2)
    };
    l.t(format!("{body} €"), format!("€{body}"))
}

pub fn percent(l: Lang, ratio: f64) -> String {
    l.t(
        format!("{} %", (ratio * 100.0).round()),
        format!("{}%", (ratio * 100.0).round()),
    )
}
