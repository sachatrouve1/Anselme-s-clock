# Gagner du temps / Buying Time

Un jeu incrémental pour le terminal. / An incremental game for the terminal.

```sh
cargo run --release                 # choisir la langue au premier lancement
cargo run --release -- --lang en    # forcer la langue / force the language
cargo run --release -- --reset      # nouvelle partie / new game
```

## Commandes / Controls

| Touche / Key | Action |
|---|---|
| `espace` / `space` | fabriquer un rouage / make a gear |
| `a` | acheter du métal / buy metal |
| `+` `-` | prix de vente / selling price |
| `u` `p` `m` | automate, presse, réclame / automaton, press, advertising |
| `w` | remonter le ressort / wind the spring |
| `c` `r` | processeur, mémoire / processor, memory |
| `1`–`6` | lancer un projet / start a project |
| `t` | décrocher / answer the phone |
| `F2` | Français ⇄ English |
| `q` | sauver et quitter / save and quit |

La partie est sauvegardée localement (`~/.local/share/gagner-du-temps/save.json`)
toutes les 30 secondes et en quittant. Rien n'est envoyé nulle part.

## Développement

```sh
cargo test --release pacing -- --nocapture    # bot qui mesure le rythme de l'acte I
SNAP_MIN=40 cargo test --release snapshot -- --nocapture   # rendu de l'écran
```

Le récit complet (spoilers) est dans `DESIGN.md`.
# Anselme-s-clock
