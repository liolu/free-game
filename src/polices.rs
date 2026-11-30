//! Polices : Segoe UI de Windows (la police par défaut de Bevy n'a pas les accents), lue au
//! lancement ; sinon la police de Bevy.

use bevy::prelude::*;

#[derive(Resource, Clone)]
pub struct Polices {
    pub texte: Handle<Font>,
    pub gras: Handle<Font>,
}

pub struct PolicesPlugin;

impl Plugin for PolicesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, charger);
    }
}

fn charger(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let dossier = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let mut lire = |nom: &str| std::fs::read(format!("{dossier}\\Fonts\\{nom}")).ok().map(|b| fonts.add(Font::from_bytes(b)));
    let texte = lire("segoeui.ttf").unwrap_or_default();
    let gras = lire("segoeuib.ttf").unwrap_or_else(|| texte.clone());
    commands.insert_resource(Polices { texte, gras });
}

fn police(p: &Polices, taille: f32, gras: bool) -> TextFont {
    TextFont { font: if gras { p.gras.clone() } else { p.texte.clone() }.into(), font_size: FontSize::Px(taille), ..default() }
}

/// Un texte d'interface.
pub fn texte(p: &Polices, t: impl Into<String>, taille: f32, c: Color, gras: bool) -> impl Bundle {
    (Text::new(t), police(p, taille, gras), TextColor(c))
}

/// Un texte posé dans l'étang (coordonnées du monde).
pub fn texte2d(p: &Polices, t: impl Into<String>, taille: f32, c: Color, gras: bool) -> impl Bundle {
    (Text2d::new(t), police(p, taille, gras), TextColor(c))
}
