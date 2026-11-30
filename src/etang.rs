//! L'étang : le décor du lieu choisi (ciel, collines, eau, fond, algues, bulles, ponton), les
//! pêcheurs et leurs lignes, les poissons qui nagent, mordent ou se font attraper au clic, et
//! les gains qui s'envolent.
//!
//! Chaque ligne fait en boucle : Descente (vers une profondeur au hasard, jusqu'à la plombée),
//! Attente (le poisson le plus proche, dans `RAYON_ATTRAIT`, vient mordre ; rien après
//! `ATTENTE_MAX` : elle remonte vide), Remontée (avec la prise, gagnée en sortant de l'eau),
//! Repos.

use std::collections::HashMap;
use std::f32::consts::PI;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::donnees::{espece, LIEUX, NB_ESPECES};
use crate::hasard::Hasard;
use crate::interface::LARGEUR_PANNEAU;
use crate::journal::Journal;
use crate::nombres::court;
use crate::partie::{Absence, Changement, Partie};
use crate::polices::{texte2d, Polices};

pub const SURFACE_Y: f32 = 190.0;
pub const FOND_Y: f32 = -400.0;
/// L'étang va de -DEMI_LARGEUR à +DEMI_LARGEUR (le panneau est à droite).
pub const DEMI_LARGEUR: f32 = 550.0;
const PONTON_Y: f32 = 214.0;
const SORTIE_X: f32 = 640.0;
/// Hauteur de l'hameçon au repos, sorti de l'eau.
const REPOS_Y: f32 = SURFACE_Y + 26.0;

/// Vitesse des hameçons sans moulinet (px/s).
const VITESSE_HAMECON: f32 = 170.0;
/// Distance d'où un poisson vient mordre (px).
const RAYON_ATTRAIT: f32 = 150.0;
/// Attente au plus avant de remonter vide (s, sans appât).
const ATTENTE_MAX: f32 = 5.0;
/// Chance qu'un poisson soit doré.
const CHANCE_DORE: f32 = 0.007;
/// Temps moyen entre deux bancs (s).
const DELAI_BANC: f32 = 75.0;
/// Temps entre deux poissons sans appât (s).
const DELAI_POISSON: f32 = 1.6;

pub struct EtangPlugin;

impl Plugin for EtangPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Etang>()
            .init_resource::<Annonces>()
            .add_systems(Startup, preparer)
            .add_systems(Update, (construire, apparition, lignes, nager, clic, dessiner_lignes, flottants, bulles, algues).chain());
    }
}

/// Tout ce qui est refait quand on change de lieu.
#[derive(Component)]
struct Decor;
/// Pêcheurs et lignes (refaits aussi quand on ajoute une canne).
#[derive(Component)]
struct Equipe;

#[derive(Clone, Copy, PartialEq)]
enum EtatPoisson {
    Nage,
    /// Va vers cet hameçon.
    Attire(Entity),
    /// Accroché à cet hameçon.
    Ferre(Entity),
    /// Attrapé au clic : s'envole.
    Attrape,
}

