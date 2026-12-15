/// All EddaWorld / Ragnarok EffectStatusIDs and Buff/Stuff/Debuff catalogs.
/// Keeps exact C# enum names for 1:1 `Profile/*.json` compatibility!

#[allow(dead_code)]
pub mod status_id {
    pub const PROVOKE: u32 = 0;
    pub const ENDURE: u32 = 1;
    pub const TWOHANDQUICKEN: u32 = 2;
    pub const CONCENTRATION: u32 = 3;
    pub const HIDING: u32 = 4;
    pub const CLOAKING: u32 = 5;
    pub const ENCHANTPOISON: u32 = 6;
    pub const POISONREACT: u32 = 7;
    pub const QUAGMIRE: u32 = 8;
    pub const ANGELUS: u32 = 9;
    pub const BLESSING: u32 = 10;
    pub const INC_AGI: u32 = 12;
    pub const DECREASE_AGI: u32 = 13;
    pub const IMPOSITIO: u32 = 15;
    pub const ASPERSIO: u32 = 17;
    pub const MAGNIFICAT: u32 = 20;
    pub const GLORIA: u32 = 21;
    pub const ADRENALINE: u32 = 23;
    pub const WEAPONPERFECT: u32 = 24;
    pub const OVERTHRUST: u32 = 25;
    pub const MAXIMIZE: u32 = 26;
    pub const CRAZY_UPROAR: u32 = 30;
    pub const ENERGYCOAT: u32 = 31;
    pub const HALLUCINATION: u32 = 34;
    pub const CONCENTRATION_POTION: u32 = 37;
    pub const AWAKENING_POTION: u32 = 38;
    pub const BERSERK_POTION: u32 = 39;
    pub const ASPDPOTIONINFINITY: u32 = 40;
    pub const SPEED_POT: u32 = 41;
    pub const PROTECTARMOR: u32 = 56;
    pub const AUTOGUARD: u32 = 58;
    pub const REFLECTSHIELD: u32 = 59;
    pub const PROVIDENCE: u32 = 61;
    pub const DEFENDER: u32 = 62;
    pub const AUTOSPELL: u32 = 65;
    pub const SPEARQUICKEN: u32 = 68;
    pub const WHISTLE: u32 = 70;
    pub const ASSASSIN_CROSS: u32 = 71;
    pub const POEMBRAGI: u32 = 72;
    pub const APPLEIDUN: u32 = 73;
    pub const FORTUNEKISS: u32 = 76;
    pub const SERVICEFORYOU: u32 = 77;
    pub const DRUMBATTLEFIELD: u32 = 80;
    pub const RINGNIBELUNGEN: u32 = 81;
    pub const FURY: u32 = 86;
    pub const STEELBODY: u32 = 87;
    pub const PROPERTYFIRE: u32 = 90;
    pub const PROPERTYWATER: u32 = 91;
    pub const PROPERTYWIND: u32 = 92;
    pub const PROPERTYGROUND: u32 = 93;
    pub const AURABLADE: u32 = 103;
    pub const PARRYING: u32 = 104;
    pub const LKCONCENTRATION: u32 = 105;
    pub const BERSERK: u32 = 107;
    pub const SACRIFICE: u32 = 108;
    pub const ASSUMPTIO: u32 = 110;
    pub const MYST_AMPLIFY: u32 = 113;
    pub const EDP: u32 = 114;
    pub const TRUESIGHT: u32 = 115;
    pub const WINDWALK: u32 = 116;
    pub const MELTDOWN: u32 = 117;
    pub const CARTBOOST: u32 = 118;
    pub const SWORDREJECT: u32 = 120;
    pub const BLEEDING: u32 = 124;
    pub const MEMORIZE: u32 = 127;
    pub const MAGNUM: u32 = 131;
    pub const AUTOBERSERK: u32 = 132;
    pub const RUN: u32 = 133;
    pub const DODGE_ON: u32 = 143;
    pub const PROPERTYDARK: u32 = 146;
    pub const ADRENALINE2: u32 = 147;
    pub const PROPERTYTELEKINESIS: u32 = 148;
    pub const RESENTMENT_BOX: u32 = 150;
    pub const DROWSINESS_BOX: u32 = 151;
    pub const KAITE: u32 = 153;
    pub const ONEHANDQUICKEN: u32 = 161;
    pub const SG_WARM: u32 = 164;
    pub const WARM: u32 = 165;
    pub const MOON_WARM: u32 = 166;
    pub const STAR_WARM: u32 = 167;
    pub const SUN_COMFORT: u32 = 169;
    pub const MOON_COMFORT: u32 = 170;
    pub const STAR_COMFORT: u32 = 171;
    pub const PRESERVE: u32 = 181;
    pub const CHASEWALK: u32 = 182;
    pub const SUNLIGHT_BOX: u32 = 184;
    pub const DOUBLECASTING: u32 = 186;
    pub const OVERTHRUSTMAX: u32 = 188;
    pub const HOM_AVOID: u32 = 192;
    pub const CR_SHRINK: u32 = 197;
    pub const SIGHTBLASTER: u32 = 198;
    pub const MADNESSCANCEL: u32 = 203;
    pub const GATLINGFEVER: u32 = 204;
    pub const PEEL_CHANGE: u32 = 206;
    pub const AURA_NINJA: u32 = 208;
    pub const ADJUSTMENT: u32 = 209;
    pub const ACCURACY: u32 = 210;
    pub const FOOD_STR: u32 = 241;
    pub const FOOD_AGI: u32 = 242;
    pub const FOOD_VIT: u32 = 243;
    pub const FOOD_DEX: u32 = 244;
    pub const FOOD_INT: u32 = 245;
    pub const FOOD_LUK: u32 = 246;
    pub const FLEE_SCROLL: u32 = 247;
    pub const ACCURACY_SCROLL: u32 = 248;
    pub const CASH_PLUSEXP: u32 = 250;
    pub const CASH_RECEIVEITEM: u32 = 252;
    pub const FOOD_STR_CASH: u32 = 271;
    pub const FOOD_AGI_CASH: u32 = 272;
    pub const FOOD_VIT_CASH: u32 = 273;
    pub const FOOD_DEX_CASH: u32 = 274;
    pub const FOOD_INT_CASH: u32 = 275;
    pub const FOOD_LUK_CASH: u32 = 276;
    pub const SLOW_CAST: u32 = 282;
    pub const CRITICALWOUND: u32 = 286;
    pub const BOX_OF_THUNDER: u32 = 289;
    pub const REGENERATION_POTION: u32 = 292;
    pub const CRITICALPERCENT: u32 = 295;
    pub const GLASS_OF_ILLUSION: u32 = 296;
    pub const SPELLBREAKER: u32 = 300;
    pub const TARGET_BLOOD: u32 = 301;
    pub const GHOSTRING: u32 = 302;
    pub const CASH_PLUSECLASSXP: u32 = 312;
    pub const ENCHANT_BLADE: u32 = 316;
    pub const FREEZING: u32 = 351;
    pub const TAO_GUNKA: u32 = 368;
    pub const ABELHA: u32 = 369;
    pub const ORC_HEROI: u32 = 370;
    pub const SR_ORCS: u32 = 371;
    pub const EFST_EXEEDBREAK: u32 = 400;
    pub const ACARAJE: u32 = 414;
    pub const DEEP_SLEEP: u32 = 435;
    pub const MANDRAGORA: u32 = 470;
    pub const HP_INCREASE_POTION_LARGE: u32 = 480;
    pub const SP_INCREASE_POTION_LARGE: u32 = 481;
    pub const VITATA_POTION: u32 = 483;
    pub const ENRICH_CELERMINE_JUICE: u32 = 484;
    pub const FULL_SWINGK: u32 = 486;
    pub const MANA_PLUS: u32 = 487;
    pub const RIDDING: u32 = 613;
    pub const OVERLAPEXPUP: u32 = 618;
    pub const SIT: u32 = 622;
    pub const COMBAT_PILL: u32 = 662;
    pub const RED_BOOSTER: u32 = 664;
    pub const ALMIGHTY: u32 = 685;
    pub const STONECURSE: u32 = 875;
    pub const FROZEN: u32 = 876;
    pub const STUN: u32 = 877;
    pub const SLEEP: u32 = 878;
    pub const BURNING: u32 = 881;
    pub const POISON: u32 = 883;
    pub const CURSE: u32 = 884;
    pub const SILENCE: u32 = 885;
    pub const CONFUSION: u32 = 886;
    pub const BLIND: u32 = 887;
    pub const RESIST_PROPERTY_WATER: u32 = 908;
    pub const RESIST_PROPERTY_GROUND: u32 = 909;
    pub const RESIST_PROPERTY_FIRE: u32 = 910;
    pub const RESIST_PROPERTY_WIND: u32 = 911;
    pub const MAGICAL_BULLET: u32 = 966;
    pub const BASILICA: u32 = 1122;
    pub const REF_T_POTION: u32 = 1169;
    pub const RED_HERB_ACTIVATOR: u32 = 1170;
    pub const BLUE_HERB_ACTIVATOR: u32 = 1171;
    pub const SPIRIT: u32 = 1401;
    pub const EDDA_SHADOW_SPELL: u32 = 1904;
    pub const EDDA_SILVER_X: u32 = 1905;
    pub const EDDA_SCARABA_REPEL: u32 = 1906;
    pub const MENTAL_POTION: u32 = 1907;
    pub const COMPETITIVA: u32 = 1913;
    pub const EDDA_MAGNUM_ATK: u32 = 1914;
    pub const MIRACLE: u32 = 1915;
    pub const EDDA_SENSE: u32 = 1917;
    pub const FUSION: u32 = 1918;
    pub const EDDA_NML_SPIRIT: u32 = 1919;
    pub const SHADOWLOGY: u32 = 1920;
    pub const STR_BISCUIT_STICK: u32 = 2035;
    pub const VIT_BISCUIT_STICK: u32 = 2036;
    pub const AGI_BISCUIT_STICK: u32 = 2037;
    pub const INT_BISCUIT_STICK: u32 = 2038;
    pub const DEX_BISCUIT_STICK: u32 = 2039;
    pub const LUK_BISCUIT_STICK: u32 = 2040;
    pub const FULL_PROTECTION: u32 = 2045;
    pub const ANTI_BOT: u32 = 5020;

