#![allow(deprecated)] // (Interaction de bevy_ui, encore là en 0.20)
// Pas de console noire derrière le jeu en version release (lancé depuis le bureau)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod reglages;
mod donnees;
mod etang;
mod hasard;
mod interface;
mod journal;
mod nombres;
mod partie;
mod polices;

use bevy::prelude::*;

fn main() {
    reglages::charger();
    let (partie, absence) = partie::charger();
    let mut fenetre = Window { title: "Pêcherie".into(), resolution: (1600_u32, 900_u32).into(), ..default() };
    // Captures (tests) : la fenêtre s'ouvre en arrière-plan, sans prendre le focus ni passer
    // devant ce que fait l'utilisateur
    if reglages::test_arriere_plan() {
        fenetre.focused = false;
        fenetre.window_level = bevy::window::WindowLevel::AlwaysOnBottom;
        fenetre.skip_taskbar = true;
        fenetre.position = bevy::window::WindowPosition::At(IVec2::new(-4000, -4000));
    }
    // (pas de manette : `bevy` est compilé sans gilrs, voir Cargo.toml)
    let plugins = DefaultPlugins.set(WindowPlugin { primary_window: Some(fenetre), ..default() });
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.04, 0.07, 0.12)))
        .add_plugins(plugins)
        .insert_resource(partie)
        .insert_resource(absence)
        .init_resource::<partie::Changement>()
        .init_resource::<journal::Journal>()
        .init_resource::<hasard::Hasard>()
        .add_plugins((polices::PolicesPlugin, etang::EtangPlugin, interface::InterfacePlugin))
        .add_systems(Startup, accelerer)
        .add_systems(Update, (journal::ecrire, partie::suivre, capture_test))
        .add_systems(Last, partie::sauver_en_quittant)
        .run();
}

/// Test : `PECHERIE_VITESSE=x` fait passer le temps du jeu x fois plus vite.
fn accelerer(mut temps: ResMut<Time<Virtual>>) {
    if let Some(v) = std::env::var("PECHERIE_VITESSE").ok().and_then(|v| v.parse::<f32>().ok()) {
        temps.set_relative_speed(v);
    }
}

/// Test : `PECHERIE_CAPTURE=chemin.png` capture la fenêtre du jeu (et seulement elle) puis quitte,
/// au bout d'1,5 s ou à `PECHERIE_CAPTURE_T=s` (temps réel depuis le lancement).
fn capture_test(mut commands: Commands, time: Res<Time<Real>>, mut fait: Local<u8>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("PECHERIE_CAPTURE") else { return };
    let t = std::env::var("PECHERIE_CAPTURE_T").ok().and_then(|t| t.parse::<f32>().ok()).unwrap_or(1.5);
    if *fait == 0 && time.elapsed_secs() >= t {
        *fait = 1;
        use bevy::render::view::screenshot::{save_to_disk, Screenshot};
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if *fait == 1 && time.elapsed_secs() >= t + 0.6 {
        *fait = 2;
        exit.write(AppExit::Success);
    }
}