#[derive(Component)]
pub struct Poisson {
    espece: usize,
    dore: bool,
    vx: f32,
    base_y: f32,
    phase: f32,
    taille: f32,
    etat: EtatPoisson,
    t: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum EtatLigne {
    Descente,
    Attente,
    Remontee,
    Repos,
}

#[derive(Component)]
struct Hamecon {
    x: f32,
    /// Bout de la canne.
    bout_y: f32,
    y: f32,
    cible_y: f32,
    etat: EtatLigne,
    t: f32,
    /// Le poisson qui vient mordre.
    cible: Option<Entity>,
    /// Le poisson accroché.
    prise: Option<Entity>,
    fil: Entity,
    bouchon: Entity,
}

#[derive(Component)]
struct Flottant {
    t: f32,
    duree: f32,
    vy: f32,
    couleur: Color,
}

#[derive(Component)]
struct Bulle {
    vy: f32,
    phase: f32,
    x0: f32,
}

#[derive(Component)]
struct Algue {
    phase: f32,
    ampleur: f32,
}

#[derive(Resource, Default)]
struct Etang {
    /// Lieu et nombre de lignes affichés.
    lieu: Option<usize>,
    lignes: usize,
    apparition: f32,
    banc: f32,
    bulle: f32,
}

/// Formes et couleurs partagées par les poissons.
#[derive(Resource)]
struct Pinceaux {
    corps: Handle<Mesh>,
    ventre: Handle<Mesh>,
    queue: Handle<Mesh>,
    nageoire: Handle<Mesh>,
    cercle: Handle<Mesh>,
    /// (espèce, doré, partie) → couleur.
    mats: HashMap<(usize, bool, u8), Handle<ColorMaterial>>,
    blanc: Handle<ColorMaterial>,
    noir: Handle<ColorMaterial>,
    bulle: Handle<ColorMaterial>,
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

fn melange(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    Color::srgb(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t)
}

/// Hauteur d'une profondeur (0 : sous la surface, 1 : au fond).
pub fn profondeur_y(p: f32) -> f32 {
    let haut = SURFACE_Y - 20.0;
    let bas = FOND_Y + 40.0;
    haut - p * (haut - bas)
}

fn preparer(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<ColorMaterial>>) {
    // Le panneau couvre la droite de la fenêtre : la caméra se décale pour centrer l'étang
    commands.spawn((Camera2d, Transform::from_xyz(LARGEUR_PANNEAU / 2.0, 0.0, 0.0)));
    commands.insert_resource(Pinceaux {
        corps: meshes.add(Ellipse::new(1.0, 0.42)),
        ventre: meshes.add(Ellipse::new(0.72, 0.2)),
        queue: meshes.add(Triangle2d::new(Vec2::new(-0.85, 0.0), Vec2::new(-1.45, 0.42), Vec2::new(-1.45, -0.42))),
        nageoire: meshes.add(Triangle2d::new(Vec2::new(-0.35, 0.3), Vec2::new(0.25, 0.32), Vec2::new(-0.45, 0.68))),
        cercle: meshes.add(Circle::new(1.0)),
        mats: HashMap::new(),
        blanc: mats.add(ColorMaterial::from_color(Color::WHITE)),
        noir: mats.add(ColorMaterial::from_color(Color::srgb(0.05, 0.05, 0.07))),
        bulle: mats.add(ColorMaterial::from_color(Color::srgba(0.9, 0.97, 1.0, 0.35))),
    });
}

impl Pinceaux {
    fn couleur(&mut self, mats: &mut Assets<ColorMaterial>, g: usize, dore: bool, partie: u8) -> Handle<ColorMaterial> {
        self.mats
            .entry((g, dore, partie))
            .or_insert_with(|| {
                let e = espece(g);
                let c = match (dore, partie) {
                    (true, 0) => Color::srgb(1.0, 0.78, 0.15),
                    (true, 1) => Color::srgb(1.0, 0.93, 0.55),
                    (true, _) => Color::srgb(0.9, 0.62, 0.08),
                    (false, 0) => rgb(e.dos),
                    (false, 1) => rgb(e.ventre),
                    // nageoires et queue : le dos un peu plus sombre
                    (false, _) => Color::srgb(e.dos[0] * 0.75, e.dos[1] * 0.75, e.dos[2] * 0.75),
                };
                mats.add(ColorMaterial::from_color(c))
            })
            .clone()
    }
}

/// Un rectangle de couleur.
fn rect(c: Color, taille: Vec2, pos: Vec3) -> (Sprite, Transform) {
    (Sprite::from_color(c, taille), Transform::from_translation(pos))
}

/// Un trait de `a` à `b`.
fn segment(c: Color, a: Vec2, b: Vec2, epaisseur: f32, z: f32) -> (Sprite, Transform) {
    let d = b - a;
    let mut tf = Transform::from_translation(((a + b) / 2.0).extend(z));
    tf.rotation = Quat::from_rotation_z(d.y.atan2(d.x) - PI / 2.0);
    (Sprite::from_color(c, Vec2::new(epaisseur, d.length())), tf)
}

/// Refait le décor quand on change de lieu, et l'équipe (pêcheurs, lignes) quand le nombre de
/// cannes change.
#[allow(clippy::too_many_arguments)]
fn construire(
    mut commands: Commands,
    partie: Res<Partie>,
    mut etang: ResMut<Etang>,
    mut hasard: ResMut<Hasard>,
    mut pinceaux: ResMut<Pinceaux>,
    mut mats: ResMut<Assets<ColorMaterial>>,
    decor: Query<Entity, With<Decor>>,
    equipe: Query<Entity, With<Equipe>>,
) {
    let nouveau_lieu = etang.lieu != Some(partie.lieu);
    if nouveau_lieu {
        for e in &decor {
            commands.entity(e).despawn();
        }
        etang.lieu = Some(partie.lieu);
        etang.banc = r!(DELAI_BANC) * hasard.entre(0.4, 1.0);
        poser_decor(&mut commands, partie.lieu, &mut hasard, &pinceaux, &mut mats);
        // L'étang n'est pas vide en arrivant
        for _ in 0..partie.poissons_max() / 2 {
            let x = hasard.entre(-DEMI_LARGEUR, DEMI_LARGEUR);
            nouveau_poisson(&mut commands, &partie, &mut hasard, &mut pinceaux, &mut mats, Some(x), None);
        }
    }
    if nouveau_lieu || etang.lignes != partie.nb_lignes() {
        if !nouveau_lieu {
            for e in &equipe {
                commands.entity(e).despawn();
            }
        }
        etang.lignes = partie.nb_lignes();
        poser_equipe(&mut commands, etang.lignes, &mut hasard, &pinceaux, &mut mats);
    }
}

fn poser_decor(commands: &mut Commands, lieu: usize, hasard: &mut Hasard, pinceaux: &Pinceaux, mats: &mut Assets<ColorMaterial>) {
    let l = &LIEUX[lieu];
    let largeur = DEMI_LARGEUR * 2.0 + 300.0;
    // Ciel en bandes, du haut vers l'horizon
    let n = 8;
    let (haut, bas) = (460.0, SURFACE_Y);
    for i in 0..n {
        let h = (haut - bas) / n as f32;
        let y = haut - h * (i as f32 + 0.5);
        commands.spawn((rect(melange(l.ciel[0], l.ciel[1], i as f32 / (n - 1) as f32), Vec2::new(largeur, h + 1.0), Vec3::new(0.0, y, 0.0)), Decor));
    }
    // Astre
    let (astre, pos) = if lieu == 4 { (Color::srgb(0.9, 0.92, 1.0), Vec3::new(330.0, 380.0, 0.5)) } else { (Color::srgb(1.0, 0.96, 0.75), Vec3::new(400.0, 375.0, 0.5)) };
    commands.spawn((Mesh2d(pinceaux.cercle.clone()), MeshMaterial2d(mats.add(ColorMaterial::from_color(astre.with_alpha(0.25)))), Transform::from_translation(pos).with_scale(Vec3::splat(48.0)), Decor));
    commands.spawn((Mesh2d(pinceaux.cercle.clone()), MeshMaterial2d(mats.add(ColorMaterial::from_color(astre))), Transform::from_translation(pos + Vec3::Z * 0.01).with_scale(Vec3::splat(34.0)), Decor));
    // Collines au loin (deux rangs)
    for rang in 0..2 {
        let f = if rang == 0 { 0.8 } else { 1.0 };
        let c = Color::srgb(l.collines[0] * f + 0.1 * (1.0 - f), l.collines[1] * f + 0.1 * (1.0 - f), l.collines[2] * f + 0.15 * (1.0 - f));
        let mut x = -DEMI_LARGEUR - 120.0 + hasard.entre(0.0, 80.0);
        while x < DEMI_LARGEUR + 150.0 {
            let w = hasard.entre(120.0, 260.0);
            let h = hasard.entre(40.0, 95.0) * if rang == 0 { 1.3 } else { 0.8 };
            commands.spawn((Sprite::from_color(c, Vec2::new(w, h)), Transform::from_xyz(x, SURFACE_Y + h * 0.2, 1.0 + rang as f32 * 0.1).with_rotation(Quat::from_rotation_z(hasard.entre(-0.05, 0.05))), Decor));
            x += w * 0.7;
        }
    }
    // Eau en bandes
    let n = 14;
    for i in 0..n {
        let h = (SURFACE_Y - FOND_Y) / n as f32;
        let y = SURFACE_Y - h * (i as f32 + 0.5);
        commands.spawn((rect(melange(l.eau[0], l.eau[1], i as f32 / (n - 1) as f32), Vec2::new(largeur, h + 1.0), Vec3::new(0.0, y, 2.0)), Decor));
    }
    // Reflets de la surface
    commands.spawn((rect(Color::srgba(1.0, 1.0, 1.0, 0.35), Vec2::new(largeur, 3.0), Vec3::new(0.0, SURFACE_Y - 1.0, 2.5)), Decor));
    for _ in 0..18 {
        let x = hasard.entre(-DEMI_LARGEUR, DEMI_LARGEUR);
        let y = SURFACE_Y - hasard.entre(8.0, 60.0);
        commands.spawn((rect(Color::srgba(1.0, 1.0, 1.0, 0.07), Vec2::new(hasard.entre(30.0, 90.0), 2.0), Vec3::new(x, y, 2.5)), Decor));
    }
    // Fond : sable ou vase, cailloux, algues
    let fond = rgb(l.fond);
    commands.spawn((rect(fond, Vec2::new(largeur, 200.0), Vec3::new(0.0, FOND_Y - 80.0, 3.0)), Decor));
    let mut x = -DEMI_LARGEUR - 40.0;
    while x < DEMI_LARGEUR + 40.0 {
        let w = hasard.entre(40.0, 110.0);
        let c = Color::srgb(l.fond[0] * 0.75, l.fond[1] * 0.75, l.fond[2] * 0.78);
        commands.spawn((Sprite::from_color(c, Vec2::new(w, hasard.entre(12.0, 30.0))), Transform::from_xyz(x, FOND_Y + 18.0, 3.1).with_rotation(Quat::from_rotation_z(hasard.entre(-0.15, 0.15))), Decor));
        x += w * hasard.entre(0.9, 2.5);
    }
    let algue = Color::srgb(l.collines[0] * 0.6, l.collines[1] * 0.75, l.collines[2] * 0.55);
    for _ in 0..22 {
        let x = hasard.entre(-DEMI_LARGEUR, DEMI_LARGEUR);
        let h = hasard.entre(40.0, 140.0);
        let pied = commands.spawn((Transform::from_xyz(x, FOND_Y + 14.0, 3.2), Visibility::default(), Algue { phase: hasard.entre(0.0, 6.3), ampleur: hasard.entre(0.05, 0.14) }, Decor)).id();
        commands.spawn((Sprite::from_color(algue, Vec2::new(hasard.entre(4.0, 8.0), h)), Transform::from_xyz(0.0, h / 2.0, 0.0), ChildOf(pied)));
    }
    // Ponton : planches et poteaux dans l'eau
    let bois = Color::srgb(0.45, 0.3, 0.18);
    let sombre = Color::srgb(0.3, 0.2, 0.12);
    commands.spawn((rect(bois, Vec2::new(largeur, 14.0), Vec3::new(0.0, PONTON_Y - 7.0, 8.0)), Decor));
    commands.spawn((rect(sombre, Vec2::new(largeur, 3.0), Vec3::new(0.0, PONTON_Y - 15.0, 8.0)), Decor));
    let mut x = -DEMI_LARGEUR - 100.0;
    while x < DEMI_LARGEUR + 100.0 {
        commands.spawn((rect(sombre, Vec2::new(2.0, 14.0), Vec3::new(x, PONTON_Y - 7.0, 8.1)), Decor));
        x += 46.0;
    }
    let mut x = -DEMI_LARGEUR + 30.0;
    while x < DEMI_LARGEUR {
        commands.spawn((rect(sombre, Vec2::new(10.0, 55.0), Vec3::new(x, PONTON_Y - 40.0, 7.9)), Decor));
        x += 180.0;
    }
}

const CHEMISES: [[f32; 3]; 8] = [[0.8, 0.25, 0.2], [0.2, 0.45, 0.8], [0.95, 0.75, 0.2], [0.3, 0.65, 0.35], [0.6, 0.35, 0.7], [0.95, 0.5, 0.2], [0.25, 0.7, 0.75], [0.85, 0.85, 0.85]];

fn poser_equipe(commands: &mut Commands, n: usize, hasard: &mut Hasard, pinceaux: &Pinceaux, mats: &mut Assets<ColorMaterial>) {
    let peau = mats.add(ColorMaterial::from_color(Color::srgb(0.95, 0.78, 0.62)));
    let rouge = mats.add(ColorMaterial::from_color(Color::srgb(0.9, 0.15, 0.12)));
    let pas = DEMI_LARGEUR * 2.0 / n as f32;
    for i in 0..n {
        let x = -DEMI_LARGEUR + pas * (i as f32 + 0.5) - 20.0;
        let c = rgb(CHEMISES[i % CHEMISES.len()]);
        // Le pêcheur, debout sur le ponton
        commands.spawn((rect(Color::srgb(0.2, 0.22, 0.3), Vec2::new(14.0, 14.0), Vec3::new(x, PONTON_Y + 7.0, 9.0)), Equipe, Decor));
        commands.spawn((rect(c, Vec2::new(18.0, 20.0), Vec3::new(x, PONTON_Y + 23.0, 9.0)), Equipe, Decor));
        commands.spawn((Mesh2d(pinceaux.cercle.clone()), MeshMaterial2d(peau.clone()), Transform::from_xyz(x, PONTON_Y + 41.0, 9.1).with_scale(Vec3::splat(8.0)), Equipe, Decor));
        let chapeau = Color::srgb(0.55 + hasard.entre(-0.1, 0.1), 0.45, 0.25);
        commands.spawn((rect(chapeau, Vec2::new(22.0, 4.0), Vec3::new(x, PONTON_Y + 48.0, 9.2)), Equipe, Decor));
        commands.spawn((rect(chapeau, Vec2::new(12.0, 7.0), Vec3::new(x, PONTON_Y + 53.0, 9.2)), Equipe, Decor));
        // La canne, des mains au bout
        let main = Vec2::new(x + 8.0, PONTON_Y + 22.0);
        let bout = Vec2::new(x + 44.0, PONTON_Y + 70.0);
        commands.spawn((segment(Color::srgb(0.35, 0.25, 0.15), main, bout, 3.0, 9.3), Equipe, Decor));
        // Fil, bouchon, hameçon
        let fil = commands.spawn((Sprite::from_color(Color::srgba(0.95, 0.95, 0.95, 0.7), Vec2::new(1.5, 1.0)), Transform::from_xyz(bout.x, bout.y, 8.5), Equipe, Decor)).id();
        let bouchon = commands.spawn((Mesh2d(pinceaux.cercle.clone()), MeshMaterial2d(rouge.clone()), Transform::from_xyz(bout.x, SURFACE_Y, 8.6).with_scale(Vec3::splat(5.0)), Visibility::Hidden, Equipe, Decor)).id();
        commands.spawn((
            Sprite::from_color(Color::srgb(0.75, 0.75, 0.8), Vec2::new(4.0, 7.0)),
            Transform::from_xyz(bout.x, REPOS_Y, 8.6),
            Hamecon { x: bout.x, bout_y: bout.y, y: REPOS_Y, cible_y: REPOS_Y, etat: EtatLigne::Repos, t: hasard.entre(0.0, 1.0), cible: None, prise: None, fil, bouchon },
            Equipe,
            Decor,
        ));
    }
}

/// Un poisson du lieu : espèce tirée au poids (ou imposée), à gauche ou à droite (ou à `x`).
fn nouveau_poisson(
    commands: &mut Commands,
    partie: &Partie,
    hasard: &mut Hasard,
    pinceaux: &mut Pinceaux,
    mats: &mut Assets<ColorMaterial>,
    x: Option<f32>,
    impose: Option<(usize, f32, f32, f32)>,
) -> Entity {
    let lieu = &LIEUX[partie.lieu];
    let (k, prof, vx, x) = match impose {
        Some((k, prof, vx, x0)) => (k, prof, vx, x0),
        None => {
            let poids: Vec<f32> = lieu.especes.iter().map(|e| e.poids).collect();
            let k = hasard.pondere(&poids);
            let e = &lieu.especes[k];
            let prof = hasard.entre(e.profondeur, (e.profondeur + 0.3).min(0.97));
            let sens = if hasard.chance(0.5) { 1.0 } else { -1.0 };
            let vx = sens * e.vitesse * hasard.entre(0.8, 1.2);
            (k, prof, vx, x.unwrap_or(-sens * SORTIE_X * 0.97))
        }
    };
    let g = partie.lieu * NB_ESPECES + k;
    let e = espece(g);
    let dore = hasard.chance(r!(CHANCE_DORE));
    let taille = e.taille * hasard.entre(0.85, 1.15);
    let y = profondeur_y(prof);
    let p = commands
        .spawn((
            Transform::from_xyz(x, y, 5.0 + hasard.entre(0.0, 0.9)).with_scale(Vec3::new(vx.signum() * taille, taille, 1.0)),
            Visibility::default(),
            Poisson { espece: g, dore, vx, base_y: y, phase: hasard.entre(0.0, 6.3), taille, etat: EtatPoisson::Nage, t: 0.0 },
            Decor,
        ))
        .id();
    let dos = pinceaux.couleur(mats, g, dore, 0);
    let ventre = pinceaux.couleur(mats, g, dore, 1);
    let nageoire = pinceaux.couleur(mats, g, dore, 2);
    let parts = [
        (pinceaux.queue.clone(), nageoire.clone(), Transform::from_xyz(0.0, 0.0, 0.001)),
        (pinceaux.nageoire.clone(), nageoire, Transform::from_xyz(0.0, 0.0, 0.001)),
        (pinceaux.corps.clone(), dos, Transform::from_xyz(0.0, 0.0, 0.002)),
        (pinceaux.ventre.clone(), ventre, Transform::from_xyz(0.05, -0.16, 0.003)),
        (pinceaux.cercle.clone(), pinceaux.blanc.clone(), Transform::from_xyz(0.6, 0.08, 0.004).with_scale(Vec3::splat(0.12))),
        (pinceaux.cercle.clone(), pinceaux.noir.clone(), Transform::from_xyz(0.63, 0.08, 0.005).with_scale(Vec3::splat(0.065))),
    ];
    for (m, c, tf) in parts {
        commands.spawn((Mesh2d(m), MeshMaterial2d(c), tf, ChildOf(p)));
    }
    p
}

fn flottant(commands: &mut Commands, polices: &Polices, pos: Vec2, t: impl Into<String>, taille: f32, couleur: Color, duree: f32, vy: f32) {
    commands.spawn((texte2d(polices, t, taille, couleur, true), Transform::from_translation(pos.extend(20.0)), Flottant { t: 0.0, duree, vy, couleur }, Decor));
}

/// Les poissons arrivent par les côtés ; de temps en temps, un banc entier.
#[allow(clippy::too_many_arguments)]
fn apparition(
    mut commands: Commands,
    time: Res<Time>,
    partie: Res<Partie>,
    polices: Res<Polices>,
    mut etang: ResMut<Etang>,
    mut hasard: ResMut<Hasard>,
    mut pinceaux: ResMut<Pinceaux>,
    mut mats: ResMut<Assets<ColorMaterial>>,
    poissons: Query<&Poisson>,
) {
    let dt = time.delta_secs();
    let libres = poissons.iter().filter(|p| matches!(p.etat, EtatPoisson::Nage | EtatPoisson::Attire(_))).count();
    etang.apparition -= dt * partie.appetit();
    if etang.apparition <= 0.0 && libres < partie.poissons_max() {
        etang.apparition = r!(DELAI_POISSON) * hasard.entre(0.6, 1.4);
        nouveau_poisson(&mut commands, &partie, &mut hasard, &mut pinceaux, &mut mats, None, None);
    }
    etang.banc -= dt;
    if etang.banc <= 0.0 {
        etang.banc = r!(DELAI_BANC) * hasard.entre(0.7, 1.3);
        // Un banc : une espèce des trois plus communes, tous ensemble
        let lieu = &LIEUX[partie.lieu];
        let k = hasard.pondere(&[5.0, 3.0, 1.5]);
        let e = &lieu.especes[k];
        let sens = if hasard.chance(0.5) { 1.0 } else { -1.0 };
        let prof = hasard.entre(e.profondeur, (e.profondeur + 0.25).min(0.9));
        let n = 6 + (hasard.f() * 6.0) as usize;
        for i in 0..n {
            let x = -sens * (SORTIE_X * 0.97 + i as f32 * 26.0 + hasard.entre(0.0, 20.0));
            let p = (prof + hasard.entre(-0.06, 0.06)).clamp(0.0, 0.97);
            nouveau_poisson(&mut commands, &partie, &mut hasard, &mut pinceaux, &mut mats, None, Some((k, p, sens * e.vitesse * 1.15, x)));
        }
        flottant(&mut commands, &polices, Vec2::new(0.0, 330.0), format!("Un banc de {} !", e.nom), 26.0, Color::WHITE, 3.0, 6.0);
    }
}

/// Les lignes : descente, attente, touche, remontée ; la prise est gagnée en sortant de l'eau.
#[allow(clippy::too_many_arguments)]
fn lignes(
    mut commands: Commands,
    time: Res<Time>,
    mut partie: ResMut<Partie>,
    mut changement: ResMut<Changement>,
    mut annonces: ResMut<Annonces>,
    polices: Res<Polices>,
    mut hasard: ResMut<Hasard>,
    mut hamecons: Query<(Entity, &mut Hamecon)>,
    mut poissons: Query<(Entity, &mut Poisson, &Transform)>,
) {
    let dt = time.delta_secs();
    let v = r!(VITESSE_HAMECON) * partie.vitesse();
    for (he, mut h) in &mut hamecons {
        h.t += dt;
        match h.etat {
            EtatLigne::Repos => {
                if h.t > 0.4 {
                    h.etat = EtatLigne::Descente;
                    h.t = 0.0;
                    h.cible_y = profondeur_y(hasard.entre(0.05, partie.profondeur_max()));
                }
            }
            EtatLigne::Descente => {
                h.y -= v * dt;
                if h.y <= h.cible_y {
                    h.y = h.cible_y;
                    h.etat = EtatLigne::Attente;
                    h.t = 0.0;
                }
            }
            EtatLigne::Attente => {
                // Le poisson visé est-il encore là et toujours en route ?
                if let Some(c) = h.cible {
                    if !poissons.get(c).is_ok_and(|(_, p, _)| p.etat == EtatPoisson::Attire(he)) {
                        h.cible = None;
                    }
                }
                if h.cible.is_none() {
                    let pos = Vec2::new(h.x, h.y);
                    let r = r!(RAYON_ATTRAIT);
                    let proche = poissons
                        .iter()
                        .filter(|(_, p, _)| p.etat == EtatPoisson::Nage)
                        .map(|(e, _, tf)| (e, tf.translation.truncate().distance(pos)))
                        .filter(|(_, d)| *d < r)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((e, _)) = proche {
                        if let Ok((_, mut p, _)) = poissons.get_mut(e) {
                            p.etat = EtatPoisson::Attire(he);
                            h.cible = Some(e);
                        }
                    }
                }
                if let Some(c) = h.cible {
                    if let Ok((_, mut p, tf)) = poissons.get_mut(c) {
                        if tf.translation.truncate().distance(Vec2::new(h.x, h.y)) < 8.0 + p.taille * 0.3 {
                            p.etat = EtatPoisson::Ferre(he);
                            h.prise = Some(c);
                            h.cible = None;
                            h.etat = EtatLigne::Remontee;
                            h.t = 0.0;
                        }
                    }
                } else if h.t > r!(ATTENTE_MAX) / partie.appetit() {
                    h.etat = EtatLigne::Remontee;
                    h.t = 0.0;
                }
            }
            EtatLigne::Remontee => {
                // Le poisson visé n'a plus de raison de venir
                if let Some(c) = h.cible.take() {
                    if let Ok((_, mut p, tf)) = poissons.get_mut(c) {
                        p.etat = EtatPoisson::Nage;
                        p.base_y = tf.translation.y;
                    }
                }
                h.y += v * 1.3 * dt;
                if h.y >= REPOS_Y {
                    h.y = REPOS_Y;
                    if let Some(c) = h.prise.take() {
                        if let Ok((_, p, _)) = poissons.get(c) {
                            let (g, dore) = (p.espece, p.dore);
                            let (gain, nouvelle) = partie.prise(g, dore, false);
                            commands.entity(c).despawn();
                            let couleur = if dore { Color::srgb(1.0, 0.85, 0.2) } else { Color::srgb(1.0, 0.95, 0.7) };
                            flottant(&mut commands, &polices, Vec2::new(h.x, h.bout_y + 18.0), format!("+{}", court(gain)), if dore { 24.0 } else { 18.0 }, couleur, 1.2, 50.0);
                            annoncer(&mut commands, &polices, &mut changement, &mut annonces, time.elapsed_secs(), g, dore, nouvelle);
                        }
                    }
                    h.etat = EtatLigne::Repos;
                    h.t = 0.0;
                }
            }
        }
    }
}

/// Messages au-dessus de l'étang encore affichés (heure de fin) : les suivants se mettent dessous.
#[derive(Resource, Default)]
struct Annonces(Vec<f32>);

/// Nouvelle espèce ou poisson doré : un message au-dessus de l'étang.
#[allow(clippy::too_many_arguments)]
fn annoncer(commands: &mut Commands, polices: &Polices, changement: &mut Changement, annonces: &mut Annonces, t: f32, g: usize, dore: bool, nouvelle: bool) {
    let mut message = |texte: String, couleur: Color| {
        annonces.0.retain(|fin| *fin > t);
        let y = 290.0 - 30.0 * annonces.0.len().min(4) as f32;
        annonces.0.push(t + 3.0);
        flottant(commands, polices, Vec2::new(0.0, y), texte, 24.0, couleur, 3.0, 5.0);
    };
    if nouvelle {
        changement.0 = true;
        message(format!("Nouvelle espèce : {} !", espece(g).nom), Color::srgb(0.75, 1.0, 0.8));
    }
    if dore {
        message(format!("{} doré !", espece(g).nom), Color::srgb(1.0, 0.82, 0.2));
    }
}

fn nager(mut commands: Commands, time: Res<Time>, hamecons: Query<&Hamecon>, mut poissons: Query<(Entity, &mut Poisson, &mut Transform)>) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (e, mut p, mut tf) in &mut poissons {
        p.t += dt;
        let s = p.taille;
        let onde = (t * 1.7 + p.phase).sin();
        match p.etat {
            EtatPoisson::Nage => {
                tf.translation.x += p.vx * dt;
                tf.translation.y = p.base_y + onde * 5.0;
                tf.scale = Vec3::new(p.vx.signum() * s, s, 1.0);
                tf.rotation = Quat::from_rotation_z((t * 1.7 + p.phase).cos() * 0.06 * p.vx.signum());
                if tf.translation.x.abs() > SORTIE_X {
                    commands.entity(e).despawn();
                }
            }
            EtatPoisson::Attire(h) => match hamecons.get(h) {
                Ok(h) if h.etat == EtatLigne::Attente => {
                    let d = Vec2::new(h.x, h.y) - tf.translation.truncate();
                    let pas = p.vx.abs() * 1.6 * dt;
                    let dir = d.normalize_or_zero();
                    tf.translation += (dir * pas.min(d.length())).extend(0.0);
                    if dir.x.abs() > 0.05 {
                        tf.scale = Vec3::new(dir.x.signum() * s, s, 1.0);
                    }
                    tf.rotation = Quat::from_rotation_z(dir.y.clamp(-0.6, 0.6) * dir.x.signum());
                }
                _ => {
                    p.etat = EtatPoisson::Nage;
                    p.base_y = tf.translation.y;
                }
            },
            EtatPoisson::Ferre(h) => match hamecons.get(h) {
                Ok(h) => {
                    // Pendu à l'hameçon, tête en haut, il se débat
                    tf.translation.x = h.x;
                    tf.translation.y = h.y - s * 0.9;
                    tf.scale = Vec3::new(s, s, 1.0);
                    tf.rotation = Quat::from_rotation_z(PI / 2.0 + (t * 18.0 + p.phase).sin() * 0.35);
                }
                Err(_) => {
                    p.etat = EtatPoisson::Nage;
                    p.base_y = tf.translation.y.min(SURFACE_Y - 20.0);
                    tf.rotation = Quat::IDENTITY;
                }
            },
            EtatPoisson::Attrape => {
                // S'envole en rapetissant
                tf.translation.y += 320.0 * dt;
                let k = (1.0 - p.t / 0.6).max(0.0);
                tf.scale = Vec3::new(tf.scale.x.signum() * s * k, s * k, 1.0);
                tf.rotate_z(8.0 * dt);
                if p.t >= 0.6 {
                    commands.entity(e).despawn();
                }
            }
        }
    }
}

/// Clic sur un poisson (qui nage ou va mordre) : attrapé tout de suite, gain × épuisette.
#[allow(clippy::too_many_arguments)]
fn clic(
    mut commands: Commands,
    time: Res<Time>,
    boutons: Res<ButtonInput<MouseButton>>,
    fenetres: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut partie: ResMut<Partie>,
    mut changement: ResMut<Changement>,
    mut annonces: ResMut<Annonces>,
    absence: Res<Absence>,
    polices: Res<Polices>,
    mut journal: ResMut<Journal>,
    mut poissons: Query<(Entity, &mut Poisson, &Transform)>,
) {
    if !boutons.just_pressed(MouseButton::Left) || absence.gain > 0.0 {
        return;
    }
    let (Ok(w), Ok((cam, gtf))) = (fenetres.single(), camera.single()) else { return };
    let Some(curseur) = w.cursor_position() else { return };
    // Sur le panneau : ce n'est pas pour l'étang
    if curseur.x > w.width() - LARGEUR_PANNEAU {
        return;
    }
    let Ok(pos) = cam.viewport_to_world_2d(gtf, curseur) else { return };
    // Le poisson le plus proche sous le curseur (ellipse un peu agrandie, plus facile à viser)
    let mut meilleur: Option<(f32, Entity, Vec2)> = None;
    for (e, p, tf) in &poissons {
        if !matches!(p.etat, EtatPoisson::Nage | EtatPoisson::Attire(_)) {
            continue;
        }
        let d = pos - tf.translation.truncate();
        let r = (d.x / (p.taille * 1.3)).powi(2) + (d.y / (p.taille * 0.75 + 6.0)).powi(2);
        if r <= 1.0 && meilleur.is_none_or(|m| r < m.0) {
            meilleur = Some((r, e, tf.translation.truncate()));
        }
    }
    let Some((_, e, ou)) = meilleur else { return };
    let Ok((_, mut p, _)) = poissons.get_mut(e) else { return };
    p.etat = EtatPoisson::Attrape;
    p.t = 0.0;
    let (g, dore) = (p.espece, p.dore);
    let (gain, nouvelle) = partie.prise(g, dore, true);
    journal.noter(time.elapsed_secs(), &format!("attrape au clic : {}{} +{}", espece(g).nom, if dore { " (doré)" } else { "" }, court(gain)));
    let couleur = if dore { Color::srgb(1.0, 0.85, 0.2) } else { Color::srgb(0.75, 1.0, 1.0) };
    flottant(&mut commands, &polices, ou + Vec2::Y * 20.0, format!("+{}", court(gain)), if dore { 26.0 } else { 20.0 }, couleur, 1.2, 60.0);
    annoncer(&mut commands, &polices, &mut changement, &mut annonces, time.elapsed_secs(), g, dore, nouvelle);
}

/// Fil (du bout de la canne à l'hameçon), hameçon, bouchon qui flotte et plonge à la touche.
fn dessiner_lignes(
    time: Res<Time>,
    mut hamecons: Query<(&Hamecon, &mut Transform)>,
    mut autres: Query<(&mut Transform, Option<&mut Sprite>, Option<&mut Visibility>), Without<Hamecon>>,
) {
    let t = time.elapsed_secs();
    for (h, mut tf) in &mut hamecons {
        tf.translation.x = h.x;
        tf.translation.y = h.y;
        let long = (h.bout_y - h.y).max(1.0);
        if let Ok((mut ftf, Some(mut s), _)) = autres.get_mut(h.fil) {
            ftf.translation.x = h.x;
            ftf.translation.y = h.y + long / 2.0;
            s.custom_size = Some(Vec2::new(1.5, long));
        }
        if let Ok((mut btf, _, Some(mut vis))) = autres.get_mut(h.bouchon) {
            let sous_l_eau = h.y < SURFACE_Y;
            *vis = if sous_l_eau { Visibility::Inherited } else { Visibility::Hidden };
            let plonge = match h.etat {
                EtatLigne::Remontee if h.prise.is_some() => -4.0 + (t * 25.0).sin() * 2.0,
                EtatLigne::Attente if h.cible.is_some() => (t * 12.0).sin() * 2.0,
                _ => (t * 2.0 + h.x * 0.01).sin() * 1.5,
            };
            btf.translation.x = h.x;
            btf.translation.y = SURFACE_Y + 2.0 + plonge;
        }
    }
}

fn flottants(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Flottant, &mut Transform, &mut TextColor)>) {
    let dt = time.delta_secs();
    for (e, mut f, mut tf, mut c) in &mut q {
        f.t += dt;
        tf.translation.y += f.vy * dt;
        let a = (1.0 - (f.t / f.duree).powi(3)).clamp(0.0, 1.0);
        c.0 = f.couleur.with_alpha(a);
        if f.t >= f.duree {
            commands.entity(e).despawn();
        }
    }
}

