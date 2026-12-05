# Projet perso — couche graphique

Dépôt **privé** de sauvegarde. Travaux personnels sur une couche de
compatibilité graphique (Direct3D 12 / Vulkan) et sur la génération d'images
intermédiaires (frame generation) selon la carte :

- cartes récentes : génération d'images par la techno du constructeur ;
- cartes plus anciennes : solution ouverte équivalente (FSR 3) ;
- réglages d'échelle de rendu, de résolution et de qualité dans un menu en jeu (F1).

## Organisation

```
crates/   les bibliothèques (rendu, shaders, formats, pont système)
apps/     les exécutables
scripts/  scripts de lancement et d'outillage
docs/     notes techniques
tests/    tests
```

## Compiler

```
cargo build --release
```

Dossier `target/` et données de test exclus du dépôt (voir `.gitignore`).

---

*Sauvegarde personnelle, à usage privé. Rien n'est distribué.*