    pub fn is_warm_variant(id: u32) -> bool {
        matches!(id, SG_WARM | WARM | MOON_WARM | STAR_WARM)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BuffDef {
    pub name: &'static str,
    pub id: u32,
    pub enum_name: &'static str,
    pub icon_key: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BuffCategory {
    pub title: &'static str,
    pub items: &'static [BuffDef],
}

use status_id as sid;

pub const SKILL_CATEGORIES: &[BuffCategory] = &[
    BuffCategory {
        title: "Archer Skills",
        items: &[
            BuffDef { name: "Concentração", id: sid::CONCENTRATION, enum_name: "CONCENTRATION", icon_key: "ac_concentration" },
            BuffDef { name: "Caminho do Vento", id: sid::WINDWALK, enum_name: "WINDWALK", icon_key: "sn_windwalk" },
            BuffDef { name: "Visão Real", id: sid::TRUESIGHT, enum_name: "TRUESIGHT", icon_key: "sn_sight" },
            BuffDef { name: "Poema de Bragi", id: sid::POEMBRAGI, enum_name: "POEMBRAGI", icon_key: "poem_of_bragi" },
            BuffDef { name: "Anel dos Nibelungos", id: sid::RINGNIBELUNGEN, enum_name: "RINGNIBELUNGEN", icon_key: "ring_nibelungen" },
            BuffDef { name: "Rufar dos Tambores", id: sid::DRUMBATTLEFIELD, enum_name: "DRUMBATTLEFIELD", icon_key: "drumbattlefield" },
            BuffDef { name: "Crepúsculo Sangrento", id: sid::ASSASSIN_CROSS, enum_name: "ASSASSIN_CROSS", icon_key: "assassin_cross" },
            BuffDef { name: "Maçãs de Idun", id: sid::APPLEIDUN, enum_name: "APPLEIDUN", icon_key: "apple_idum" },
            BuffDef { name: "Assovio", id: sid::WHISTLE, enum_name: "WHISTLE", icon_key: "skill_whistle" },
            BuffDef { name: "Beijo da Sorte", id: sid::FORTUNEKISS, enum_name: "FORTUNEKISS", icon_key: "skill_fortunekiss" },
            BuffDef { name: "Dança Cigana", id: sid::SERVICEFORYOU, enum_name: "SERVICEFORYOU", icon_key: "skill_serviceforyou" },
        ],
    },
    BuffCategory {
        title: "Swordsman Skills",
        items: &[
            BuffDef { name: "Vigor", id: sid::ENDURE, enum_name: "ENDURE", icon_key: "sm_endure" },
            BuffDef { name: "Instinto de Sobrevivência", id: sid::AUTOBERSERK, enum_name: "AUTOBERSERK", icon_key: "sm_autoberserk" },
            BuffDef { name: "Bloqueio", id: sid::AUTOGUARD, enum_name: "AUTOGUARD", icon_key: "cr_autoguard" },
            BuffDef { name: "Escudo Refletor", id: sid::REFLECTSHIELD, enum_name: "REFLECTSHIELD", icon_key: "cr_reflectshield" },
            BuffDef { name: "Rapidez com Lança", id: sid::SPEARQUICKEN, enum_name: "SPEARQUICKEN", icon_key: "cr_spearquicken" },
            BuffDef { name: "Aura Sagrada", id: sid::DEFENDER, enum_name: "DEFENDER", icon_key: "cr_defender" },
            BuffDef { name: "Dedicação", id: sid::EFST_EXEEDBREAK, enum_name: "EFST_EXEEDBREAK", icon_key: "skill_dedicacao" },
            BuffDef { name: "Frenesi", id: sid::BERSERK, enum_name: "BERSERK", icon_key: "lk_berserk" },
            BuffDef { name: "Rapidez com Duas Mãos", id: sid::TWOHANDQUICKEN, enum_name: "TWOHANDQUICKEN", icon_key: "mer_quicken" },
            BuffDef { name: "Aparar Golpe", id: sid::PARRYING, enum_name: "PARRYING", icon_key: "ms_parrying" },
            BuffDef { name: "Lâmina de Aura", id: sid::ENCHANT_BLADE, enum_name: "ENCHANT_BLADE", icon_key: "skill_aurablade" },
            BuffDef { name: "Submissão", id: sid::CR_SHRINK, enum_name: "CR_SHRINK", icon_key: "cr_shrink" },
            BuffDef { name: "Impacto Explosivo", id: sid::EDDA_MAGNUM_ATK, enum_name: "EDDA_MAGNUM_ATK", icon_key: "skill_magnum" },
            BuffDef { name: "Rapidez com Uma Mão", id: sid::ONEHANDQUICKEN, enum_name: "ONEHANDQUICKEN", icon_key: "onehand" },
            BuffDef { name: "Sacrifício do Mártir", id: sid::SACRIFICE, enum_name: "SACRIFICE", icon_key: "skill_sacrifice" },
        ],
    },
    BuffCategory {
        title: "Mage Skills",
        items: &[
            BuffDef { name: "Proteção Arcana", id: sid::ENERGYCOAT, enum_name: "ENERGYCOAT", icon_key: "mg_energycoat" },
            BuffDef { name: "Explosão Protetora", id: sid::SIGHTBLASTER, enum_name: "SIGHTBLASTER", icon_key: "wz_sightblaster" },
            BuffDef { name: "Desejo Arcano", id: sid::AUTOSPELL, enum_name: "AUTOSPELL", icon_key: "sa_autospell" },
            BuffDef { name: "Lanças Duplas", id: sid::DOUBLECASTING, enum_name: "DOUBLECASTING", icon_key: "pf_doublecasting" },
            BuffDef { name: "Presciência", id: sid::MEMORIZE, enum_name: "MEMORIZE", icon_key: "pf_memorize" },
            BuffDef { name: "Amplificação Mística", id: sid::MYST_AMPLIFY, enum_name: "MYST_AMPLIFY", icon_key: "amplify" },
            BuffDef { name: "Sentido Sobrenatural", id: sid::EDDA_SENSE, enum_name: "EDDA_SENSE", icon_key: "skill_estimation" },
            BuffDef { name: "Umbrologia", id: sid::SHADOWLOGY, enum_name: "SHADOWLOGY", icon_key: "skill_shadowlogy" },
        ],
    },
    BuffCategory {
        title: "Merchant Skills",
        items: &[
            BuffDef { name: "Grito de Guerra", id: sid::CRAZY_UPROAR, enum_name: "CRAZY_UPROAR", icon_key: "mc_loud" },
            BuffDef { name: "Força Violenta", id: sid::OVERTHRUST, enum_name: "OVERTHRUST", icon_key: "bs_overthrust" },
            BuffDef { name: "Adrenalina Pura", id: sid::ADRENALINE, enum_name: "ADRENALINE", icon_key: "bs_adrenaline" },
            BuffDef { name: "Adrenalina Concentrada", id: sid::ADRENALINE2, enum_name: "ADRENALINE2", icon_key: "bs_adrenaline2" },
            BuffDef { name: "Força Violentíssima", id: sid::OVERTHRUSTMAX, enum_name: "OVERTHRUSTMAX", icon_key: "ws_overthrustmax" },
            BuffDef { name: "Manejo Perfeito", id: sid::WEAPONPERFECT, enum_name: "WEAPONPERFECT", icon_key: "bs_weaponperfect" },
            BuffDef { name: "Amplificar Poder", id: sid::MAXIMIZE, enum_name: "MAXIMIZE", icon_key: "bs_maximize" },
            BuffDef { name: "Impulso no Carrinho", id: sid::CARTBOOST, enum_name: "CARTBOOST", icon_key: "ws_cartboost" },
            BuffDef { name: "Golpe Estilhaçante", id: sid::MELTDOWN, enum_name: "MELTDOWN", icon_key: "ws_meltdown" },
            BuffDef { name: "Bater em Retirada", id: sid::HOM_AVOID, enum_name: "HOM_AVOID", icon_key: "hom_avoid" },
        ],
    },
    BuffCategory {
        title: "Thief Skills",
        items: &[
            BuffDef { name: "Refletir Veneno", id: sid::POISONREACT, enum_name: "POISONREACT", icon_key: "as_poisonreact" },
            BuffDef { name: "Instinto de Defesa", id: sid::SWORDREJECT, enum_name: "SWORDREJECT", icon_key: "st_rejectsword" },
            BuffDef { name: "Preservar", id: sid::PRESERVE, enum_name: "PRESERVE", icon_key: "st_preserve" },
            BuffDef { name: "Encantar com Veneno Mortal", id: sid::EDP, enum_name: "EDP", icon_key: "asc_edp" },
            BuffDef { name: "Esconderijo", id: sid::HIDING, enum_name: "HIDING", icon_key: "hiding" },
            BuffDef { name: "Furtividade", id: sid::CLOAKING, enum_name: "CLOAKING", icon_key: "cloaking" },
            BuffDef { name: "Espreitar", id: sid::CHASEWALK, enum_name: "CHASEWALK", icon_key: "chase_walk" },
        ],
    },
    BuffCategory {
        title: "Acolyte Skills",
        items: &[
            BuffDef { name: "Glória", id: sid::GLORIA, enum_name: "GLORIA", icon_key: "pr_gloria" },
            BuffDef { name: "Magnificat", id: sid::MAGNIFICAT, enum_name: "MAGNIFICAT", icon_key: "pr_magnificat" },
            BuffDef { name: "Angelus", id: sid::ANGELUS, enum_name: "ANGELUS", icon_key: "al_angelus" },
            BuffDef { name: "Fúria Interior", id: sid::FURY, enum_name: "FURY", icon_key: "fury" },
            BuffDef { name: "Basílica", id: sid::BASILICA, enum_name: "BASILICA", icon_key: "basilica" },
            BuffDef { name: "Corpo Fechado", id: sid::STEELBODY, enum_name: "STEELBODY", icon_key: "steel_body" },
        ],
    },
    BuffCategory {
        title: "Taekwon Skills",
        items: &[
            BuffDef { name: "Brisa Leve (Terra)", id: sid::PROPERTYGROUND, enum_name: "PROPERTYGROUND", icon_key: "tk_mild_earth" },
            BuffDef { name: "Brisa Leve (Fogo)", id: sid::PROPERTYFIRE, enum_name: "PROPERTYFIRE", icon_key: "tk_mild_fire" },
            BuffDef { name: "Brisa Leve (Água)", id: sid::PROPERTYWATER, enum_name: "PROPERTYWATER", icon_key: "tk_mild_water" },
            BuffDef { name: "Brisa Leve (Vento)", id: sid::PROPERTYWIND, enum_name: "PROPERTYWIND", icon_key: "tk_mild_wind" },
            BuffDef { name: "Brisa Leve (Fantasma)", id: sid::PROPERTYTELEKINESIS, enum_name: "PROPERTYTELEKINESIS", icon_key: "tk_mild_ghost" },
            BuffDef { name: "Brisa Leve (Sagrado)", id: sid::ASPERSIO, enum_name: "ASPERSIO", icon_key: "tk_mild_holy" },
            BuffDef { name: "Brisa Leve (Sombrio)", id: sid::PROPERTYDARK, enum_name: "PROPERTYDARK", icon_key: "tk_mild_shadow" },
            BuffDef { name: "Cambalhota", id: sid::DODGE_ON, enum_name: "DODGE_ON", icon_key: "tumbling" },
            BuffDef { name: "Milagre Solar, Lunar e Estelar", id: sid::MIRACLE, enum_name: "MIRACLE", icon_key: "solar_miracle" },
            BuffDef { name: "Calor Solar, Lunar, Estelar", id: sid::WARM, enum_name: "WARM", icon_key: "sun_warm" },
            BuffDef { name: "Proteção Solar", id: sid::SUN_COMFORT, enum_name: "SUN_COMFORT", icon_key: "sun_comfort" },
            BuffDef { name: "Proteção Lunar", id: sid::MOON_COMFORT, enum_name: "MOON_COMFORT", icon_key: "moon_comfort" },
            BuffDef { name: "Proteção Estelar", id: sid::STAR_COMFORT, enum_name: "STAR_COMFORT", icon_key: "star_comfort" },
            BuffDef { name: "União Solar, Lunar e Estelar", id: sid::FUSION, enum_name: "FUSION", icon_key: "fusion" },
            BuffDef { name: "Corrida", id: sid::RUN, enum_name: "RUN", icon_key: "run" },
        ],
    },
    BuffCategory {
        title: "Ninja Skills",
        items: &[
            BuffDef { name: "Troca de Pele", id: sid::PEEL_CHANGE, enum_name: "PEEL_CHANGE", icon_key: "nj_utsusemi" },
            BuffDef { name: "Aura Ninja", id: sid::AURA_NINJA, enum_name: "AURA_NINJA", icon_key: "nj_nen" },
        ],
    },
    BuffCategory {
        title: "Gunslinger Skills",
        items: &[
            BuffDef { name: "Ataque Gatling", id: sid::GATLINGFEVER, enum_name: "GATLINGFEVER", icon_key: "gatling_fever" },
            BuffDef { name: "Resistência Final", id: sid::MADNESSCANCEL, enum_name: "MADNESSCANCEL", icon_key: "madnesscancel" },
            BuffDef { name: "Pânico do Justiceiro", id: sid::ADJUSTMENT, enum_name: "ADJUSTMENT", icon_key: "adjustment" },
            BuffDef { name: "Aumentar Precisão", id: sid::ACCURACY, enum_name: "ACCURACY", icon_key: "increase_accuracy" },
            BuffDef { name: "Bala Mágica", id: sid::MAGICAL_BULLET, enum_name: "MAGICAL_BULLET", icon_key: "magical_bullet" },
        ],
    },
];

pub const STUFF_CATEGORIES: &[BuffCategory] = &[
    BuffCategory {
        title: "Poções",
        items: &[
            BuffDef { name: "Bala de Guaraná | Poção da Concentração", id: sid::CONCENTRATION_POTION, enum_name: "CONCENTRATION_POTION", icon_key: "concentration_guarana" },
            BuffDef { name: "Poção do Despertar", id: sid::AWAKENING_POTION, enum_name: "AWAKENING_POTION", icon_key: "awakening_potion" },
            BuffDef { name: "Poção da Fúria Selvagem", id: sid::BERSERK_POTION, enum_name: "BERSERK_POTION", icon_key: "berserk_potion" },
            BuffDef { name: "Poção de Regeneração", id: sid::REGENERATION_POTION, enum_name: "REGENERATION_POTION", icon_key: "regeneration" },
            BuffDef { name: "Poção Grande de HP", id: sid::HP_INCREASE_POTION_LARGE, enum_name: "HP_INCREASE_POTION_LARGE", icon_key: "ghp" },
            BuffDef { name: "Poção Grande de SP", id: sid::SP_INCREASE_POTION_LARGE, enum_name: "SP_INCREASE_POTION_LARGE", icon_key: "gsp" },
            BuffDef { name: "Ativador de Erva Vermelha", id: sid::RED_HERB_ACTIVATOR, enum_name: "RED_HERB_ACTIVATOR", icon_key: "red_herb_activator" },
            BuffDef { name: "Ativador de Erva Azul", id: sid::BLUE_HERB_ACTIVATOR, enum_name: "BLUE_HERB_ACTIVATOR", icon_key: "blue_herb_activator" },
            BuffDef { name: "Poção X Dourada", id: sid::REF_T_POTION, enum_name: "REF_T_POTION", icon_key: "Golden_X" },
            BuffDef { name: "Poção de Mega Resistência", id: sid::TARGET_BLOOD, enum_name: "TARGET_BLOOD", icon_key: "mega_resist_potion" },
            BuffDef { name: "Poção do Furor Físico", id: sid::FULL_SWINGK, enum_name: "FULL_SWINGK", icon_key: "swing_k" },
            BuffDef { name: "Poção do Furor Mágico", id: sid::MANA_PLUS, enum_name: "MANA_PLUS", icon_key: "mana_plus" },
            BuffDef { name: "Suco de Gato", id: sid::SPELLBREAKER, enum_name: "SPELLBREAKER", icon_key: "spellbreaker" },
            BuffDef { name: "Poção Mental", id: sid::MENTAL_POTION, enum_name: "MENTAL_POTION", icon_key: "edda_mental_potion" },
            BuffDef { name: "Poção Vitata 500", id: sid::VITATA_POTION, enum_name: "VITATA_POTION", icon_key: "vitata_potion" },
            BuffDef { name: "Elixir Rubro", id: sid::RED_BOOSTER, enum_name: "RED_BOOSTER", icon_key: "red_booster_potion" },
            BuffDef { name: "Essência das Trevas", id: sid::EDDA_SHADOW_SPELL, enum_name: "EDDA_SHADOW_SPELL", icon_key: "edda_shadow_spell" },
            BuffDef { name: "X Prateado", id: sid::EDDA_SILVER_X, enum_name: "EDDA_SILVER_X", icon_key: "edda_silver_x" },
        ],
    },
    BuffCategory {
        title: "Elementais",
        items: &[
            BuffDef { name: "Conversor Elemental Fogo", id: sid::PROPERTYFIRE, enum_name: "PROPERTYFIRE", icon_key: "ele_fire_converter" },
            BuffDef { name: "Conversor Elemental Vento", id: sid::PROPERTYWIND, enum_name: "PROPERTYWIND", icon_key: "ele_wind_converter" },
            BuffDef { name: "Conversor Elemental Terra", id: sid::PROPERTYGROUND, enum_name: "PROPERTYGROUND", icon_key: "ele_earth_converter" },
            BuffDef { name: "Conversor Elemental Água", id: sid::PROPERTYWATER, enum_name: "PROPERTYWATER", icon_key: "ele_water_converter" },
            BuffDef { name: "Pergaminho de Aspersio", id: sid::ASPERSIO, enum_name: "ASPERSIO", icon_key: "ele_holy_converter" },
            BuffDef { name: "Conversor Elemental Fantasma", id: sid::PROPERTYTELEKINESIS, enum_name: "PROPERTYTELEKINESIS", icon_key: "ele_ghost_converter" },
            BuffDef { name: "Água Amaldiçoada", id: sid::PROPERTYDARK, enum_name: "PROPERTYDARK", icon_key: "cursed_water" },
            BuffDef { name: "Poção Anti-Fogo", id: sid::RESIST_PROPERTY_FIRE, enum_name: "RESIST_PROPERTY_FIRE", icon_key: "fireproof" },
            BuffDef { name: "Poção Anti-Água", id: sid::RESIST_PROPERTY_WATER, enum_name: "RESIST_PROPERTY_WATER", icon_key: "coldproof" },
            BuffDef { name: "Poção Anti-Vento", id: sid::RESIST_PROPERTY_WIND, enum_name: "RESIST_PROPERTY_WIND", icon_key: "thunderproof" },
            BuffDef { name: "Poção Anti-Terra", id: sid::RESIST_PROPERTY_GROUND, enum_name: "RESIST_PROPERTY_GROUND", icon_key: "earhproof" },
        ],
    },
    BuffCategory {
        title: "Caixas / Velocidade / Status",
        items: &[
            BuffDef { name: "Caixa da Sonolência", id: sid::DROWSINESS_BOX, enum_name: "DROWSINESS_BOX", icon_key: "drowsiness" },
            BuffDef { name: "Caixa do Ressentimento", id: sid::RESENTMENT_BOX, enum_name: "RESENTMENT_BOX", icon_key: "resentment" },
            BuffDef { name: "Caixa da Luz do Sol", id: sid::SUNLIGHT_BOX, enum_name: "SUNLIGHT_BOX", icon_key: "sunbox" },
            BuffDef { name: "Caixa da Escuridão", id: sid::CONCENTRATION, enum_name: "CONCENTRATION", icon_key: "gloom" },
            BuffDef { name: "Caixa do Trovão", id: sid::BOX_OF_THUNDER, enum_name: "BOX_OF_THUNDER", icon_key: "speed" },
            BuffDef { name: "Poção de Guyak | Poção do Vento", id: sid::SPEED_POT, enum_name: "SPEED_POT", icon_key: "speedpotion" },
            BuffDef { name: "Analgésico", id: sid::ENDURE, enum_name: "ENDURE", icon_key: "anodyne" },
            BuffDef { name: "Aloe Vera", id: sid::PROVOKE, enum_name: "PROVOKE", icon_key: "aloevera" },
            BuffDef { name: "Abrasivo", id: sid::CRITICALPERCENT, enum_name: "CRITICALPERCENT", icon_key: "abrasive" },
            BuffDef { name: "Pílula de Combate", id: sid::COMBAT_PILL, enum_name: "COMBAT_PILL", icon_key: "combat_pill" },
            BuffDef { name: "Suco Celular Enriquecido", id: sid::ENRICH_CELERMINE_JUICE, enum_name: "ENRICH_CELERMINE_JUICE", icon_key: "celermine" },
            BuffDef { name: "Garrafa de Veneno", id: sid::ASPDPOTIONINFINITY, enum_name: "ASPDPOTIONINFINITY", icon_key: "poison" },
        ],
    },
    BuffCategory {
        title: "Comidas",
        items: &[
            BuffDef { name: "STR Food", id: sid::FOOD_STR, enum_name: "FOOD_STR", icon_key: "strfood" },
            BuffDef { name: "AGI Food", id: sid::FOOD_AGI, enum_name: "FOOD_AGI", icon_key: "agi_food" },
            BuffDef { name: "VIT Food", id: sid::FOOD_VIT, enum_name: "FOOD_VIT", icon_key: "vit_food" },
            BuffDef { name: "INT Food", id: sid::FOOD_INT, enum_name: "FOOD_INT", icon_key: "int_food" },
            BuffDef { name: "DEX Food", id: sid::FOOD_DEX, enum_name: "FOOD_DEX", icon_key: "dex_food" },
            BuffDef { name: "LUK Food", id: sid::FOOD_LUK, enum_name: "FOOD_LUK", icon_key: "luk_food" },
            BuffDef { name: "Bolinho Divino", id: sid::ALMIGHTY, enum_name: "ALMIGHTY", icon_key: "almighty" },
            BuffDef { name: "Acarajé", id: sid::ACARAJE, enum_name: "ACARAJE", icon_key: "acaraje" },
            BuffDef { name: "Cálice da Ilusão", id: sid::GLASS_OF_ILLUSION, enum_name: "GLASS_OF_ILLUSION", icon_key: "Glass_Of_Illusion" },
            BuffDef { name: "Palitos de Laranja", id: sid::FOOD_STR_CASH, enum_name: "FOOD_STR_CASH", icon_key: "STR_Biscuit" },
            BuffDef { name: "Palitos de Baunilha", id: sid::FOOD_AGI_CASH, enum_name: "FOOD_AGI_CASH", icon_key: "AGI_Biscuit" },
            BuffDef { name: "Palitos de Chocolate", id: sid::FOOD_VIT_CASH, enum_name: "FOOD_VIT_CASH", icon_key: "VIT_Biscuit" },
            BuffDef { name: "Palitos de Cassis", id: sid::FOOD_INT_CASH, enum_name: "FOOD_INT_CASH", icon_key: "INT_Biscuit" },
            BuffDef { name: "Palitos de Limão", id: sid::FOOD_DEX_CASH, enum_name: "FOOD_DEX_CASH", icon_key: "DEX_Biscuit" },
            BuffDef { name: "Palitos de Morango", id: sid::FOOD_LUK_CASH, enum_name: "FOOD_LUK_CASH", icon_key: "LUK_Biscuit" },
        ],
    },
    BuffCategory {
        title: "Pergaminhos",
        items: &[
            BuffDef { name: "Increase Agility Scroll", id: sid::INC_AGI, enum_name: "INC_AGI", icon_key: "al_incagi1" },
            BuffDef { name: "Bless Scroll", id: sid::BLESSING, enum_name: "BLESSING", icon_key: "al_blessing1" },
            BuffDef { name: "Incenso Queimado", id: sid::SPIRIT, enum_name: "SPIRIT", icon_key: "burnt_incense" },
            BuffDef { name: "Assumptio", id: sid::ASSUMPTIO, enum_name: "ASSUMPTIO", icon_key: "assumptio" },
            BuffDef { name: "Pergaminho de Esquiva Apurada", id: sid::FLEE_SCROLL, enum_name: "FLEE_SCROLL", icon_key: "flee_scroll" },
            BuffDef { name: "Pergaminho de Precisão Apurada", id: sid::ACCURACY_SCROLL, enum_name: "ACCURACY_SCROLL", icon_key: "accuracy_Scroll" },
            BuffDef { name: "Pergaminho de Magnificat", id: sid::MAGNIFICAT, enum_name: "MAGNIFICAT", icon_key: "pr_magnificat" },
        ],
    },
    BuffCategory {
        title: "ETC",
        items: &[
            BuffDef { name: "Cat Can", id: sid::OVERLAPEXPUP, enum_name: "OVERLAPEXPUP", icon_key: "cat_can" },
            BuffDef { name: "Goma de Mascar", id: sid::CASH_RECEIVEITEM, enum_name: "CASH_RECEIVEITEM", icon_key: "he_bubble_gum" },
            BuffDef { name: "Manual de Combate", id: sid::CASH_PLUSEXP, enum_name: "CASH_PLUSEXP", icon_key: "base_combat" },
            BuffDef { name: "Manual de Combate de classe", id: sid::CASH_PLUSECLASSXP, enum_name: "CASH_PLUSECLASSXP", icon_key: "class_combat" },
            BuffDef { name: "Pergaminho de Ghostring", id: sid::GHOSTRING, enum_name: "GHOSTRING", icon_key: "perg_ghostring" },
            BuffDef { name: "Pergaminho de Tao Gunka", id: sid::TAO_GUNKA, enum_name: "TAO_GUNKA", icon_key: "perg_taogunka" },
            BuffDef { name: "Pergaminho de Senhor dos Orcs", id: sid::SR_ORCS, enum_name: "SR_ORCS", icon_key: "perg_senhororc" },
            BuffDef { name: "Pergaminho de Orc Herói", id: sid::ORC_HEROI, enum_name: "ORC_HEROI", icon_key: "perg_orcheroi" },
            BuffDef { name: "Pergaminho de Abelha Rainha", id: sid::ABELHA, enum_name: "ABELHA", icon_key: "perg_abelha" },
            BuffDef { name: "Repelente de Scaraba", id: sid::EDDA_SCARABA_REPEL, enum_name: "EDDA_SCARABA_REPEL", icon_key: "edda_scaraba_repel" },
        ],
    },
];

pub const DEBUFF_LIST: &[BuffDef] = &[
    BuffDef { name: "Ferimento Crítico", id: sid::CRITICALWOUND, enum_name: "CRITICALWOUND", icon_key: "critical_wound" },
    BuffDef { name: "Maldição", id: sid::CURSE, enum_name: "CURSE", icon_key: "curse" },
    BuffDef { name: "Sangramento", id: sid::BLEEDING, enum_name: "BLEEDING", icon_key: "bleeding" },
    BuffDef { name: "Silêncio", id: sid::SILENCE, enum_name: "SILENCE", icon_key: "silence" },
    BuffDef { name: "Diminuir Agilidade", id: sid::DECREASE_AGI, enum_name: "DECREASE_AGI", icon_key: "decrease_agi" },
    BuffDef { name: "Caos / Confusão", id: sid::CONFUSION, enum_name: "CONFUSION", icon_key: "chaos" },
    BuffDef { name: "Atordoamento", id: sid::STUN, enum_name: "STUN", icon_key: "stun" },
    BuffDef { name: "Envenenamento", id: sid::POISON, enum_name: "POISON", icon_key: "poison_status" },
    BuffDef { name: "Sentar", id: sid::SIT, enum_name: "SIT", icon_key: "sit" },
    BuffDef { name: "Conjuração Lenta", id: sid::SLOW_CAST, enum_name: "SLOW_CAST", icon_key: "slow_cast" },
    BuffDef { name: "Petrificação", id: sid::STONECURSE, enum_name: "STONECURSE", icon_key: "stone_curse" },
    BuffDef { name: "Congelamento", id: sid::FROZEN, enum_name: "FROZEN", icon_key: "frozen" },
    BuffDef { name: "Sono", id: sid::SLEEP, enum_name: "SLEEP", icon_key: "sleep" },
    BuffDef { name: "Cegueira", id: sid::BLIND, enum_name: "BLIND", icon_key: "blind" },
];

pub const SPIRIT_BUFF: BuffDef = BuffDef {
    name: "Incenso Queimado",
    id: sid::SPIRIT,
    enum_name: "SPIRIT",
    icon_key: "burnt_incense",
};

/// All skills selectable in AutoSwitch (all 9 skill categories + Incenso Queimado), sorted alphabetically.
pub fn autoswitch_candidates() -> Vec<BuffDef> {
    let mut all = Vec::with_capacity(80);
    all.push(SPIRIT_BUFF);
    for cat in SKILL_CATEGORIES {
        all.extend_from_slice(cat.items);
    }
    all.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    all
}

pub fn find_skill_by_id(id: u32) -> Option<BuffDef> {
    if id == sid::SPIRIT {
        return Some(SPIRIT_BUFF);
    }
    for cat in SKILL_CATEGORIES {
        if let Some(b) = cat.items.iter().find(|b| b.id == id) {
            return Some(*b);
        }
    }
    None
}

pub fn find_any_buff_by_id(id: u32) -> Option<BuffDef> {
    if let Some(b) = find_skill_by_id(id) {
        return Some(b);
    }
    for cat in STUFF_CATEGORIES {
        if let Some(b) = cat.items.iter().find(|b| b.id == id) {
            return Some(*b);
        }
    }
    DEBUFF_LIST.iter().find(|b| b.id == id).copied()
}

pub fn skill_display_name(id: u32) -> String {
    find_any_buff_by_id(id)
        .map(|b| b.name.to_string())
        .unwrap_or_else(|| format!("Status #{}", id))
}

/// Converts a C# `EffectStatusIDs` JSON key (enum name OR integer string) into a `u32` ID.
pub fn parse_status_id_str(s: &str) -> Option<u32> {
    if let Ok(n) = s.trim().parse::<u32>() {
        return Some(n);
    }
    for cat in SKILL_CATEGORIES {
        for b in cat.items {
            if b.enum_name.eq_ignore_ascii_case(s) {
                return Some(b.id);
            }
        }
    }
    for cat in STUFF_CATEGORIES {
        for b in cat.items {
            if b.enum_name.eq_ignore_ascii_case(s) {
                return Some(b.id);
            }
        }
    }
    for b in DEBUFF_LIST {
        if b.enum_name.eq_ignore_ascii_case(s) {
            return Some(b.id);
        }
    }
    // Engine/StatusRecovery/Migration-only enum names
    match s.to_ascii_uppercase().as_str() {
        "HALLUCINATION" => Some(sid::HALLUCINATION),
        "FREEZING" => Some(sid::FREEZING),
        "MANDRAGORA" => Some(sid::MANDRAGORA),
        "BURNING" => Some(sid::BURNING),
        "DEEP_SLEEP" => Some(sid::DEEP_SLEEP),
        "AURABLADE" => Some(sid::AURABLADE),
        "LKCONCENTRATION" => Some(sid::LKCONCENTRATION),
        "MAGNUM" => Some(sid::MAGNUM),
        "FULL_PROTECTION" => Some(sid::FULL_PROTECTION),
        "PROTECTARMOR" => Some(sid::PROTECTARMOR),
        "STR_BISCUIT_STICK" => Some(sid::STR_BISCUIT_STICK),
        "VIT_BISCUIT_STICK" => Some(sid::VIT_BISCUIT_STICK),
        "AGI_BISCUIT_STICK" => Some(sid::AGI_BISCUIT_STICK),
        "INT_BISCUIT_STICK" => Some(sid::INT_BISCUIT_STICK),
        "DEX_BISCUIT_STICK" => Some(sid::DEX_BISCUIT_STICK),
        "LUK_BISCUIT_STICK" => Some(sid::LUK_BISCUIT_STICK),
        "ENERGY_DRINK_RESERCH" => Some(sid::SP_INCREASE_POTION_LARGE),
        "RWC_2011_SCROLL" => Some(sid::RED_BOOSTER),
        "ANGELING" => Some(sid::GHOSTRING),
        "SG_WARM" => Some(sid::SG_WARM),
        "MOON_WARM" => Some(sid::MOON_WARM),
        "STAR_WARM" => Some(sid::STAR_WARM),
        "ANTI_BOT" => Some(sid::ANTI_BOT),
        "RIDDING" => Some(sid::RIDDING),
        "QUAGMIRE" => Some(sid::QUAGMIRE),
        "COMPETITIVA" => Some(sid::COMPETITIVA),
        _ => None,
    }
}

/// Converts a `u32` status ID back to the canonical C# `EffectStatusIDs` enum name
/// so `Profile/*.json` stays 100% readable by the C# version too!
pub fn status_id_to_enum_name(id: u32) -> String {
    match id {
        sid::HALLUCINATION => "HALLUCINATION".to_string(),
        sid::FREEZING => "FREEZING".to_string(),
        sid::MANDRAGORA => "MANDRAGORA".to_string(),
        sid::BURNING => "BURNING".to_string(),
        sid::DEEP_SLEEP => "DEEP_SLEEP".to_string(),
        _ => find_any_buff_by_id(id)
            .map(|b| b.enum_name.to_string())
            .unwrap_or_else(|| id.to_string()),
    }
}