fn bulles(
    mut commands: Commands,
    time: Res<Time>,
    mut etang: ResMut<Etang>,
    mut hasard: ResMut<Hasard>,
    pinceaux: Res<Pinceaux>,
    mut q: Query<(Entity, &Bulle, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    etang.bulle -= dt;
    if etang.bulle <= 0.0 {
        etang.bulle = hasard.entre(0.15, 0.6);
        let x = hasard.entre(-DEMI_LARGEUR, DEMI_LARGEUR);
        commands.spawn((
            Mesh2d(pinceaux.cercle.clone()),
            MeshMaterial2d(pinceaux.bulle.clone()),
            Transform::from_xyz(x, FOND_Y + 20.0, 4.0).with_scale(Vec3::splat(hasard.entre(1.5, 4.0))),
            Bulle { vy: hasard.entre(40.0, 90.0), phase: hasard.entre(0.0, 6.3), x0: x },
            Decor,
        ));
    }
    for (e, b, mut tf) in &mut q {
        tf.translation.y += b.vy * dt;
        tf.translation.x = b.x0 + (t * 2.0 + b.phase).sin() * 4.0;
        if tf.translation.y > SURFACE_Y - 4.0 {
            commands.entity(e).despawn();
        }
    }
}

fn algues(time: Res<Time>, mut q: Query<(&Algue, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (a, mut tf) in &mut q {
        tf.rotation = Quat::from_rotation_z((t * 0.9 + a.phase).sin() * a.ampleur);
    }
}
