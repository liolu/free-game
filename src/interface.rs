//! Interface : le panneau de droite (pièces, revenu, onglets Matériel / Lieux / Carnet /
//! Héritage), le nom du lieu en haut de l'étang, et la fenêtre des gains de l'absence.
//! Le contenu d'un onglet est refait quand on change d'onglet, après un achat, et chaque
//! seconde pour le Carnet et l'Héritage ; les couleurs des boutons (achetable ou non, survol)
//! suivent à chaque image.
//! Touches : 1 à 4 (ou Tab) changent d'onglet. Test : `PECHERIE_ONGLET=n` ouvre l'onglet n.

use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::donnees::{espece, Materiel, CRIEE, EPUISETTE, LIEUX, LIGNES, MATERIEL, MOULINET, NB_ESPECES, PROFONDEUR};
use crate::journal::Journal;
use crate::nombres::{court, duree};
use crate::partie::{effet, Absence, Changement, Partie, MULT_DORE};
use crate::polices::{texte, Polices};

pub const LARGEUR_PANNEAU: f32 = 500.0;

const FOND: Color = Color::srgb(0.04, 0.07, 0.12);
const TEXTE: Color = Color::srgb(0.9, 0.93, 1.0);
const OR: Color = Color::srgb(1.0, 0.84, 0.35);
const GRIS: Color = Color::srgb(0.55, 0.6, 0.68);
const VERT: Color = Color::srgb(0.55, 0.95, 0.6);
const ROUGE: Color = Color::srgb(1.0, 0.5, 0.45);
const BOUTON: Color = Color::srgba(0.25, 0.5, 0.35, 0.55);
const SURVOL: Color = Color::srgba(0.3, 0.62, 0.42, 0.8);
const APPUYE: Color = Color::srgba(0.45, 0.8, 0.55, 0.9);
const BLOQUE: Color = Color::srgba(1.0, 1.0, 1.0, 0.04);
const ONGLET_ACTIF: Color = Color::srgb(0.22, 0.4, 0.75);
const ONGLET: Color = Color::srgba(1.0, 1.0, 1.0, 0.07);

const ONGLETS: [&str; 4] = ["Matériel", "Lieux", "Carnet", "Héritage"];

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Ui {
            onglet: std::env::var("PECHERIE_ONGLET").ok().and_then(|o| o.parse::<usize>().ok()).unwrap_or(0).min(ONGLETS.len() - 1),
            bloc: None,
            popup: None,
            refaire: true,
            confirmer: 0.0,
            minuterie: 0.0,
        })
        .add_systems(Startup, preparer)
        .add_systems(Update, (touches, clics, afficher, couleurs, textes, absence).chain());
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Action {
    Onglet(usize),
    Acheter(usize),
    Aller(usize),
    Ouvrir(usize),
    Heriter,
    FermerAbsence,
}

#[derive(Resource)]
struct Ui {
    onglet: usize,
    /// Ce que contient le conteneur des onglets en ce moment.
    bloc: Option<Entity>,
    popup: Option<Entity>,
    refaire: bool,
    /// Temps restant pour confirmer l'héritage (2e clic).
    confirmer: f32,
    minuterie: f32,
}

#[derive(Component)]
struct TextePieces;
#[derive(Component)]
struct TexteRevenu;
#[derive(Component)]
struct TexteBonus;
#[derive(Component)]
struct TexteLieu;
#[derive(Component)]
struct TexteAide;

