//! Réglages : chaque réglage garde sa valeur par défaut dans une constante du code ; `r!(NOM)`
//! lit la valeur en cours (la constante, ou ce qui est écrit dans `reglages.txt`, une ligne
//! `NOM=valeur` par réglage, à côté du jeu). Même principe que dans le metroidvania.
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::RwLock;

static CHANGES: RwLock<Option<HashMap<String, f32>>> = RwLock::new(None);

const FICHIER: &str = "reglages.txt";

/// Valeur en cours du réglage `nom` (défaut : `defaut`).
pub fn get(nom: &str, defaut: f32) -> f32 {
    if let Some(v) = test().iter().find(|(n, _)| n == nom).map(|x| x.1) {
        return v;
    }
    CHANGES.read().ok().and_then(|m| m.as_ref().and_then(|m| m.get(nom).copied())).unwrap_or(defaut)
}

/// Test : `PECHERIE_SET=NOM=v,NOM2=v` impose ces réglages (sans toucher à `reglages.txt`).
fn test() -> &'static [(String, f32)] {
    static T: std::sync::OnceLock<Vec<(String, f32)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        std::env::var("PECHERIE_SET")
            .unwrap_or_default()
            .split(',')
            .filter_map(|x| {
                let (n, v) = x.split_once('=')?;
                Some((n.trim().to_string(), v.trim().parse().ok()?))
            })
            .collect()
    })
}

/// Lancement de test en arrière-plan (capture `PECHERIE_CAPTURE`) : il ne touche jamais aux
/// fichiers de l'utilisateur (`reglages.txt`, `sauvegarde.json`).
pub fn test_arriere_plan() -> bool {
    std::env::var("PECHERIE_CAPTURE").is_ok()
}

/// Relit `reglages.txt` au lancement.
pub fn charger() {
    let Ok(txt) = std::fs::read_to_string(FICHIER) else { return };
    let mut m = HashMap::new();
    for l in txt.lines() {
        if let Some((k, v)) = l.split_once('=') {
            if let Ok(v) = v.trim().parse::<f32>() {
                m.insert(k.trim().to_string(), v);
            }
        }
    }
    if let Ok(mut c) = CHANGES.write() {
        *c = Some(m);
    }
    GENERATION.fetch_add(1, Ordering::Release);
}

/// Numéro des changements de réglages : chaque `charger` l'augmente, ce qui invalide les
/// valeurs gardées par `r!`.
static GENERATION: AtomicU64 = AtomicU64::new(1);

/// Valeur d'un réglage gardée à l'endroit d'un `r!` (relue seulement quand un réglage a changé).
pub struct Cache {
    generation: AtomicU64,
    valeur: AtomicU32,
}

impl Cache {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self { generation: AtomicU64::new(0), valeur: AtomicU32::new(0) }
    }

    #[inline]
    pub fn get(&self, nom: &str, defaut: f32) -> f32 {
        let g = GENERATION.load(Ordering::Acquire);
        if self.generation.load(Ordering::Acquire) == g {
            return f32::from_bits(self.valeur.load(Ordering::Relaxed));
        }
        let v = get(nom, defaut);
        self.valeur.store(v.to_bits(), Ordering::Relaxed);
        self.generation.store(g, Ordering::Release);
        v
    }
}

/// Valeur en cours d'un réglage déclaré en constante : `r!(VITESSE_HAMECON)`.
#[macro_export]
macro_rules! r {
    ($nom:ident) => {{
        static CACHE: $crate::reglages::Cache = $crate::reglages::Cache::new();
        CACHE.get(stringify!($nom), $nom)
    }};
}
