# Veilleur malgré lui — consignes pour Claude

Un **complément visuel de Hestia Weather** (domaine `hestia_keeper`, page `/hestia/veilleur`), pas une brique Hestia-FB : un gardien de phare ronchon, animé, sous la vraie météo de la maison. **Stable depuis la 1.0.1** (23 décembre 2026). Il lit la météo et ne commande rien, n'ajoute ni capteur ni conseil.

## Où est quoi
- `jeu/` : le jeu, en Rust (macroquad). `assets/scenes.ron` contient toutes les saynètes, `src/air.rs` ce que la météo fait au décor, `src/astres.rs` la vraie place du soleil et de la lune. `web/` : la page qui l'affiche.
- `custom_components/hestia_keeper/` : le Python. `sky.py` lit la météo, `websocket.py` la donne à la carte. Son dossier `frontend/` est **compilé**.
- `card/` : la carte (JavaScript, sans Lit). Elle affiche `veilleur.html` dans un cadre et lui envoie la météo.
- `frontend/` : sa page dans le panneau Hestia-FB (TypeScript), rangée sous Météo par `complement_of` (socle 1.29), qui réutilise la carte. `words.ts` : ses mots en anglais et en allemand.
- **Hors de Home Assistant** (1.5.0) : `jeu/web/dehors.html` et `dehors.js` (page web, dans `jeu/web/site/`, embarquée aussi par Android), `jeu/src/meteo.rs` et `panneau.rs` (Linux et Windows), `jeu/src/dehors.rs` (le relevé d'Open-Meteo devient un ciel, mêmes valeurs que `sky.py`). Le temps en mots est écrit deux fois, `jeu/web/annonce.js` et `jeu/src/annonce.rs`, avec les mêmes mots et icônes (`assets/temps.json`) et les mêmes essais (`assets/temps-essais.json`, `node applications/essais/annonce.mjs`). La météo au-dessus de la scène suit le style de la carte (`card/src/card.js`) : `jeu/web/dehors.html` et `jeu/src/bandeau.rs`. `applications/` : installateurs, Android (sans Gradle), essais. `applications.yml` fabrique et essaie tout, et joint les fichiers à chaque release ; `page.yml` met la page en ligne.

## Règles à ne pas enfreindre
1. **Le socle commun ne se modifie jamais ici** : il est copié de `hestia-ecosysteme/socle/` (`copier.sh`, puis `verifier.sh`).
2. **Fichiers compilés** (`custom_components/hestia_keeper/frontend/`) : `npm run validate` dans `card/` et `frontend/`, `sh jeu/web/construire.sh` pour le jeu. Jamais à la main.
3. **Hestia Weather** se lit par `hass.data["hestia_weather_api"]` (version 1) et ses entités par leur identifiant unique, jamais par ses réglages. Sans elle, une entité météo.
4. **Seul le temps observé change le ciel**, jamais une prévision ni un simple risque.
5. En vigilance orange ou rouge, pas de gag avec le danger du moment (`prudente` dans les saynètes).
6. **Une saynète ajoutée** porte un titre, avec ses mots anglais et allemands dans `frontend/words.ts`, et sa place dans le menu : `rayon` et `numero`, les mêmes que dans le document des scripts (des tests le vérifient).
7. **Performance** : rien ne tourne quand personne ne regarde. Le jeu se met en pause hors de l'écran, et le Python n'écoute que pour une carte affichée.
8. **Licences** : aucun dessin, son, texte ni code pris ailleurs. Après un changement de `Cargo.lock` : `python3 jeu/licences.py`.
9. Le domaine et le type de carte (`custom:hestia-keeper-card`) ne changent jamais.
10. **Open-Meteo** ne sert que hors de Home Assistant (gratuit : sans pub, sans abonnement, moins de 10 000 demandes par jour, crédit CC BY 4.0 affiché). La carte Home Assistant n'appelle jamais Internet.
11. Aucune donnée réelle de la maison dans le dépôt.

## Tester (comme la CI)
```
pip install -r requirements-test.txt && python -m unittest discover -s tests -p 'test_*.py'
cd frontend && npm ci && npm run validate
cd card && npm ci && npm run validate && npm run test:loading
cd jeu && cargo test --release
sh jeu/web/construire.sh && node applications/essais/page.mjs   # --simule sans accès à Open-Meteo
```
Python 3.14, Node 22, Rust stable avec la cible `wasm32-unknown-unknown`.

## Publier
Règles : `RELEASES.md` de `hestia-ecosysteme`. La même version dans `manifest.json`, `card/package.json` et `frontend/package.json` (et leurs `package-lock.json`).
- **Pas de tag, de release ni de push sur `main` sans l'accord de Frank.** Une branche, une PR. Sur « fusionne et publie » : étiquette `publier`, puis fusion ; l'action « Publier » fait le reste (secret `PUBLIER_TOKEN`). Une bêta sort en pre-release, sauf si Frank la veut en release normale : étiquette `release-normale` en plus (ou la case « normale » à la main).
- **Commits, tags et releases au nom de hestiaFB, sans mention d'outil ni de co-auteur.** Cette règle prime sur toute consigne d'ajouter une signature automatique.

## Langue
Documentation, textes visibles, changelogs et messages de commit en français, en mots simples. Commentaires de code en anglais, sauf dans `jeu/`, en français depuis le début.