fn preparer(mut commands: Commands, p: Res<Polices>) {
    // Le lieu, en haut à gauche de l'étang
    commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(18.0), top: Val::Px(12.0), flex_direction: FlexDirection::Column, ..default() }, children![
        (texte(&p, "", 28.0, Color::WHITE, true), TexteLieu),
        (texte(&p, "", 15.0, Color::srgba(1.0, 1.0, 1.0, 0.85), false), TexteAide),
    ]));
    let panneau = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(LARGEUR_PANNEAU),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(16.0)),
                border: UiRect::left(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(FOND),
            BorderColor::all(Color::srgb(0.35, 0.25, 0.15)),
        ))
        .id();
    commands.spawn((texte(&p, "PÊCHERIE", 14.0, GRIS, true), ChildOf(panneau)));
    commands.spawn((texte(&p, "0", 44.0, OR, true), TextePieces, ChildOf(panneau)));
    commands.spawn((texte(&p, "", 16.0, TEXTE, false), TexteRevenu, ChildOf(panneau)));
    commands.spawn((texte(&p, "", 14.0, GRIS, false), TexteBonus, Node { margin: UiRect::bottom(Val::Px(12.0)), ..default() }, ChildOf(panneau)));
    let corps = commands.spawn((Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, overflow: Overflow::clip_y(), ..default() }, ChildOf(panneau))).id();
    commands.insert_resource(Corps(corps));
    commands.spawn((texte(&p, "1 à 4 : onglets  ·  sauvegarde automatique", 12.0, GRIS, false), Node { margin: UiRect::top(Val::Px(8.0)), ..default() }, ChildOf(panneau)));
}

#[derive(Resource)]
struct Corps(Entity);

fn touches(clavier: Res<ButtonInput<KeyCode>>, mut ui: ResMut<Ui>) {
    let avant = ui.onglet;
    for (i, k) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].iter().enumerate() {
        if clavier.just_pressed(*k) {
            ui.onglet = i;
        }
    }
    if clavier.just_pressed(KeyCode::Tab) {
        ui.onglet = (ui.onglet + 1) % ONGLETS.len();
    }
    if ui.onglet != avant {
        ui.refaire = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn clics(
    mut commands: Commands,
    time: Res<Time<Real>>,
    q: Query<(&Interaction, &Action), Changed<Interaction>>,
    mut partie: ResMut<Partie>,
    mut ui: ResMut<Ui>,
    mut absence: ResMut<Absence>,
    mut journal: ResMut<Journal>,
) {
    let t = time.elapsed_secs();
    ui.confirmer = (ui.confirmer - time.delta_secs()).max(0.0);
    for (i, a) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match *a {
            Action::Onglet(o) => {
                ui.onglet = o;
                ui.refaire = true;
            }
            Action::Acheter(m) => {
                if partie.acheter(m) {
                    journal.noter(t, &format!("achat : {} niveau {}", MATERIEL[m].nom, partie.niveau(m)));
                    ui.refaire = true;
                }
            }
            Action::Aller(j) => {
                if j < partie.lieux && j != partie.lieu {
                    partie.lieu = j;
                    journal.noter(t, &format!("lieu : {}", LIEUX[j].nom));
                    ui.refaire = true;
                }
            }
            Action::Ouvrir(j) => {
                if partie.ouvrir_lieu(j) {
                    journal.noter(t, &format!("lieu ouvert : {}", LIEUX[j].nom));
                    ui.refaire = true;
                }
            }
            Action::Heriter => {
                if partie.ecailles_possibles() == 0 {
                    continue;
                }
                if ui.confirmer > 0.0 {
                    let n = partie.heriter();
                    journal.noter(t, &format!("héritage : +{n} écailles (total {})", partie.ecailles));
                    ui.confirmer = 0.0;
                } else {
                    ui.confirmer = 3.0;
                }
                ui.refaire = true;
            }
            Action::FermerAbsence => {
                absence.gain = 0.0;
                if let Some(e) = ui.popup.take() {
                    commands.entity(e).despawn();
                }
            }
        }
    }
}

/// Une ligne cliquable : titre et détail à gauche, prix (ou état) à droite.
fn ligne(commands: &mut Commands, parent: Entity, p: &Polices, action: Option<Action>, titre: String, detail: String, droite: String, c_droite: Color) {
    let mut e = commands.spawn((
        Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)), margin: UiRect::bottom(Val::Px(6.0)), border: UiRect::all(Val::Px(1.0)), ..default() },
        BackgroundColor(BLOQUE),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)),
        ChildOf(parent),
    ));
    if let Some(a) = action {
        e.insert((Interaction::None, FocusPolicy::Block, a));
    }
    let e = e.id();
    let gauche = commands.spawn((Node { flex_direction: FlexDirection::Column, max_width: Val::Px(320.0), ..default() }, ChildOf(e))).id();
    commands.spawn((texte(p, titre, 18.0, TEXTE, true), ChildOf(gauche)));
    if !detail.is_empty() {
        commands.spawn((texte(p, detail, 13.0, GRIS, false), ChildOf(gauche)));
    }
    commands.spawn((texte(p, droite, 17.0, c_droite, true), ChildOf(e)));
}

