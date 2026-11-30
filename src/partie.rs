//! La partie : pièces, matériel, lieux ouverts, carnet des prises, héritage. Gardée dans
//! `sauvegarde.json` (toutes les 10 s et en quittant ; jamais pendant un test en arrière-plan).
//! Au lancement, le temps passé jeu fermé rapporte la moitié du revenu moyen (8 h au plus).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::donnees::{espece, APPAT, CRIEE, EPUISETTE, LIEUX, LIGNES, MATERIEL, MOULINET, NB_ESPECES, PROFONDEUR};
use crate::journal::Journal;
use crate::reglages;

const FICHIER: &str = "sauvegarde.json";

/// Part du revenu moyen gagnée jeu fermé.
const RENDEMENT_ABSENCE: f32 = 0.5;
/// Absence comptée au plus (h).
const ABSENCE_MAX_H: f32 = 8.0;
/// Gains de la manche à partir desquels l'héritage donne une écaille.
const SEUIL_HERITAGE: f32 = 1.0e6;
/// Valeur des prises dorées (fois plus).
pub const MULT_DORE: f64 = 10.0;

#[derive(Resource, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Partie {
    pub pieces: f64,
    /// Gagné depuis le dernier héritage.
    pub total_manche: f64,
    /// Gagné depuis le début.
    pub total: f64,
    pub niveaux: [u32; 6],
    /// Nombre de lieux ouverts (au moins 1).
    pub lieux: usize,
    /// Lieu où l'on pêche.
    pub lieu: usize,
    pub ecailles: u32,
    pub heritages: u32,
    /// Par espèce (lieu × 5 + rang) : prises, dont dorées.
    pub carnet: Vec<[u32; 2]>,
    pub prises: u64,
    /// Revenu moyen (pièces/s), lissé.
    pub revenu: f64,
    /// Heure de la dernière sauvegarde (s depuis 1970).
    pub sauvee_a: u64,
    pub temps_joue: f64,
    /// Gagné depuis la dernière mesure du revenu.
    #[serde(skip)]
    pub cumul: f64,
}

impl Default for Partie {
    fn default() -> Self {
        Self {
            pieces: 0.0,
            total_manche: 0.0,
            total: 0.0,
            niveaux: [0; 6],
            lieux: 1,
            lieu: 0,
            ecailles: 0,
            heritages: 0,
            carnet: vec![[0, 0]; LIEUX.len() * NB_ESPECES],
            prises: 0,
            revenu: 0.0,
            sauvee_a: 0,
            temps_joue: 0.0,
            cumul: 0.0,
        }
    }
}

/// Ce qu'a rapporté le temps passé jeu fermé (montré une fois au lancement).
#[derive(Resource, Default)]
pub struct Absence {
    pub gain: f64,
    pub duree: f64,
}

/// Quelque chose a changé que l'interface doit refaire (achat, nouvelle espèce...).
#[derive(Resource, Default)]
pub struct Changement(pub bool);

fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Effet du matériel `i` au niveau `n`.
pub fn effet(i: usize, n: u32) -> f64 {
    let n = n as f64;
    match i {
        LIGNES => 1.0 + n,
        MOULINET => 1.0 + 0.15 * n,
        APPAT => 5.0 + 2.0 * n,
        PROFONDEUR => (0.3 + 0.078 * n).min(1.0),
        CRIEE => 1.12f64.powf(n),
        EPUISETTE => 2.0 + n,
        _ => 0.0,
    }
}

impl Partie {
    pub fn niveau(&self, i: usize) -> u32 {
        self.niveaux[i]
    }

    pub fn cout(&self, i: usize) -> f64 {
        MATERIEL[i].cout * MATERIEL[i].facteur.powi(self.niveaux[i] as i32)
    }

    pub fn au_max(&self, i: usize) -> bool {
        self.niveaux[i] >= MATERIEL[i].max
    }

    pub fn peut_acheter(&self, i: usize) -> bool {
        !self.au_max(i) && self.pieces >= self.cout(i)
    }

    pub fn acheter(&mut self, i: usize) -> bool {
        if !self.peut_acheter(i) {
            return false;
        }
        self.pieces -= self.cout(i);
        self.niveaux[i] += 1;
        true
    }

    pub fn ouvrir_lieu(&mut self, j: usize) -> bool {
        if j != self.lieux || j >= LIEUX.len() || self.pieces < LIEUX[j].cout {
            return false;
        }
        self.pieces -= LIEUX[j].cout;
        self.lieux += 1;
        self.lieu = j;
        true
    }

    pub fn nb_lignes(&self) -> usize {
        effet(LIGNES, self.niveaux[LIGNES]) as usize
    }

    /// Multiplicateur de vitesse des hameçons.
    pub fn vitesse(&self) -> f32 {
        effet(MOULINET, self.niveaux[MOULINET]) as f32
    }

    pub fn poissons_max(&self) -> usize {
        effet(APPAT, self.niveaux[APPAT]) as usize
    }

    /// Plus l'appât est bon, plus les poissons viennent vite (multiplicateur de fréquence).
    pub fn appetit(&self) -> f32 {
        1.0 + 0.12 * self.niveaux[APPAT] as f32
    }

    /// Profondeur où descendent les lignes (0 : surface, 1 : fond).
    pub fn profondeur_max(&self) -> f32 {
        effet(PROFONDEUR, self.niveaux[PROFONDEUR]) as f32
    }

    pub fn mult_clic(&self) -> f64 {
        effet(EPUISETTE, self.niveaux[EPUISETTE])
    }

    pub fn especes_vues(&self) -> usize {
        self.carnet.iter().filter(|c| c[0] > 0).count()
    }

