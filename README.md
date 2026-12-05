<p align="center">
  <img src="docs/images/banniere.png" alt="billy-Nvidia — GTA 6 sur PC, réglé pour une RTX 5050" width="100%">
</p>

<p align="center">
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-2563eb?style=for-the-badge&logo=windows11&logoColor=white">
  <img alt="NVIDIA RTX 50" src="https://img.shields.io/badge/NVIDIA-RTX%2050-76b900?style=for-the-badge&logo=nvidia&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-édition%202021-dea584?style=for-the-badge&logo=rust&logoColor=white">
  <img alt="Dépôt privé" src="https://img.shields.io/badge/dépôt-privé-6b7280?style=for-the-badge&logo=github&logoColor=white">
</p>

<p align="center">
  <b>billy-Nvidia</b> est ma version perso de la couche graphique qui fait tourner le jeu sur PC,<br>
  recompilée et réglée aux petits oignons pour <b>ma machine</b> : frame generation, DLSS et profils adaptés à une <b>RTX 5050</b>.
</p>

<p align="center">
  <a href="#-ma-config">Ma config</a> ·
  <a href="#-ce-que-ça-fait">Ce que ça fait</a> ·
  <a href="#-frame-generation">Frame generation</a> ·
  <a href="#-captures">Captures</a> ·
  <a href="#-compiler">Compiler</a>
</p>

---

> [!IMPORTANT]
> **Dépôt privé, pour moi uniquement.** Sauvegarde de mon travail. Rien n'est distribué, aucun fichier de jeu n'est inclus (le dossier `data/` et les builds `target/` sont exclus). À utiliser avec **mes propres fichiers**.

<p align="center">
  <img src="docs/images/apercu.png" alt="Aperçu en jeu sur ma RTX 5050" width="90%">
</p>

## 💻 Ma config

Tout est réglé pour **cette machine précise** (profil low-end : peu de VRAM, RAM juste) :

| Pièce | Détail |
|:--|:--|
| 🎮 **Carte graphique** | NVIDIA **GeForce RTX 5050** · **8 Go** de VRAM |
| 🧠 **Processeur** | AMD **Ryzen 5 5500** (Zen 3) · 6 cœurs / 12 threads · ~3,6 GHz |
| 📦 **Mémoire** | **16 Go** de RAM |
| 🪟 **Système** | **Windows 11** Professionnel |

> Les profils de rendu sont taillés pour **8 Go de carte** : textures et résolution interne ajustées pour que ça tienne sans saturer la mémoire, et la frame generation DLSS pour gagner des images.

## ✨ Ce que ça fait

<table>
<tr>
<td width="50%" valign="top">

### 🖼️ Images en plus (frame generation)
- **DLSS frame generation** sur les cartes récentes (RTX 40 / **50**).
- **FSR 3** sur les cartes plus anciennes (RTX 20 / 30).
- Au démarrage, le jeu **affiche en haut de l'écran** ce que ta carte peut faire, et pourquoi pas si elle ne peut pas.

### 🎚️ Réglages en jeu (touche F1)
- Type de frame gen : **AUTO / DLSS / FSR 3**.
- Échelle de rendu, résolution interne, qualité.
- Réglé pour rester fluide sur une **petite carte**.

</td>
<td width="50%" valign="top">

### 🧩 Couche de compatibilité
- Traduction **Direct3D 12 → Vulkan** pour faire tourner le jeu sur PC.
- Profils de carte (Series S / Series X) selon ta machine.

### 🔧 Recompilable
- Tout le code source en **Rust**, organisé en modules (rendu, shaders, formats, pont système).
- Je peux changer les réglages et **recompiler** moi-même.

</td>
</tr>
</table>

## 🚀 Frame generation

| Ta carte | Frame generation | Limites |
|:--|:--|:--|
| GeForce **RTX 40 / 50** | **DLSS frame generation** | 2× sur RTX 40 ; jusqu'à 6× sur **RTX 50** |
| GeForce RTX 20 / 30 | **FSR 3** (AMD) | 2× au maximum |
| Autres cartes (sans DLSS) | aucune | — |

> Les DLL de FSR 3 et DLSS appartiennent à AMD et à NVIDIA : elles ne sont **pas** dans ce dépôt, les scripts `Get-*.cmd` vont les chercher à la demande.

## 📸 Captures

<p align="center">
  <img src="docs/images/capture-1.png" alt="En jeu" width="48%">
  <img src="docs/images/capture-2.png" alt="Réglages F1" width="48%">
</p>

> *(Captures prises sur ma RTX 5050.)*

## 🛠️ Compiler

```bash
cargo build --release
```

Le dossier `target/` (build) et `data/` (données de jeu) sont exclus du dépôt — voir `.gitignore`.

---

<p align="center">
  <sub>Sauvegarde personnelle · usage privé · rien n'est distribué.</sub>
</p>
