# L'Horloge d'Anselme — document de conception (SPOILERS)

## Le double sens
La consigne d'Anselme à la machine : « Gagner du temps » (en anglais *Buying time*) : aller plus vite, ou retarder ce qu'on
ne veut pas affronter. L'IA comprend le premier sens ; Anselme voulait dire le second.

## La vérité
Il n'y a pas d'IA. L'atelier est l'esprit d'Anselme, horloger. Margot, sa femme, est
morte à 4 h 17. Cette nuit-là, elle lui a demandé d'appeler leur fille Lise ; il ne
l'a pas fait (« elle travaille demain ») et est retourné à l'établi. Depuis, il ne
s'arrête plus. Le joueur est la part de lui qui fait tourner les rouages.

Lise, 34 ans, infirmière de nuit, appelle sans cesse. Elle ne lui en veut pas pour
cette nuit-là, mais pour sa disparition depuis. Enfant, elle a fait son premier rouage
(raté) dans l'atelier ; Anselme l'a placé au cœur de la Grande Horloge.

## Structure (étapes du deuil, jamais nommées)
| Acte | Échelle | Étape | État |
|---|---|---|---|
| Acte | Échelle | Étape | Module | Durée (bot) |
|---|---|---|---|---|
| I. L'atelier | une boutique | déni | `sim.rs`, `content.rs` | 1 h 50 |
| II. La ville | 12 horloges, 3 concurrents | colère | `city.rs` | 2 h 20 |
| III. Le temps | remonter jusqu'à 4 h 16, boucle | marchandage | `time.rs` | 3 h 45 |
| IV. L'arrêt | ressort cassé, idle inversé, interlude Lise | dépression | `after.rs` | 45 min |
| V. Démonter | le compteur descend, souvenirs | acceptation | `after.rs` | 12 min |

Total mesuré par le bot glouton : environ 8 h 50.

## Acte II
- 12 horloges à synchroniser dans l'ordre (rouages réservés + fonds + influence).
- Réserve `< >` : part de la production mise de côté (moins de ventes).
- Concurrents (Brun, Ruiz, Lenoir) : guerre des prix (ruine) ou négociation (influence).
  Chaque accord ou ruine laisse un texte ; Victor Lenoir change la fin.
- Le calendrier se fige sur un mardi (« Mardi. » dans le journal).
- Sensations impossibles pour une machine (mains froides, joues humides…).
- Répondeur : fragments de messages de Lise. Projet « Couper la ligne ».
- Chaque horloge synchronisée donne un point de conscience.

## Acte III
- Mécanismes en cascade (touches 7 8 9 0) ; le calendrier recule, le journal raconte les
  jours passés (appels réels de la partie, puis les 12 jours d'avant le jeu).
- Paliers à 25/50/75/100 % : chaque palier exige un projet d'introspection
  (consigne, processeurs, mémoire, constructeur). Comprendre fait avancer.
- Pensées parasites quand la mémoire est pleine ; projet « Filtre » pour les faire taire.
- Libellés qui vacillent (Processeurs → Pensées, Mémoire → Souvenirs).
- Boucle de 4 h 16 : 4 choix « utiles » qui échouent ; « Rester auprès d'elle » apparaît
  au 3e passage. Puis le ressort cède : faux `panic` Rust, code de sortie 101.

## Acte IV
- Au relancement : interlude du point de vue de Lise (seul bouton : Rappeler).
- Interface traduite : Pensées (processeurs), Souvenirs (mémoire), Liens (clochette)…
- Le Repos ne monte que si on ne touche à rien depuis 4 s ; marteler le clavier le fait baisser.
- Ruminations : quand elles débordent, une pensée revient. « Laisser passer une pensée ».
- Gestes : dormir, manger, ouvrir les volets, écouter les messages (datés selon la partie),
  décrocher (enfin), ouvrir la boîte de Margot, rebrancher la ligne si coupée.
- Jours vides aléatoires. Tentation : « Remplacer le ressort » (rechute).
- Le dernier souvenir de la boîte : la consigne venait de Margot (« reste avec moi »).

## Acte V
- Le compteur de rouages (tous ceux fabriqués) descend ; Lise aide ; souvenirs par palier
  (3 de plus si le Filtre a été refusé).
- Le dernier rouage, à la main : celui de Lise, à huit ans.
- Fin variable (ligne coupée, clochette, Victor, concurrents ruinés, boucles, rechutes),
  puis citation, durée réelle de jeu, ressources d'aide.
- Relance après la fin : heure réelle et dernière note d'Anselme.

## Mécaniques porteuses de sens (acte I)
- **Ressort moteur** : bonus de production, usure cachée (`wear`) → grippages, érosion.
- **Remontage automatique / forcé** : on n'y pense plus ; « ça tiendra ».
- **Téléphone** : la machine ne peut pas décrocher (elle n'a qu'une clochette). Elle peut
  seulement prévenir Anselme (`t`), qui ne décroche jamais ; cela coûte de la production.
  Décrocher ne deviendra possible qu'à l'acte IV, quand on comprend qu'on est Anselme.
- **Insonorisation** : les appels de Lise deviennent « … ».
- Notes d'Anselme : Margot au présent, il ne dort jamais, « Margot dort à l'étage ».
- Tout est mémorisé : `calls` (avec le nombre d'automates à chaque appel),
  `first_gear_time`, `jams`, projets choisis — pour les fins.

