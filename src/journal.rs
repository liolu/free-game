//! Journal (`entrees.log`, refait à chaque lancement) : clics, touches, achats, lieux,
//! héritages, avec l'heure (s depuis le lancement). Sert à retrouver après coup ce qui s'est
//! passé en jeu.

use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState;
use bevy::prelude::*;
use std::io::Write;

const FICHIER: &str = "entrees.log";

#[derive(Resource)]
pub struct Journal {
    fichier: Option<std::io::BufWriter<std::fs::File>>,
    /// Temps avant la prochaine écriture sur le disque (s).
    vidage: f32,
}

impl Default for Journal {
    fn default() -> Self {
        let fichier = std::fs::File::create(FICHIER).ok().map(std::io::BufWriter::new);
        let mut j = Self { fichier, vidage: 0.0 };
        j.noter(0.0, "LANCEMENT");
        j
    }
}

impl Journal {
    /// Un événement du jeu (t < 0 : pas d'heure).
    pub fn noter(&mut self, t: f32, quoi: &str) {
        if let Some(f) = &mut self.fichier {
            if t < 0.0 {
                let _ = writeln!(f, "{:>8}  {quoi}", "");
            } else {
                let _ = writeln!(f, "{t:8.3}  {quoi}");
            }
        }
    }

    /// Écrit tout de suite sur le disque.
    pub fn vider(&mut self) {
        if let Some(f) = &mut self.fichier {
            let _ = f.flush();
        }
    }
}

pub fn ecrire(time: Res<Time<Real>>, mut journal: ResMut<Journal>, mut clavier: MessageReader<KeyboardInput>, boutons: Res<ButtonInput<MouseButton>>, fenetres: Query<&Window>) {
    let t = time.elapsed_secs();
    for ev in clavier.read() {
        if ev.repeat {
            continue;
        }
        let quoi = format!("{} {:?}", if ev.state == ButtonState::Pressed { "appui" } else { "relache" }, ev.key_code);
        journal.noter(t, &quoi);
    }
    let pos = fenetres.iter().next().and_then(|w| w.cursor_position());
    for b in boutons.get_just_pressed() {
        let quoi = match pos {
            Some(p) => format!("clic {b:?} ({:.0}, {:.0})", p.x, p.y),
            None => format!("clic {b:?}"),
        };
        journal.noter(t, &quoi);
    }
    journal.vidage -= time.delta_secs();
    if journal.vidage <= 0.0 {
        journal.vidage = 0.5;
        journal.vider();
    }
}
