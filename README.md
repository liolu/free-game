# Pêcherie

Petit jeu idle de pêche en 2D, écrit en Rust avec [Bevy](https://bevyengine.org/) 0.20.

Des pêcheurs alignés sur un ponton pêchent tout seuls : les lignes descendent, un poisson vient mordre,
la prise est vendue en sortant de l'eau. Clique sur un poisson pour l'attraper toi-même (et gagner plus).

## Jouer

Télécharge `pecherie.exe` dans la page [Releases](../../releases) et lance-le (Windows 10/11).
La partie est sauvegardée toute seule (`sauvegarde.json`, dans le dossier d'où le jeu est lancé) ;
jeu fermé, les pêcheurs continuent au ralenti (8 h comptées au plus).

- **Matériel** : cannes en plus (jusqu'à 8 pêcheurs), moulinet, appât, plombée (les espèces rares
  nagent au fond), criée, épuisette.
- **Lieux** : Mare aux Grenouilles, Rivière des Saules, Lac de Brume, Lagon Turquoise, Fosse Abyssale —
  5 espèces chacun, et des poissons dorés rares.
- **Carnet** : chaque espèce découverte rapporte +3 % sur toutes les prises.
- **Héritage** : repars de zéro contre des écailles, +10 % chacune, pour toujours.

Touches : 1 à 4 (ou Tab) pour les onglets du panneau.

## Compiler

```powershell
cargo build --release          # target\release\pecherie.exe
cargo build --profile leger    # exe léger (~22 Mo) : target\leger\pecherie.exe
```

Les valeurs par défaut des réglages sont dans le code (`r!(NOM)`) et peuvent être changées dans un
fichier `reglages.txt` à côté du jeu (`NOM=valeur`, une par ligne).
