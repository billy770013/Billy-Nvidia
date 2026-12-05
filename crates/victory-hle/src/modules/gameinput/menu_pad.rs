//! Observe the focused slot-zero pad for F1 and route button edges to its open menu.
use std::time::{Duration, Instant};
use victory_gpu::SettingsPadMode;

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, PadState, RIGHT, RIGHT_SHOULDER, RIGHT_STICK,
    UP, X, Y,
};

const STICKS: u32 = LEFT_STICK | RIGHT_STICK;
const NAVIGATION: u32 = UP | DOWN | LEFT | RIGHT | A | B;
const CHORD_WINDOW: Duration = Duration::from_millis(250);
const TOGGLE: u16 = 0x70; // VK_F1

/// Le mod menu garde ses raccourcis dans `victory-gpu`, pour que son menu
/// puisse les regler. Les deux cotes doivent donc nommer les memes bits.
/// Ce bloc le verifie a la compilation : changer un bit d'un seul cote
/// arrete le build au lieu de donner un menu qui repond de travers.
const _: () = {
    assert!(victory_gpu::PAD_A == A);
    assert!(victory_gpu::PAD_B == B);
    assert!(victory_gpu::PAD_X == X);
    assert!(victory_gpu::PAD_Y == Y);
    assert!(victory_gpu::PAD_HAUT == UP);
    assert!(victory_gpu::PAD_BAS == DOWN);
    assert!(victory_gpu::PAD_GAUCHE == LEFT);
    assert!(victory_gpu::PAD_DROITE == RIGHT);
    assert!(victory_gpu::PAD_L1 == LEFT_SHOULDER);
    assert!(victory_gpu::PAD_R1 == RIGHT_SHOULDER);
    assert!(victory_gpu::PAD_L3 == LEFT_STICK);
    assert!(victory_gpu::PAD_R3 == RIGHT_STICK);
};

#[derive(Default)]
pub(super) struct MenuPad {
    previous: Option<u32>,
    chord_armed: bool,
    first_click: Option<Instant>,
    captured: u32,
    /// Les boutons ramasses pendant qu'on apprend un nouveau raccourci.
    appris: u32,
}

impl MenuPad {
    /// Cancel outstanding actions and forget edges on disconnect, owner change or focus loss.
    pub(super) fn disconnected(&mut self, notify: impl FnOnce(Option<u16>)) {
        if self.previous.take().is_some() {
            notify(None);
            // Le mod menu aussi : sinon un appui non lu resterait en attente
            // et partirait au retour, longtemps apres le geste.
            victory_gpu::modmenu_pad_key(None);
        }
        self.captured = 0;
    }

    // Time qualifies only the overlay shortcut. Each stick bit passes through on every sample.
    fn shortcut(&mut self, sticks: u32, previous: u32, clock: impl FnOnce() -> Instant) -> bool {
        if sticks == 0 {
            self.chord_armed = true;
            self.first_click = None;
        } else if self.chord_armed && sticks != previous {
            if sticks != STICKS {
                self.first_click = Some(clock());
            } else {
                self.chord_armed = false;
                return self.first_click.is_none_or(|first| {
                    clock().saturating_duration_since(first) <= CHORD_WINDOW
                });
            }
        }
        false
    }

    pub(super) fn filter(
        &mut self,
        pad: &mut Option<PadState>,
        mode: SettingsPadMode,
        context: impl FnOnce() -> (bool, bool, bool),
        clock: impl FnOnce() -> Instant,
        notify: impl FnOnce(Option<u16>),
    ) {
        if mode == SettingsPadMode::Off {
            return;
        }
        let Some(pad) = pad else {
            self.disconnected(notify);
            return;
        };
        let (focused, open, pending) = context();
        if !focused {
            self.disconnected(notify);
            return;
        }
        let buttons = pad.buttons;
        let sticks = buttons & STICKS;
        let Some(previous) = self.previous.replace(buttons) else {
            self.first_click = None;
            self.chord_armed = sticks == 0;
            return;
        };
        let pressed = buttons & !previous & NAVIGATION;
        self.captured &= buttons;
        if mode == SettingsPadMode::StickShortcut && self.shortcut(sticks, previous & STICKS, clock) {
            notify(Some(TOGGLE));
        } else if open && !pending && pressed != 0 {
            self.captured |= pressed;
            // Settings can be saved immediately. Require a single navigation button.
            let key = match buttons & NAVIGATION {
                UP => Some(0x26),    // VK_UP
                DOWN => Some(0x28),  // VK_DOWN
                LEFT => Some(0x25),  // VK_LEFT
                RIGHT => Some(0x27), // VK_RIGHT
                A => Some(0x0d),     // VK_RETURN
                B => Some(0x1b),     // VK_ESCAPE
                _ => None,
            };
            if let Some(key) = key {
                notify(Some(key));
            }
        }
        self.billy(buttons, previous, open);
        pad.buttons &= !self.captured;
    }

