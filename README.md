# L'Horloge d'Anselme / Anselme's Clock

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
| `t` | prévenir Anselme d'un appel / alert Anselme to a call |
| `Tab` | changer de vue (plus tard) / switch view (later) |

D'autres commandes apparaissent au fil du jeu, toujours rappelées en bas de l'écran.
Les chiffres fonctionnent aussi en AZERTY sans majuscule.
/ More controls appear as you play, always listed at the bottom of the screen.
| `F2` | Français ⇄ English |
| `q` | sauver et quitter / save and quit |

La partie est sauvegardée localement (`~/.local/share/anselmes-clock/save.json`)
toutes les 30 secondes et en quittant. Rien n'est envoyé nulle part.

## Développement

```sh
cargo test --release pacing_full -- --nocapture      # bot qui joue toute la partie et mesure le rythme
cargo test --release snapshots_all -- --nocapture    # rendu de tous les écrans (SNAP_EN=1 pour l'anglais)
FIXTURE_OUT=/tmp/x/anselmes-clock/save.json cargo test --release fixture_loop -- --ignored
                                                     # sauvegarde positionnée juste avant la boucle de 4 h 16
                                                     # (à lancer avec XDG_DATA_HOME=/tmp/x)
```

Le récit complet (spoilers) est dans `DESIGN.md`.
# Anselme-s-clock