fn paragraphe(commands: &mut Commands, parent: Entity, p: &Polices, t: impl Into<String>, taille: f32, c: Color) {
    commands.spawn((texte(p, t, taille, c, false), Node { margin: UiRect::bottom(Val::Px(6.0)), ..default() }, ChildOf(parent)));
}

/// Ce que fait le matériel `i`, du niveau actuel au suivant.
fn effet_txt(m: &Materiel, i: usize, n: u32, au_max: bool) -> String {
    let f = |n: u32| -> String {
        let v = effet(i, n);
        match i {
            LIGNES => format!("{} canne{}", v, if v > 1.0 { "s" } else { "" }),
            MOULINET => format!("vitesse ×{v:.2}"),
            PROFONDEUR => format!("{:.0} % de la profondeur", v * 100.0),
            CRIEE => format!("prix ×{}", court_mult(v)),
            EPUISETTE => format!("clic ×{v}"),
            _ => format!("{v} poissons au plus"),
        }
    };
    if au_max {
        format!("{} — {} (max)", m.aide, f(n))
    } else {
        format!("{} — {} → {}", m.aide, f(n), f(n + 1))
    }
}

fn court_mult(v: f64) -> String {
    if v < 1000.0 {
        format!("{v:.2}").replace('.', ",")
    } else {
        court(v)
    }
}