    /// Bonus des écailles (héritage).
    pub fn bonus_ecailles(&self) -> f64 {
        1.0 + 0.1 * self.ecailles as f64
    }

    /// Bonus du carnet : +3 % par espèce découverte.
    pub fn bonus_carnet(&self) -> f64 {
        1.0 + 0.03 * self.especes_vues() as f64
    }

    /// Tout ce qui multiplie les prises (sauf le clic et les dorés).
    pub fn mult_valeur(&self) -> f64 {
        LIEUX[self.lieu].mult * effet(CRIEE, self.niveaux[CRIEE]) * self.bonus_ecailles() * self.bonus_carnet()
    }

    pub fn valeur(&self, g: usize, dore: bool) -> f64 {
        espece(g).valeur * self.mult_valeur() * if dore { MULT_DORE } else { 1.0 }
    }

    /// Une prise : la gagne, la note au carnet. Rend le gain et si l'espèce est nouvelle.
    pub fn prise(&mut self, g: usize, dore: bool, au_clic: bool) -> (f64, bool) {
        let gain = self.valeur(g, dore) * if au_clic { self.mult_clic() } else { 1.0 };
        let nouvelle = self.carnet[g][0] == 0;
        self.carnet[g][0] += 1;
        if dore {
            self.carnet[g][1] += 1;
        }
        self.prises += 1;
        self.gagner(gain);
        (gain, nouvelle)
    }

    pub fn gagner(&mut self, v: f64) {
        self.pieces += v;
        self.total += v;
        self.total_manche += v;
        self.cumul += v;
    }

    /// Écailles que donnerait un héritage maintenant.
    pub fn ecailles_possibles(&self) -> u32 {
        (self.total_manche / r!(SEUIL_HERITAGE) as f64).sqrt().floor() as u32
    }

    /// Repart de zéro (pièces, matériel, lieux) contre des écailles, gardées pour toujours.
    pub fn heriter(&mut self) -> u32 {
        let n = self.ecailles_possibles();
        if n == 0 {
            return 0;
        }
        self.ecailles += n;
        self.heritages += 1;
        self.pieces = 0.0;
        self.total_manche = 0.0;
        self.niveaux = [0; 6];
        self.lieux = 1;
        self.lieu = 0;
        n
    }

    fn sauver(&mut self) {
        if reglages::test_arriere_plan() {
            return;
        }
        self.sauvee_a = maintenant();
        let Ok(txt) = serde_json::to_string_pretty(self) else { return };
        let tmp = format!("{FICHIER}.tmp");
        if std::fs::write(&tmp, txt).is_ok() {
            let _ = std::fs::rename(&tmp, FICHIER);
        }
    }
}

/// Absence comptée au plus (s).
pub fn absence_max() -> f64 {
    r!(ABSENCE_MAX_H) as f64 * 3600.0
}

/// Relit la sauvegarde (ou commence une partie) et compte les gains de l'absence.
/// Test : `PECHERIE_NEUVE=1` part d'une partie neuve, `PECHERIE_PIECES=n` donne n pièces,
/// `PECHERIE_LIEUX=n` ouvre n lieux (et pêche dans le dernier).
pub fn charger() -> (Partie, Absence) {
    let mut p: Partie = if std::env::var("PECHERIE_NEUVE").is_ok() {
        Partie::default()
    } else {
        std::fs::read_to_string(FICHIER).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    };
    p.carnet.resize(LIEUX.len() * NB_ESPECES, [0, 0]);
    p.lieux = p.lieux.clamp(1, LIEUX.len());
    p.lieu = p.lieu.min(p.lieux - 1);
    let mut absence = Absence::default();
    if p.sauvee_a > 0 {
        let ecoule = maintenant().saturating_sub(p.sauvee_a) as f64;
        let compte = ecoule.min(absence_max());
        let gain = p.revenu * compte * r!(RENDEMENT_ABSENCE) as f64;
        if ecoule >= 60.0 && gain >= 1.0 {
            p.gagner(gain);
            p.cumul = 0.0;
            absence = Absence { gain, duree: ecoule };
        }
    }
    if let Some(n) = std::env::var("PECHERIE_PIECES").ok().and_then(|n| n.parse::<f64>().ok()) {
        p.pieces += n;
    }
    if let Some(n) = std::env::var("PECHERIE_LIEUX").ok().and_then(|n| n.parse::<usize>().ok()) {
        p.lieux = n.clamp(1, LIEUX.len());
        p.lieu = p.lieux - 1;
    }
    (p, absence)
}

/// Mesure le revenu (moyenne glissante, toutes les 5 s), compte le temps de jeu, sauvegarde
/// toutes les 10 s.
pub fn suivre(time: Res<Time<Real>>, mut partie: ResMut<Partie>, mut mesure: Local<f32>, mut sauvegarde: Local<f32>) {
    let dt = time.delta_secs();
    partie.temps_joue += dt as f64;
    *mesure += dt;
    if *mesure >= 5.0 {
        let instant = partie.cumul / *mesure as f64;
        partie.revenu = if partie.revenu == 0.0 { instant } else { partie.revenu * 0.8 + instant * 0.2 };
        partie.cumul = 0.0;
        *mesure = 0.0;
    }
    *sauvegarde += dt;
    if *sauvegarde >= 10.0 {
        *sauvegarde = 0.0;
        partie.sauver();
    }
}

/// Sauvegarde en quittant (fenêtre fermée).
pub fn sauver_en_quittant(mut sortie: MessageReader<AppExit>, mut partie: ResMut<Partie>, mut journal: ResMut<Journal>) {
    if sortie.read().next().is_some() {
        partie.sauver();
        journal.noter(-1.0, "QUITTE (sauvegarde)");
        journal.vider();
    }
}
