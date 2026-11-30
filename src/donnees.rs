//! Données du jeu : les lieux de pêche, leurs cinq espèces chacun, et le matériel à améliorer.

pub struct Espece {
    pub nom: &'static str,
    /// Couleurs du dos et du ventre (sRGB).
    pub dos: [f32; 3],
    pub ventre: [f32; 3],
    /// Demi-longueur (px).
    pub taille: f32,
    /// Valeur de base (pièces), avant les multiplicateurs.
    pub valeur: f64,
    /// Poids au tirage (plus il est petit, plus l'espèce est rare).
    pub poids: f32,
    /// Profondeur où elle commence à nager (0 : surface, 1 : fond).
    pub profondeur: f32,
    /// Vitesse de nage (px/s).
    pub vitesse: f32,
}

#[allow(clippy::too_many_arguments)]
const fn e(nom: &'static str, dos: [f32; 3], ventre: [f32; 3], taille: f32, valeur: f64, poids: f32, profondeur: f32, vitesse: f32) -> Espece {
    Espece { nom, dos, ventre, taille, valeur, poids, profondeur, vitesse }
}

pub struct Lieu {
    pub nom: &'static str,
    /// Prix pour l'ouvrir.
    pub cout: f64,
    /// Toutes les prises valent autant de fois plus.
    pub mult: f64,
    /// Haut et bas du ciel, de l'eau ; couleur du fond et des collines.
    pub ciel: [[f32; 3]; 2],
    pub eau: [[f32; 3]; 2],
    pub fond: [f32; 3],
    pub collines: [f32; 3],
    pub especes: [Espece; 5],
}

pub const NB_ESPECES: usize = 5;

pub const LIEUX: [Lieu; 5] = [
    Lieu {
        nom: "Mare aux Grenouilles",
        cout: 0.0,
        mult: 1.0,
        ciel: [[0.55, 0.78, 0.97], [0.93, 0.95, 0.85]],
        eau: [[0.33, 0.62, 0.55], [0.07, 0.22, 0.2]],
        fond: [0.32, 0.27, 0.17],
        collines: [0.36, 0.6, 0.32],
        especes: [
            e("Vairon", [0.55, 0.6, 0.62], [0.85, 0.88, 0.88], 14.0, 1.0, 50.0, 0.0, 75.0),
            e("Gardon", [0.45, 0.52, 0.6], [0.92, 0.72, 0.66], 18.0, 3.0, 28.0, 0.08, 60.0),
            e("Perche", [0.4, 0.55, 0.25], [0.95, 0.8, 0.4], 22.0, 9.0, 14.0, 0.25, 55.0),
            e("Tanche", [0.3, 0.42, 0.2], [0.6, 0.65, 0.3], 26.0, 25.0, 6.0, 0.45, 40.0),
            e("Carpe koï", [0.95, 0.45, 0.15], [0.98, 0.95, 0.9], 32.0, 90.0, 1.5, 0.65, 35.0),
        ],
    },
    Lieu {
        nom: "Rivière des Saules",
        cout: 3.0e3,
        mult: 8.0,
        ciel: [[0.5, 0.75, 0.98], [0.9, 0.93, 0.98]],
        eau: [[0.35, 0.58, 0.7], [0.08, 0.2, 0.3]],
        fond: [0.45, 0.42, 0.36],
        collines: [0.28, 0.5, 0.3],
        especes: [
            e("Ablette", [0.7, 0.75, 0.8], [0.95, 0.97, 1.0], 14.0, 1.0, 50.0, 0.0, 95.0),
            e("Truite", [0.45, 0.4, 0.3], [0.95, 0.7, 0.6], 22.0, 3.0, 28.0, 0.1, 80.0),
            e("Ombre", [0.42, 0.45, 0.55], [0.8, 0.78, 0.85], 24.0, 9.0, 14.0, 0.3, 65.0),
            e("Barbeau", [0.55, 0.45, 0.3], [0.85, 0.78, 0.6], 28.0, 25.0, 6.0, 0.5, 45.0),
            e("Brochet", [0.3, 0.45, 0.25], [0.85, 0.88, 0.7], 38.0, 90.0, 1.5, 0.7, 70.0),
        ],
    },
    Lieu {
        nom: "Lac de Brume",
        cout: 1.5e5,
        mult: 60.0,
        ciel: [[0.6, 0.65, 0.72], [0.82, 0.84, 0.86]],
        eau: [[0.36, 0.45, 0.5], [0.06, 0.1, 0.14]],
        fond: [0.25, 0.26, 0.27],
        collines: [0.42, 0.47, 0.52],
        especes: [
            e("Corégone", [0.7, 0.72, 0.78], [0.92, 0.93, 0.95], 18.0, 1.0, 50.0, 0.0, 70.0),
            e("Omble", [0.35, 0.4, 0.35], [0.95, 0.5, 0.35], 22.0, 3.0, 28.0, 0.12, 65.0),
            e("Sandre", [0.5, 0.52, 0.4], [0.85, 0.85, 0.75], 28.0, 9.0, 14.0, 0.3, 55.0),
            e("Silure", [0.25, 0.25, 0.22], [0.6, 0.6, 0.55], 42.0, 25.0, 6.0, 0.55, 30.0),
            e("Esturgeon pâle", [0.75, 0.75, 0.7], [0.95, 0.95, 0.92], 46.0, 90.0, 1.5, 0.75, 28.0),
        ],
    },
    Lieu {
        nom: "Lagon Turquoise",
        cout: 8.0e6,
        mult: 500.0,
        ciel: [[0.35, 0.7, 1.0], [0.85, 0.95, 1.0]],
        eau: [[0.2, 0.8, 0.8], [0.03, 0.28, 0.42]],
        fond: [0.92, 0.85, 0.65],
        collines: [0.2, 0.6, 0.35],
        especes: [
            e("Demoiselle", [0.2, 0.4, 0.95], [0.6, 0.85, 1.0], 13.0, 1.0, 50.0, 0.0, 85.0),
            e("Chirurgien jaune", [0.98, 0.85, 0.1], [1.0, 0.95, 0.5], 17.0, 3.0, 28.0, 0.1, 70.0),
            e("Perroquet", [0.2, 0.75, 0.55], [0.95, 0.5, 0.7], 24.0, 9.0, 14.0, 0.28, 55.0),
            e("Mérou", [0.5, 0.35, 0.25], [0.8, 0.65, 0.5], 34.0, 25.0, 6.0, 0.5, 30.0),
            e("Barracuda", [0.6, 0.65, 0.7], [0.9, 0.92, 0.95], 40.0, 90.0, 1.5, 0.7, 110.0),
        ],
    },
    Lieu {
        nom: "Fosse Abyssale",
        cout: 6.0e8,
        mult: 5000.0,
        ciel: [[0.06, 0.06, 0.16], [0.25, 0.2, 0.35]],
        eau: [[0.06, 0.18, 0.32], [0.0, 0.01, 0.04]],
        fond: [0.1, 0.1, 0.12],
        collines: [0.12, 0.12, 0.2],
        especes: [
            e("Lanterne", [0.2, 0.3, 0.45], [0.5, 0.95, 1.0], 13.0, 1.0, 50.0, 0.0, 60.0),
            e("Hache d'argent", [0.75, 0.78, 0.85], [0.95, 0.97, 1.0], 15.0, 3.0, 28.0, 0.15, 55.0),
            e("Dragon noir", [0.08, 0.08, 0.1], [0.6, 0.2, 0.5], 30.0, 9.0, 14.0, 0.35, 45.0),
            e("Baudroie", [0.3, 0.22, 0.18], [0.55, 0.45, 0.35], 30.0, 25.0, 6.0, 0.55, 25.0),
            e("Cœlacanthe", [0.25, 0.32, 0.45], [0.65, 0.7, 0.85], 42.0, 90.0, 1.5, 0.75, 22.0),
        ],
    },
];