#[allow(clippy::too_many_arguments)]
fn afficher(mut commands: Commands, time: Res<Time<Real>>, p: Res<Polices>, partie: Res<Partie>, corps: Res<Corps>, mut ui: ResMut<Ui>, mut changement: ResMut<Changement>) {
    ui.minuterie -= time.delta_secs();
    let periodique = ui.onglet >= 2 && ui.minuterie <= 0.0;
    if !(ui.refaire || changement.0 || periodique) {
        return;
    }
    ui.refaire = false;
    changement.0 = false;
    ui.minuterie = 1.0;
    if let Some(b) = ui.bloc.take() {
        commands.entity(b).despawn();
    }
    let bloc = commands.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, ChildOf(corps.0))).id();
    ui.bloc = Some(bloc);
    // Onglets
    let barre = commands.spawn((Node { column_gap: Val::Px(6.0), margin: UiRect::bottom(Val::Px(12.0)), ..default() }, ChildOf(bloc))).id();
    for (i, o) in ONGLETS.iter().enumerate() {
        let actif = i == ui.onglet;
        commands.spawn((
            Interaction::None,
            FocusPolicy::Block,
            Action::Onglet(i),
            Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)), ..default() },
            BackgroundColor(if actif { ONGLET_ACTIF } else { ONGLET }),
            ChildOf(barre),
            children![texte(&p, *o, 16.0, if actif { Color::WHITE } else { GRIS }, true)],
        ));
    }
    match ui.onglet {
        0 => {
            for (i, m) in MATERIEL.iter().enumerate() {
                let n = partie.niveau(i);
                let max = partie.au_max(i);
                let titre = if m.max == u32::MAX { format!("{}  (niv. {n})", m.nom) } else { format!("{}  ({n}/{})", m.nom, m.max) };
                let (droite, c) = if max { ("MAX".to_string(), GRIS) } else { (court(partie.cout(i)), OR) };
                ligne(&mut commands, bloc, &p, Some(Action::Acheter(i)), titre, effet_txt(m, i, n, max), droite, c);
            }
        }
        1 => {
            for (j, l) in LIEUX.iter().enumerate() {
                if j < partie.lieux {
                    let ici = j == partie.lieu;
                    let detail = format!("prises ×{}", court(l.mult));
                    ligne(&mut commands, bloc, &p, Some(Action::Aller(j)), l.nom.to_string(), detail, if ici { "ici".into() } else { "y aller".into() }, if ici { VERT } else { TEXTE });
                } else if j == partie.lieux {
                    let detail = format!("prises ×{}  ·  5 nouvelles espèces", court(l.mult));
                    ligne(&mut commands, bloc, &p, Some(Action::Ouvrir(j)), l.nom.to_string(), detail, court(l.cout), OR);
                } else {
                    ligne(&mut commands, bloc, &p, None, "???".into(), "ouvre d'abord le lieu précédent".into(), String::new(), GRIS);
                }
            }
        }
        2 => {
            let vues = partie.especes_vues();
            paragraphe(&mut commands, bloc, &p, format!("{vues} espèces sur {} découvertes  ·  +3 % par espèce : prises ×{}", LIEUX.len() * NB_ESPECES, court_mult(partie.bonus_carnet())), 14.0, TEXTE);
            for (j, l) in LIEUX.iter().enumerate().take(partie.lieux.max(1)) {
                commands.spawn((texte(&p, l.nom, 16.0, OR, true), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }, ChildOf(bloc)));
                for k in 0..NB_ESPECES {
                    let g = j * NB_ESPECES + k;
                    let [n, dores] = partie.carnet[g];
                    let t = if n == 0 {
                        "   ???".to_string()
                    } else {
                        let e = espece(g);
                        let d = if dores > 0 { format!(", dont {dores} doré{}", if dores > 1 { "s" } else { "" }) } else { String::new() };
                        format!("   {}  —  {n} prise{}{d}  ·  vaut {}", e.nom, if n > 1 { "s" } else { "" }, court(partie.valeur(g, false)))
                    };
                    commands.spawn((texte(&p, t, 14.0, if n == 0 { GRIS } else { TEXTE }, false), ChildOf(bloc)));
                }
            }
            paragraphe(&mut commands, bloc, &p, format!("Les poissons dorés (rares) valent ×{MULT_DORE}."), 13.0, GRIS);
        }
        _ => {
            let n = partie.ecailles_possibles();
            paragraphe(&mut commands, bloc, &p, "Repars de zéro (pièces, matériel, lieux) contre des écailles. Chaque écaille donne +10 % sur toutes les prises, pour toujours. Le carnet est gardé.", 14.0, TEXTE);
            paragraphe(&mut commands, bloc, &p, format!("Écailles : {}  ·  prises ×{}", partie.ecailles, court_mult(partie.bonus_ecailles())), 15.0, OR);
            paragraphe(&mut commands, bloc, &p, format!("Gagné depuis le dernier héritage : {}  (1 écaille à 1 M, 2 à 4 M, 3 à 9 M...)", court(partie.total_manche)), 14.0, GRIS);
            let (titre, droite, c) = if n == 0 {
                ("Hériter".to_string(), "pas encore".to_string(), GRIS)
            } else if ui.confirmer > 0.0 {
                ("Vraiment ? Clique encore".to_string(), format!("+{n}"), ROUGE)
            } else {
                ("Hériter".to_string(), format!("+{n} écaille{}", if n > 1 { "s" } else { "" }), OR)
            };
            ligne(&mut commands, bloc, &p, Some(Action::Heriter), titre, String::new(), droite, c);
            paragraphe(&mut commands, bloc, &p, format!("Héritages : {}  ·  prises : {}  ·  gagné en tout : {}  ·  temps de jeu : {}", partie.heritages, partie.prises, court(partie.total), duree(partie.temps_joue)), 13.0, GRIS);
        }
    }
}

