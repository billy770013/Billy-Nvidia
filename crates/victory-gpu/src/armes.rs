//! Les armes de GTA 6, et comment on les nomme en français.
//!
//! Les noms ont change depuis GTA 5 : plus de `WEAPON_PISTOL`, mais
//! `weapon_pistol_military`. Les empreintes `joaat` viennent du relevé
//! public DurtyFree/gta-vi-data-dumps, et chacune est verifiee par un test :
//! `joaat(nom) == hash`.

/// Une arme : son nom à l'écran, son nom interne, son empreinte.
pub struct Arme {
    /// Ce qu'on lit dans le menu, en majuscules sans accents.
    pub nom: &'static str,
    /// Le nom que le jeu lui donne.
    pub interne: &'static str,
    /// L'empreinte `joaat` de `interne`, qui ne change pas d'une version du
    /// jeu a l'autre.
    pub hash: u32,
}

const fn a(nom: &'static str, interne: &'static str, hash: u32) -> Arme {
    Arme { nom, interne, hash }
}

pub const ARMES: [Arme; 76] = [
    a("A LANCER A GRENADES", "weapon_thrown_grenade", 0xE973717C),
    a("A LANCER BOMBE", "weapon_thrown_bomb", 0xCF9294B8),
    a("A LANCER GRENADE AVEUGLANTE", "weapon_thrown_flashbang", 0x19CCE48B),
    a("A LANCER MOLOTOV", "weapon_thrown_molotov", 0x7067E7A7),
    a("A LANCER OBJET", "weapon_thrown_item", 0xA7AC1261),
    a("ARME LOURDE MG DE COMBAT", "weapon_heavy_combatmg", 0x65DCF7A5),
    a("ARME LOURDE MITRAILLEUSE", "weapon_heavy_gpmg", 0x13B12163),
    a("CORPS A CORPS BATTE", "weapon_melee_bat", 0x9F870712),
    a("CORPS A CORPS COUTEAU", "weapon_melee_knife", 0xDB21AC8C),
    a("CORPS A CORPS COUTEAU PLIANT", "weapon_melee_knife_folding", 0xDCB2C88F),
    a("CORPS A CORPS CRAN D ARRET", "weapon_melee_knife_spring", 0x69F8257C),
    a("CORPS A CORPS MACHETTE", "weapon_melee_machete", 0x28950C71),
    a("CORPS A CORPS MARTEAU", "weapon_melee_hammer", 0xEE655336),
    a("CORPS A CORPS MASSE", "weapon_melee_sledgehammer", 0xE5A93A13),
    a("CORPS A CORPS MATRAQUE", "weapon_melee_baton", 0x42E64E68),
    a("CORPS A CORPS PIED DE BICHE", "weapon_melee_crowbar", 0x0365E128),
    a("CORPS A CORPS POING AMERICAIN", "weapon_melee_knuckle", 0xA219CC0B),
    a("CORPS A CORPS QUEUE DE BILLARD", "weapon_melee_poolcue", 0x252AA32C),
    a("FUSIL A POMPE A DEUX CANONS", "weapon_shotgun_double", 0x77710C3E),
    a("FUSIL A POMPE A POMPE", "weapon_shotgun_pumpaction", 0x24690BAA),
    a("FUSIL A POMPE AUTOMATIQUE", "weapon_shotgun_auto", 0xC619B3F6),
    a("FUSIL A POMPE CANON SCIE", "weapon_shotgun_sbs", 0x3D2B5E55),
    a("FUSIL A POMPE D ASSAUT", "weapon_shotgun_assault", 0x69CBA836),
    a("FUSIL A POMPE DE COMBAT", "weapon_shotgun_combat", 0x78FC1023),
    a("FUSIL A POMPE SEMI AUTO", "weapon_shotgun_semiauto", 0x6D9BB970),
    a("FUSIL AUTO BULLPUP", "weapon_autorifle_bullpup", 0x9FDF45FC),
    a("FUSIL AUTO CARABINE", "weapon_autorifle_carbine", 0x90B5D44C),
    a("FUSIL AUTO D ASSAUT", "weapon_autorifle_assault", 0x77CB0C4D),
    a("FUSIL AUTO DE BATAILLE", "weapon_autorifle_battle", 0x2DC278D6),
    a("FUSIL AUTO SPECIAL", "weapon_autorifle_special", 0x99099ECD),
    a("FUSIL TACTIQUE CARABINE", "weapon_tacrifle_carbine", 0xABAAB924),
    a("FUSIL TACTIQUE DE CHASSE", "weapon_tacrifle_hunting", 0xDA6EA1DD),
    a("FUSIL TACTIQUE DE PRECISION", "weapon_tacrifle_marksman", 0x26CE0483),
    a("FUSIL TACTIQUE DE TIR", "weapon_tacrifle_sporting", 0x1EF1556B),
    a("LANCEUR A GRENADES", "weapon_launched_grenade", 0xCCE1EA26),
    a("LANCEUR HARPON", "weapon_launched_speargun", 0xC2053771),
    a("LANCEUR LANCE GRENADES", "weapon_launched_compactgl", 0x75086B75),
    a("LANCEUR RPG", "weapon_launched_rpg", 0x81F9D8A3),
    a("MITRAILLETTE COMPACT", "weapon_smg_compact", 0x2600A487),
    a("MITRAILLETTE D ASSAUT", "weapon_smg_assault", 0x3841E9AE),
    a("MITRAILLETTE LOURD", "weapon_smg_heavy", 0xE0F3BAF0),
    a("MITRAILLETTE MACHINE", "weapon_smg_machine", 0x1808B7E2),
    a("MITRAILLETTE MICRO", "weapon_smg_micro", 0x19849D5C),
    a("MITRAILLETTE PDW DE COMBAT", "weapon_smg_combatpdw", 0xE0C9BF6C),
    a("MITRAILLETTE TACTIQUE", "weapon_smg_tactical", 0x25C3E55B),
    a("OUTIL APPAREIL PHOTO", "weapon_tool_camera", 0xD0F2F2E7),
    a("OUTIL BIDON D ESSENCE", "weapon_tool_fuelcan", 0x018F98F8),
    a("OUTIL DETECTEUR", "weapon_tool_detector", 0x0A79C7CC),
    a("OUTIL JUMELLES", "weapon_tool_binoculars", 0x39E0C0CD),
    a("OUTIL LAMPE", "weapon_tool_flashlight", 0xE7085172),
    a("PIEGE MINE DE PROXIMITE", "weapon_proximity_mine", 0x8B204E99),
    a("PISTOLET CALIBRE 50", "weapon_pistol_fiftycal", 0xDF1F5308),
    a("PISTOLET CIVIL", "weapon_pistol_civilian", 0x809294A5),
    a("PISTOLET DE SERVICE", "weapon_pistol_service", 0x62FDA717),
    a("PISTOLET MILITAIRE", "weapon_pistol_military", 0xD5DC4865),
    a("PISTOLET POLYMERE", "weapon_pistol_polymer", 0x63573CFA),
    a("PISTOLET TACTIQUE", "weapon_pistol_tactical", 0x20BEE50F),
    a("REVOLVER CIVIL", "weapon_revolver_civilian", 0xF1C1575A),
    a("REVOLVER COMPACT", "weapon_revolver_compact", 0x904E93C4),
    a("REVOLVER LONG", "weapon_revolver_long", 0xA5DBC466),
    a("REVOLVER LOURD", "weapon_revolver_heavy", 0xDF7BBA8C),
    a("REVOLVER MAGNUM", "weapon_revolver_magnum", 0x02D20B5C),
    a("SNIPER DE CAMPAGNE", "weapon_sniper_country", 0x785B75A9),
    a("SNIPER DE CHASSE", "weapon_sniper_hunter", 0xFE6C6C73),
    a("SNIPER DE SERVICE", "weapon_sniper_service", 0x681AF4EE),
    a("SNIPER LOURD", "weapon_sniper_heavy", 0xA1AF081F),
    a("SPECIAL PISTOLET DE DETRESSE", "weapon_special_flaregun", 0xBD241CA3),
    a("SPECIAL TASER", "weapon_special_stungun", 0x4B741DB7),
    a("SPORT BALLON DE BASKET", "weapon_sports_basketball", 0x2CB4FDBE),
    a("SPORT BALLON DE FOOT US", "weapon_sports_american_football", 0x056AB8BD),
    a("SPORT CANNE A PECHE", "weapon_sports_fishingrod", 0xF71EAF88),
    a("SPORT CLUB DE GOLF", "weapon_sports_golfclub", 0x0B7318B4),
    a("SPORT FRISBEE", "weapon_sports_flying_disc", 0x19B78236),
    a("SPORT RAQUETTE", "weapon_sports_tennis_racket", 0x359273AB),
    a("SPORT VOLLEY", "weapon_sports_volleyball", 0xD5AC2328),
    // 04/12 : posee EN FIN de table expres. Les armes sont rangees par nom
    // francais, mais Billy connait la position des siennes ; une insertion
    // alphabetique decalerait tout le menu.
    //
    // Les poings manquaient alors qu'ils sont dans le releve DurtyFree. C'est
    // le seul moyen PROPRE de ranger ses armes : sans eux, le menu peut
    // donner une arme mais jamais en sortir.
    a("MAINS NUES RANGE LES ARMES", "weapon_unarmed", 0xA271_9263),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn joaat(nom: &str) -> u32 {
        let mut h: u32 = 0;
        for c in nom.to_ascii_lowercase().bytes() {
            h = h.wrapping_add(u32::from(c));
            h = h.wrapping_add(h << 10);
            h ^= h >> 6;
        }
        h = h.wrapping_add(h << 3);
        h ^= h >> 11;
        h.wrapping_add(h << 15)
    }

    /// Chaque arme porte bien son empreinte : une faute de frappe dans un nom
    /// donnerait une arme que le jeu ne connait pas, en silence.
    #[test]
    fn chaque_arme_porte_son_empreinte() {
        for arme in &ARMES {
            assert_eq!(joaat(arme.interne), arme.hash, "{}", arme.interne);
        }
    }

    #[test]
    fn aucun_doublon() {
        let mut vus = std::collections::HashSet::new();
        for arme in &ARMES {
            assert!(vus.insert(arme.hash), "deux fois : {}", arme.interne);
        }
    }

    /// Les noms affiches tiennent dans la boite et n'ont que des majuscules :
    /// la police du moteur n'a ni minuscules ni accents.
    #[test]
    fn les_noms_sont_affichables() {
        for arme in &ARMES {
            assert!(arme.nom.len() <= 30, "trop long : {}", arme.nom);
            assert!(
                arme.nom.bytes().all(|b| b.is_ascii_uppercase() || b == b' ' || b.is_ascii_digit()),
                "pas en majuscules : {}",
                arme.nom
            );
        }
    }
}