/// L'espèce n° `g` (lieu × 5 + rang dans le lieu).
pub fn espece(g: usize) -> &'static Espece {
    &LIEUX[g / NB_ESPECES].especes[g % NB_ESPECES]
}

pub struct Materiel {
    pub nom: &'static str,
    pub aide: &'static str,
    /// Prix du premier niveau ; chaque niveau coûte `facteur` fois plus que le précédent.
    pub cout: f64,
    pub facteur: f64,
    pub max: u32,
}

pub const LIGNES: usize = 0;
pub const MOULINET: usize = 1;
pub const APPAT: usize = 2;
pub const PROFONDEUR: usize = 3;
pub const CRIEE: usize = 4;
pub const EPUISETTE: usize = 5;

pub const MATERIEL: [Materiel; 6] = [
    Materiel { nom: "Canne en plus", aide: "Un pêcheur de plus sur le ponton", cout: 40.0, facteur: 3.4, max: 7 },
    Materiel { nom: "Moulinet", aide: "Les hameçons descendent et remontent plus vite", cout: 20.0, facteur: 1.55, max: 30 },
    Materiel { nom: "Appât", aide: "Plus de poissons, qui mordent plus vite", cout: 35.0, facteur: 1.65, max: 25 },
    Materiel { nom: "Plombée", aide: "Les lignes descendent plus bas, vers les espèces rares", cout: 80.0, facteur: 2.4, max: 9 },
    Materiel { nom: "Criée", aide: "Chaque prise se vend plus cher", cout: 60.0, facteur: 1.5, max: u32::MAX },
    Materiel { nom: "Épuisette", aide: "Les poissons attrapés au clic valent plus", cout: 25.0, facteur: 1.45, max: 60 },
];