    /// Le mod menu. Il passe apres le menu des reglages : tant que celui-ci
    /// est ouvert (`settings`), il ne touche a rien, sinon les deux liraient
    /// les memes boutons.
    ///
    /// Les boutons employes rejoignent `captured`, donc ils sont retires de
    /// ce que le jeu recoit : appuyer sur A pour valider ne fait pas tirer.
    fn billy(&mut self, buttons: u32, previous: u32, settings: bool) {
        use std::sync::atomic::Ordering;
        if settings {
            return;
        }
        let binds = &victory_gpu::MODMENU_PAD_BINDS;

        // Le menu attend un nouveau raccourci : on ramasse tout ce qui est
        // enfonce, et on tranche quand tout est relache. C'est ce qui permet
        // d'apprendre une paire comme L1 + BAS d'un seul geste.
        let apprend = victory_gpu::MODMENU_PAD_LEARN.load(Ordering::Relaxed) as usize;
        if apprend != 0 && apprend <= binds.len() {
            self.captured |= buttons;
            self.appris |= buttons;
            if buttons == 0 && self.appris != 0 {
                binds[apprend - 1].store(self.appris, Ordering::Relaxed);
                victory_gpu::MODMENU_PAD_LEARN.store(0, Ordering::Relaxed);
                victory_gpu::garder_boutons_manette();
                self.appris = 0;
            }
            return;
        }
        self.appris = 0;

        // Ouvrir et fermer : tous les boutons du raccourci enfonces, alors
        // qu'ils ne l'etaient pas tous au tour d'avant.
        let ouvrir = binds[0].load(Ordering::Relaxed);
        let au_complet = |b: u32| ouvrir != 0 && b & ouvrir == ouvrir;
        if au_complet(buttons) && !au_complet(previous) {
            self.captured |= ouvrir;
            victory_gpu::modmenu_toggle();
            return;
        }
        if !victory_gpu::modmenu_open() {
            return;
        }
        // Si le raccourci melange un bouton d'epaule et une direction (L1 +
        // BAS), tenir L1 ne doit pas faire defiler la liste avant que BAS
        // arrive. Tant qu'un bouton du raccourci qui ne sert a rien d'autre
        // est tenu, on ne navigue pas.
        let seul_pour_ouvrir = (1..binds.len())
            .fold(ouvrir, |reste, i| reste & !binds[i].load(Ordering::Relaxed));
        if seul_pour_ouvrir != 0 && buttons & seul_pour_ouvrir == seul_pour_ouvrir {
            // Et le jeu ne le recoit pas non plus : menu ouvert, la manette
            // est a nous.
            self.captured |= seul_pour_ouvrir;
            return;
        }
        // Chaque action regardee a son tour : le premier raccourci au complet
        // qui vient d'etre forme gagne.
        for (rang, touche) in [
            (1_usize, 0x26_u16), // VK_UP
            (2, 0x28),           // VK_DOWN
            (3, 0x25),           // VK_LEFT
            (4, 0x27),           // VK_RIGHT
            (5, 0x0d),           // VK_RETURN
            (6, 0x08),           // VK_BACK, le retour arriere
            (7, 0x56),           // V, « elle marche »
            (8, 0x52),           // R, « elle ne fait rien »
        ] {
            let bind = binds[rang].load(Ordering::Relaxed);
            if bind != 0 && buttons & bind == bind && previous & bind != bind {
                self.captured |= bind;
                victory_gpu::modmenu_pad_key(Some(touche));
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests;