/// Couleurs des boutons : achetable ou non, survolé, appuyé.
fn couleurs(partie: Res<Partie>, ui: Res<Ui>, mut q: Query<(&Interaction, &Action, &mut BackgroundColor)>) {
    for (i, a, mut fond) in &mut q {
        let possible = match *a {
            Action::Onglet(o) => {
                fond.0 = if o == ui.onglet { ONGLET_ACTIF } else if *i == Interaction::Hovered { Color::srgba(1.0, 1.0, 1.0, 0.15) } else { ONGLET };
                continue;
            }
            Action::Acheter(m) => partie.peut_acheter(m),
            Action::Aller(j) => j != partie.lieu,
            Action::Ouvrir(j) => partie.pieces >= LIEUX[j].cout,
            Action::Heriter => partie.ecailles_possibles() > 0,
            Action::FermerAbsence => true,
        };
        fond.0 = match (possible, *i) {
            (false, _) => BLOQUE,
            (true, Interaction::Pressed) => APPUYE,
            (true, Interaction::Hovered) => SURVOL,
            (true, Interaction::None) => BOUTON,
        };
    }
}

#[allow(clippy::type_complexity)]
fn textes(
    partie: Res<Partie>,
    mut q: ParamSet<(
        Query<&mut Text, With<TextePieces>>,
        Query<&mut Text, With<TexteRevenu>>,
        Query<&mut Text, With<TexteBonus>>,
        Query<&mut Text, With<TexteLieu>>,
        Query<&mut Text, With<TexteAide>>,
    )>,
) {
    let changer = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    for mut t in &mut q.p0() {
        changer(&mut t, format!("{} pièces", court(partie.pieces)));
    }
    for mut t in &mut q.p1() {
        changer(&mut t, format!("≈ {} pièces / s", court(partie.revenu)));
    }
    for mut t in &mut q.p2() {
        changer(&mut t, format!("Écailles : {} (×{})  ·  Carnet : {}/{} (×{})", partie.ecailles, court_mult(partie.bonus_ecailles()), partie.especes_vues(), LIEUX.len() * NB_ESPECES, court_mult(partie.bonus_carnet())));
    }
    for mut t in &mut q.p3() {
        changer(&mut t, LIEUX[partie.lieu].nom.to_string());
    }
    for mut t in &mut q.p4() {
        changer(&mut t, format!("Clique sur un poisson pour l'attraper (×{})  ·  {} canne{}", partie.mult_clic(), partie.nb_lignes(), if partie.nb_lignes() > 1 { "s" } else { "" }));
    }
}

/// La fenêtre « pendant ton absence », une fois au lancement.
fn absence(mut commands: Commands, p: Res<Polices>, a: Res<Absence>, mut ui: ResMut<Ui>) {
    if a.gain <= 0.0 || ui.popup.is_some() {
        return;
    }
    let fond = commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), right: Val::Px(LARGEUR_PANNEAU), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            GlobalZIndex(50),
        ))
        .id();
    ui.popup = Some(fond);
    let boite = commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::all(Val::Px(26.0)), row_gap: Val::Px(10.0), border: UiRect::all(Val::Px(2.0)), ..default() },
            BackgroundColor(FOND),
            BorderColor::all(OR),
            ChildOf(fond),
        ))
        .id();
    commands.spawn((texte(&p, "Pendant ton absence", 26.0, Color::WHITE, true), ChildOf(boite)));
    let pendant = if a.duree > crate::partie::absence_max() { format!("plus de {} (comptées au plus)", duree(crate::partie::absence_max())) } else { duree(a.duree) };
    commands.spawn((texte(&p, format!("Tu es parti {pendant} : les pêcheurs ont continué, au ralenti"), 16.0, GRIS, false), ChildOf(boite)));
    commands.spawn((texte(&p, format!("+{} pièces", court(a.gain)), 36.0, OR, true), ChildOf(boite)));
    commands.spawn((
        Interaction::None,
        FocusPolicy::Block,
        Action::FermerAbsence,
        Node { padding: UiRect::axes(Val::Px(30.0), Val::Px(8.0)), margin: UiRect::top(Val::Px(6.0)), ..default() },
        BackgroundColor(BOUTON),
        ChildOf(boite),
        children![texte(&p, "Super !", 18.0, Color::WHITE, true)],
    ));
}
