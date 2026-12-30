# Développement

## Build

Prérequis : Rust (via [rustup](https://rustup.rs/)) et la cible WASI :

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Placez le fichier `target/wasm32-wasip3/release/rpumpkin.wasm` dans le dossier `plugins/` du serveur Pumpkin.

## Structure du projet

```
├── .cargo/config.toml          # cible de build wasm32-wasip3
├── .github/
│   ├── PULL_REQUEST_TEMPLATE.md
│   ├── plugin-info.json        # métadonnées canoniques du listing Market (nom, descriptions, commandes)
│   └── workflows/              # ci.yml, release-please.yml, release.yml
├── docs/
│   ├── en/                     # documentation anglaise
│   └── fr/                     # documentation française
├── market/
│   ├── description.md          # description courte Pumpkin Market (publiée à la release)
│   ├── icon.png                # icône de listing optionnelle (publiée à la release si changée)
│   └── screenshots/            # captures d'écran optionnelles (publiées à la release si changées)
├── skins/
│   ├── gen_skins.py            # générateur de tenues (PNG 64x64, tête transparente)
│   ├── metier_fermier.png.b64  # tenues générées, encodées en base64
│   └── metier_mineur.png.b64
├── CHANGELOG.md                # généré par release-please
├── release-please-config.json  # configuration release-please
├── lang/
│   ├── en.json                 # traductions anglaises (défaut)
│   └── fr.json                 # traductions françaises
└── src/
    ├── lib.rs                  # point d'entrée du plugin, commandes & gestionnaires d'événements
    ├── aliases.rs              # module alias de commandes (aliases.json, /alias)
    ├── autoplant.rs            # plantation automatique des graines tombées (autoplant.json, /autoplant)
    ├── wakeup.rs               # module effet de réveil (wakeup.json, wakeup_data.json, /wakeup)
    ├── storm.rs                # sanction RP « orage de Zeus » (storm.json, storm_data.json, /storm)
    ├── books.rs                # module livres configurables (encodage written_book_content)
    ├── config.rs               # module configuration des fonctionnalités (config.json)
    ├── falling_blocks.rs       # physique expérimentale des blocs qui tombent (falling_blocks.json, /fallingblocks)
    ├── growth_delay.rs         # délais de pousse configurables (growth_delay.json, growth_delay_data.json, /growthdelay)
    ├── i18n.rs                 # module d'internationalisation (API i18n native de Pumpkin)
    ├── sightline.rs            # module ligne de vue des nametags (équipes de scoreboard par joueur)
    └── skins/
        └── mod.rs              # module tenues de métiers (composite tête/corps, extraction d'URL de skin)
```

## Contribuer

- Tout changement passe par une pull request validée par le mainteneur. Jamais de commit direct sur `main`, jamais de merge par soi-même.
- Utilisez une branche dédiée par tâche.
- Les messages de commit doivent suivre [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `chore:`, `docs:`, `ci:`...) — le versioning (release-please) en dépend.
- Mettez à jour le README (et cette documentation) à chaque changement pertinent.
- Une PR n'est proposée à review que lorsque lint, build, tests et CI sont verts.
- La CI exige au moins un label de type sur la PR : `bug`, `enhancement`, `documentation`, `release`, `ci`, `chore`.

## Pipeline CI & release

Tout le flux de publication est automatisé avec trois workflows :

| Étape | Workflow | Déclencheur |
|-------|----------|-------------|
| Validation des PR | `.github/workflows/ci.yml` | chaque pull request, sauf les Release PRs release-please |
| Release PR + auto-merge | `.github/workflows/release-please.yml` | push sur `main` résultant d'une PR mergée (ou `workflow_dispatch` manuel) ; les Release PRs sont auto-mergées avec le secret `RELEASE_TOKEN` |
| Release + publication Market | `.github/workflows/release.yml` | chaque tag `v*`, ou dispatch automatique après que Release Please a créé le tag et la release GitHub |

### 1. Validation des PR (`ci.yml`)

Sur chaque pull request, sauf les Release PRs release-please (branches `release-please--*`) qui sont ignorées. Un groupe de concurrence par PR annule les runs obsolètes quand de nouveaux commits sont poussés :

- job `check` : `cargo fmt --check`, `cargo clippy --release -- -D warnings`, build WASM (`wasm32-wasip3`) + vérification du binaire.
- job `compat` (matrice) : compile le WASM contre chaque tag Pumpkin supporté (`0.3.1+26.4.1-26.70`).
- job `labels` : la PR doit porter au moins un label de type (`bug`, `enhancement`, `documentation`, `release`, `ci`, `chore`).
- job `i18n` : `lang/en.json` et `lang/fr.json` doivent contenir exactement les mêmes clés de traduction.
- job `docs` : le marqueur `<!-- rpumpkin-version: ... -->` dans `README.md` doit correspondre à la `version` dans `Cargo.toml`.

Le merge vers `main` exige une CI verte (protection de branche).

### 2. Release PR (`release-please.yml`)

Sur chaque push sur `main` **résultant d'une PR mergée** (les pushs directs sont ignorés), [release-please](https://github.com/googleapis/release-please) analyse les commits depuis la dernière release. Les commits **doivent** suivre le format Conventional Commits — le type de commit détermine le bump SemVer (`feat:` → mineur, `fix:` → patch, `feat!:` → majeur).

Quand de nouveaux commits publiables sont trouvés, release-please crée (ou met à jour) une **Release PR** qui incrémente la `version` dans `Cargo.toml`, met à jour le marqueur `<!-- rpumpkin-version: ... -->` dans `README.md`, régénère `CHANGELOG.md` et met à jour `.release-please-manifest.json`. Les Release PRs sont auto-mergées avec le secret `RELEASE_TOKEN` (un PAT ou un token GitHub App) une fois les exigences de protection de branche satisfaites ; sans lui, elles doivent être mergées manuellement. Le merge déclenche alors le tag `vX.Y.Z`, la release GitHub, et un dispatch automatique du workflow Release.

### 3. Release (`release.yml`)

Sur un tag `v*`, ou via `workflow_dispatch` avec `version` / `tag_name` / `track` / `dry-run`. Le workflow checkout le tag de release, vérifie que sa version correspond à `Cargo.toml`, compile `rpumpkin.wasm`, le signe optionnellement (Ed25519, quand `PLUGIN_SIGNING_KEY` / `PLUGIN_SIGNING_PUBLIC_KEY` sont configurés), met à jour la release GitHub (nommée `<version_pumpkin>_<version_rpumpkin>`) avec le WASM en pièce jointe et la section correspondante de `CHANGELOG.md` comme notes de release, et publie sur le Pumpkin Market avec l'Action GitHub [pumpkinmc-market-action](https://github.com/damienmillet/pumpkinmc-market-action). L'upload est idempotent (ignoré si le listing a déjà la version) et un dispatch `dry-run` valide tout sans écrire sur le Market.

### Publier sur le Pumpkin Market

Prérequis (première fois uniquement) :

1. Créez une entrée de plugin « rpumpkin » sur [market.pumpkinmc.org](https://market.pumpkinmc.org).
2. Générez un token API Market avec les scopes `plugins:update` et `plugins:versions:upload` (plus `plugins:media:upload` si vous utilisez les mises à jour d'icône/captures), et ajoutez-le comme secret `PUMPKIN_MARKET_TOKEN`.
3. Ajoutez un secret `RELEASE_TOKEN` (PAT fine-grained ou token GitHub App avec lecture/écriture `Contents` et `Pull requests` sur ce dépôt) pour l'auto-merge des Release PRs.
4. Optionnellement, définissez la variable `PUMPKIN_MARKET_PLUGIN_ID` sur l'ID du listing (défaut `157`).
5. **Optionnel — signature Ed25519** : ajoutez la seed privée comme secret `PLUGIN_SIGNING_KEY` et la clé publique dérivée comme variable `PLUGIN_SIGNING_PUBLIC_KEY`. Définissez `PLUGIN_DEVELOPER_NAME` sur le nom embarqué dans les métadonnées signées.
6. **Optionnel — icône du listing** : placez un PNG dans `market/icon.png`.
7. **Optionnel — captures d'écran** : placez des images PNG/JPG/WebP/GIF dans `market/screenshots/`. Elles ne sont uploadées à la release suivante que si `market/` a changé depuis le tag précédent (l'API Market ne fait qu'ajouter des captures).

Les métadonnées du listing (nom, descriptions en-US/fr-FR, commandes avec permissions) sont maintenues dans `.github/plugin-info.json` et combinées avec `README.md` au moment de la release. La description courte affichée sur le listing Market provient de `market/description.md`.

Pour publier une nouvelle version, mergez une PR de développement — aucun tag ni dispatch manuel n'est nécessaire. Pour publier à la main :

```bash
git tag v0.1.1
git push origin v0.1.1
```

## Roadmap

- Canaux de chat basés sur la proximité (rayon RP)
- Système d'inventaire RP (objets fictifs)
- Intégration d'équipes/factions RP
- Événements scriptés (PNJ, quêtes)
