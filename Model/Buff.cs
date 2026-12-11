using System;
using System.Collections.Generic;
using System.Drawing;
using _4RTools.Utils;

namespace _4RTools.Model
{
    internal class Buff
    {
        public String name { get; set; }
        public EffectStatusIDs effectStatusID { get; set; }
        public Bitmap icon { get; set; }

        public Buff(string name, EffectStatusIDs effectStatus, Bitmap icon)
        {
            this.name = name;
            this.effectStatusID = effectStatus;
            this.icon = icon;
        }

        //--------------------- SKILLS ------------------------------

        //Archer Skills
        public static List<Buff> GetArcherSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Concentração", EffectStatusIDs.CONCENTRATION, Resources._4RTools.Icons.ac_concentration),
                new Buff("Caminho do Vento", EffectStatusIDs.WINDWALK, Resources._4RTools.Icons.sn_windwalk),
                new Buff("Visão Real", EffectStatusIDs.TRUESIGHT, Resources._4RTools.Icons.sn_sight),
                new Buff("Poema de Bragi", EffectStatusIDs.POEMBRAGI, Resources._4RTools.Icons.poem_of_bragi),
                new Buff("Anel dos Nibelungos", EffectStatusIDs.RINGNIBELUNGEN, Resources._4RTools.Icons.ring_nibelungen),
                new Buff("Rufar dos Tambores", EffectStatusIDs.DRUMBATTLEFIELD, Resources._4RTools.Icons.drumbattlefield),
                new Buff("Crepúsculo Sangrento", EffectStatusIDs.ASSASSIN_CROSS, Resources._4RTools.Icons.assassin_cross),
                new Buff("Maçãs de Idun", EffectStatusIDs.APPLEIDUN, Resources._4RTools.Icons.apple_idum),
                new Buff("Assovio", EffectStatusIDs.WHISTLE, Resources._4RTools.Icons.skill_whistle),
                new Buff("Beijo da Sorte", EffectStatusIDs.FORTUNEKISS, Resources._4RTools.Icons.skill_fortunekiss),
                new Buff("Dança Cigana", EffectStatusIDs.SERVICEFORYOU, Resources._4RTools.Icons.skill_serviceforyou),
            };

            return skills;
        }

        //Swordsman Skills
        public static List<Buff> GetSwordmanSkill()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Vigor", EffectStatusIDs.ENDURE, Resources._4RTools.Icons.sm_endure),
                new Buff("Instinto de Sobrevivência", EffectStatusIDs.AUTOBERSERK, Resources._4RTools.Icons.sm_autoberserk),
                new Buff("Bloqueio", EffectStatusIDs.AUTOGUARD, Resources._4RTools.Icons.cr_autoguard),
                new Buff("Escudo Refletor", EffectStatusIDs.REFLECTSHIELD, Resources._4RTools.Icons.cr_reflectshield),
                new Buff("Rapidez com Lança", EffectStatusIDs.SPEARQUICKEN, Resources._4RTools.Icons.cr_spearquicken),
                new Buff("Aura Sagrada", EffectStatusIDs.DEFENDER, Resources._4RTools.Icons.cr_defender),
                new Buff("Dedicação", EffectStatusIDs.EFST_EXEEDBREAK, Resources._4RTools.Icons.skill_dedicacao),
                new Buff("Frenesi", EffectStatusIDs.BERSERK, Resources._4RTools.Icons.lk_berserk),
                new Buff("Rapidez com Duas Mãos", EffectStatusIDs.TWOHANDQUICKEN, Resources._4RTools.Icons.mer_quicken),
                new Buff("Aparar Golpe", EffectStatusIDs.PARRYING, Resources._4RTools.Icons.ms_parrying),
                new Buff("Lâmina de Aura", EffectStatusIDs.ENCHANT_BLADE, Resources._4RTools.Icons.skill_aurablade),
                new Buff("Submissão", EffectStatusIDs.CR_SHRINK, Resources._4RTools.Icons.cr_shrink),
                new Buff("Impacto Explosivo", EffectStatusIDs.EDDA_MAGNUM_ATK, Resources._4RTools.Icons.skill_magnum),
                new Buff("Rapidez com Uma Mão", EffectStatusIDs.ONEHANDQUICKEN, Resources._4RTools.Icons.onehand),
                new Buff("Sacrifício do Mártir", EffectStatusIDs.SACRIFICE, Resources._4RTools.Icons.skill_sacrifice),
            };

            return skills;
        }

        //Mage Skills
        public static List<Buff> GetMageSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Proteção Arcana", EffectStatusIDs.ENERGYCOAT, Resources._4RTools.Icons.mg_energycoat),
                new Buff("Explosão Protetora", EffectStatusIDs.SIGHTBLASTER, Resources._4RTools.Icons.wz_sightblaster),
                new Buff("Desejo Arcano", EffectStatusIDs.AUTOSPELL, Resources._4RTools.Icons.sa_autospell),
                new Buff("Lanças Duplas", EffectStatusIDs.DOUBLECASTING, Resources._4RTools.Icons.pf_doublecasting),
                new Buff("Presciência", EffectStatusIDs.MEMORIZE, Resources._4RTools.Icons.pf_memorize),
                new Buff("Amplificação Mística", EffectStatusIDs.MYST_AMPLIFY, Resources._4RTools.Icons.amplify),
                new Buff("Sentido Sobrenatural", EffectStatusIDs.EDDA_SENSE, Resources._4RTools.Icons.skill_estimation),
                new Buff("Umbrologia", EffectStatusIDs.SHADOWLOGY, Resources._4RTools.Icons.skill_shadowlogy),
            };

            return skills;
        }

        //Merchant Skills
        public static List<Buff> GetMerchantSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Grito de Guerra", EffectStatusIDs.CRAZY_UPROAR, Resources._4RTools.Icons.mc_loud),
                new Buff("Força Violenta", EffectStatusIDs.OVERTHRUST, Resources._4RTools.Icons.bs_overthrust),
                new Buff("Adrenalina Pura", EffectStatusIDs.ADRENALINE, Resources._4RTools.Icons.bs_adrenaline),
                new Buff("Adrenalina Concentrada", EffectStatusIDs.ADRENALINE2, Resources._4RTools.Icons.bs_adrenaline2),
                new Buff("Força Violentíssima", EffectStatusIDs.OVERTHRUSTMAX, Resources._4RTools.Icons.ws_overthrustmax),
                new Buff("Manejo Perfeito", EffectStatusIDs.WEAPONPERFECT, Resources._4RTools.Icons.bs_weaponperfect),
                new Buff("Amplificar Poder", EffectStatusIDs.MAXIMIZE, Resources._4RTools.Icons.bs_maximize),
                new Buff("Impulso no Carrinho", EffectStatusIDs.CARTBOOST, Resources._4RTools.Icons.ws_cartboost),
                new Buff("Golpe Estilhaçante", EffectStatusIDs.MELTDOWN, Resources._4RTools.Icons.ws_meltdown),
                new Buff("Bater em Retirada", EffectStatusIDs.HOM_AVOID, Resources._4RTools.Icons.hom_avoid),
            };

            return skills;
        }

        //Thief Skills
        public static List<Buff> GetThiefSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Refletir Veneno", EffectStatusIDs.POISONREACT, Resources._4RTools.Icons.as_poisonreact),
                new Buff("Instinto de Defesa", EffectStatusIDs.SWORDREJECT, Resources._4RTools.Icons.st_rejectsword),
                new Buff("Preservar", EffectStatusIDs.PRESERVE, Resources._4RTools.Icons.st_preserve),
                new Buff("Encantar com Veneno Mortal", EffectStatusIDs.EDP, Resources._4RTools.Icons.asc_edp),
                new Buff("Esconderijo", EffectStatusIDs.HIDING, Resources._4RTools.Icons.hiding),
                new Buff("Furtividade", EffectStatusIDs.CLOAKING, Resources._4RTools.Icons.cloaking),
                new Buff("Espreitar", EffectStatusIDs.CHASEWALK, Resources._4RTools.Icons.chase_walk),

            };

            return skills;
        }

        //Acolyte Skills
        public static List<Buff> GetAcolyteSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Glória", EffectStatusIDs.GLORIA, Resources._4RTools.Icons.pr_gloria),
                new Buff("Magnificat", EffectStatusIDs.MAGNIFICAT, Resources._4RTools.Icons.pr_magnificat),
                new Buff("Angelus", EffectStatusIDs.ANGELUS, Resources._4RTools.Icons.al_angelus),
                new Buff("Fúria Interior", EffectStatusIDs.FURY, Resources._4RTools.Icons.fury),
                new Buff("Basílica", EffectStatusIDs.BASILICA, Resources._4RTools.Icons.basilica),
                new Buff("Corpo Fechado", EffectStatusIDs.STEELBODY, Resources._4RTools.Icons.steel_body),
            };

            return skills;
        }

        //Ninja Skills
        public static List<Buff> GetNinjaSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Troca de Pele", EffectStatusIDs.PEEL_CHANGE, Resources._4RTools.Icons.nj_utsusemi),
                new Buff("Aura Ninja", EffectStatusIDs.AURA_NINJA, Resources._4RTools.Icons.nj_nen),
            };

            return skills;
        }

        //Taekwon Skills
        public static List<Buff> GetTaekwonSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Brisa Leve (Terra)", EffectStatusIDs.PROPERTYGROUND, Resources._4RTools.Icons.tk_mild_earth),
                new Buff("Brisa Leve (Fogo)", EffectStatusIDs.PROPERTYFIRE, Resources._4RTools.Icons.tk_mild_fire),
                new Buff("Brisa Leve (Água)", EffectStatusIDs.PROPERTYWATER, Resources._4RTools.Icons.tk_mild_water),
                new Buff("Brisa Leve (Vento)", EffectStatusIDs.PROPERTYWIND, Resources._4RTools.Icons.tk_mild_wind),
                new Buff("Brisa Leve (Fantasma)", EffectStatusIDs.PROPERTYTELEKINESIS, Resources._4RTools.Icons.tk_mild_ghost),
                new Buff("Brisa Leve (Sagrado)", EffectStatusIDs.ASPERSIO, Resources._4RTools.Icons.tk_mild_holy),
                new Buff("Brisa Leve (Sombrio)", EffectStatusIDs.PROPERTYDARK, Resources._4RTools.Icons.tk_mild_shadow),
                new Buff("Cambalhota", EffectStatusIDs.DODGE_ON, Resources._4RTools.Icons.tumbling),
                new Buff("Milagre Solar, Lunar e Estelar", EffectStatusIDs.MIRACLE, Resources._4RTools.Icons.solar_miracle),
                new Buff("Calor Solar, Lunar, Estelar", EffectStatusIDs.WARM, Resources._4RTools.Icons.sun_warm),
                new Buff("Proteção Solar", EffectStatusIDs.SUN_COMFORT, Resources._4RTools.Icons.sun_comfort),
                new Buff("Proteção Lunar", EffectStatusIDs.MOON_COMFORT, Resources._4RTools.Icons.moon_comfort),
                new Buff("Proteção Estelar", EffectStatusIDs.STAR_COMFORT, Resources._4RTools.Icons.star_comfort),
                new Buff("União Solar, Lunar e Estelar", EffectStatusIDs.FUSION, Resources._4RTools.Icons.fusion),
                new Buff("Corrida", EffectStatusIDs.RUN, Resources._4RTools.Icons.run),

            };

            return skills;
        }


        public static List<Buff> GetGunsSkills()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Ataque Gatling", EffectStatusIDs.GATLINGFEVER, Resources._4RTools.Icons.gatling_fever),
                new Buff("Resistência Final", EffectStatusIDs.MADNESSCANCEL, Resources._4RTools.Icons.madnesscancel),
                new Buff("Pânico do Justiceiro", EffectStatusIDs.ADJUSTMENT, Resources._4RTools.Icons.adjustment),
                new Buff("Aumentar Precisão", EffectStatusIDs.ACCURACY, Resources._4RTools.Icons.increase_accuracy),
                new Buff("Bala Mágica", EffectStatusIDs.MAGICAL_BULLET, Resources._4RTools.Icons.magical_bullet),
            };

            return skills;
        }


        //--------------------- STUFFS ------------------------------
        //--------------------- Potions ------------------------------
        public static List<Buff> GetPotionsBuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Bala de Guaraná | Poção da Concentração", EffectStatusIDs.CONCENTRATION_POTION, Resources._4RTools.Icons.concentration_guarana),
                new Buff("Poção do Despertar", EffectStatusIDs.AWAKENING_POTION, Resources._4RTools.Icons.awakening_potion),
                new Buff("Poção da Fúria Selvagem", EffectStatusIDs.BERSERK_POTION, Resources._4RTools.Icons.berserk_potion),
                new Buff("Poção de Regeneração", EffectStatusIDs.REGENERATION_POTION, Resources._4RTools.Icons.regeneration),
                new Buff("Poção Grande de HP", EffectStatusIDs.HP_INCREASE_POTION_LARGE, Resources._4RTools.Icons.ghp),
                new Buff("Poção Grande de SP", EffectStatusIDs.SP_INCREASE_POTION_LARGE, Resources._4RTools.Icons.gsp),
                new Buff("Ativador de Erva Vermelha", EffectStatusIDs.RED_HERB_ACTIVATOR, Resources._4RTools.Icons.red_herb_activator),
                new Buff("Ativador de Erva Azul", EffectStatusIDs.BLUE_HERB_ACTIVATOR, Resources._4RTools.Icons.blue_herb_activator),
                new Buff("Poção X Dourada", EffectStatusIDs.REF_T_POTION, Resources._4RTools.Icons.Golden_X),
                new Buff("Poção de Mega Resistência", EffectStatusIDs.TARGET_BLOOD, Resources._4RTools.Icons.mega_resist_potion),
                new Buff("Poção do Furor Físico", EffectStatusIDs.FULL_SWINGK, Resources._4RTools.Icons.swing_k),
                new Buff("Poção do Furor Mágico", EffectStatusIDs.MANA_PLUS, Resources._4RTools.Icons.mana_plus),
                new Buff("Suco de Gato", EffectStatusIDs.SPELLBREAKER, Resources._4RTools.Icons.spellbreaker),
                new Buff("Poção Mental", EffectStatusIDs.MENTAL_POTION, Resources._4RTools.Icons.edda_mental_potion),
                new Buff("Poção Vitata 500", EffectStatusIDs.VITATA_POTION, Resources._4RTools.Icons.vitata_potion),
                new Buff("Elixir Rubro", EffectStatusIDs.RED_BOOSTER, Resources._4RTools.Icons.red_booster_potion),
                new Buff("Essência das Trevas", EffectStatusIDs.EDDA_SHADOW_SPELL, Resources._4RTools.Icons.edda_shadow_spell),
                new Buff("X Prateado", EffectStatusIDs.EDDA_SILVER_X, Resources._4RTools.Icons.edda_silver_x),
            };

            return skills;
        }

        public static List<Buff> GetElementalsBuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Conversor Elemental Fogo", EffectStatusIDs.PROPERTYFIRE, Resources._4RTools.Icons.ele_fire_converter),
                new Buff("Conversor Elemental Vento", EffectStatusIDs.PROPERTYWIND, Resources._4RTools.Icons.ele_wind_converter),
                new Buff("Conversor Elemental Terra", EffectStatusIDs.PROPERTYGROUND, Resources._4RTools.Icons.ele_earth_converter),
                new Buff("Conversor Elemental Água", EffectStatusIDs.PROPERTYWATER, Resources._4RTools.Icons.ele_water_converter),
                new Buff("Pergaminho de Aspersio", EffectStatusIDs.ASPERSIO, Resources._4RTools.Icons.ele_holy_converter),
                new Buff("Conversor Elemental Fantasma", EffectStatusIDs.PROPERTYTELEKINESIS, Resources._4RTools.Icons.ele_ghost_converter),
                new Buff("Água Amaldiçoada", EffectStatusIDs.PROPERTYDARK, Resources._4RTools.Icons.cursed_water),
                new Buff("Poção Anti-Fogo", EffectStatusIDs.RESIST_PROPERTY_FIRE, Resources._4RTools.Icons.fireproof),
                new Buff("Poção Anti-Água", EffectStatusIDs.RESIST_PROPERTY_WATER, Resources._4RTools.Icons.coldproof),
                new Buff("Poção Anti-Vento", EffectStatusIDs.RESIST_PROPERTY_WIND, Resources._4RTools.Icons.thunderproof),
                new Buff("Poção Anti-Terra", EffectStatusIDs.RESIST_PROPERTY_GROUND, Resources._4RTools.Icons.earhproof)
            };

            return skills;
        }

        public static List<Buff> GetFoodBuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("STR Food", EffectStatusIDs.FOOD_STR, Resources._4RTools.Icons.strfood),
                new Buff("AGI Food", EffectStatusIDs.FOOD_AGI, Resources._4RTools.Icons.agi_food),
                new Buff("VIT Food", EffectStatusIDs.FOOD_VIT, Resources._4RTools.Icons.vit_food),
                new Buff("INT Food", EffectStatusIDs.FOOD_INT, Resources._4RTools.Icons.int_food),
                new Buff("DEX Food", EffectStatusIDs.FOOD_DEX, Resources._4RTools.Icons.dex_food),
                new Buff("LUK Food", EffectStatusIDs.FOOD_LUK, Resources._4RTools.Icons.luk_food),

                new Buff("Bolinho Divino", EffectStatusIDs.ALMIGHTY, Resources._4RTools.Icons.almighty),
                new Buff("Acarajé", EffectStatusIDs.ACARAJE, Resources._4RTools.Icons.acaraje),
                new Buff("Cálice da Ilusão", EffectStatusIDs.GLASS_OF_ILLUSION, Resources._4RTools.Icons.Glass_Of_Illusion),
                new Buff("Palitos de Laranja", EffectStatusIDs.FOOD_STR_CASH, Resources._4RTools.Icons.STR_Biscuit),
                new Buff("Palitos de Baunilha", EffectStatusIDs.FOOD_AGI_CASH, Resources._4RTools.Icons.AGI_Biscuit),
                new Buff("Palitos de Chocolate", EffectStatusIDs.FOOD_VIT_CASH, Resources._4RTools.Icons.VIT_Biscuit),
                new Buff("Palitos de Cassis", EffectStatusIDs.FOOD_INT_CASH, Resources._4RTools.Icons.INT_Biscuit),
                new Buff("Palitos de Limão", EffectStatusIDs.FOOD_DEX_CASH, Resources._4RTools.Icons.DEX_Biscuit),
                new Buff("Palitos de Morango", EffectStatusIDs.FOOD_LUK_CASH, Resources._4RTools.Icons.LUK_Biscuit),
            };


            return skills;
        }

        public static List<Buff> GetBoxesBuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Caixa da Sonolência", EffectStatusIDs.DROWSINESS_BOX, Resources._4RTools.Icons.drowsiness),
                new Buff("Caixa do Ressentimento", EffectStatusIDs.RESENTMENT_BOX, Resources._4RTools.Icons.resentment),
                new Buff("Caixa da Luz do Sol", EffectStatusIDs.SUNLIGHT_BOX, Resources._4RTools.Icons.sunbox),
                new Buff("Caixa da Escuridão", EffectStatusIDs.CONCENTRATION, Resources._4RTools.Icons.gloom),
                new Buff("Caixa do Trovão", EffectStatusIDs.BOX_OF_THUNDER, Resources._4RTools.Icons.speed),
                new Buff("Poção de Guyak | Poção do Vento", EffectStatusIDs.SPEED_POT, Resources._4RTools.Icons.speedpotion),
                new Buff("Analgésico", EffectStatusIDs.ENDURE, Resources._4RTools.Icons.anodyne),
                new Buff("Aloe Vera", EffectStatusIDs.PROVOKE, Resources._4RTools.Icons.aloevera),
                new Buff("Abrasivo", EffectStatusIDs.CRITICALPERCENT, Resources._4RTools.Icons.abrasive),
                new Buff("Pílula de Combate", EffectStatusIDs.COMBAT_PILL, Resources._4RTools.Icons.combat_pill),
                new Buff("Suco Celular Enriquecido", EffectStatusIDs.ENRICH_CELERMINE_JUICE, Resources._4RTools.Icons.celermine),
                new Buff("Garrafa de Veneno", EffectStatusIDs.ASPDPOTIONINFINITY, Resources._4RTools.Icons.poison)
            };

            return skills;
        }

        public static List<Buff> GetScrollBuffs()
        {
            List<Buff> skills = new List<Buff>
            {

                new Buff("Increase Agility Scroll", EffectStatusIDs.INC_AGI, Resources._4RTools.Icons.al_incagi1),
                new Buff("Bless Scroll", EffectStatusIDs.BLESSING, Resources._4RTools.Icons.al_blessing1),
                new Buff("Incenso Queimado",  EffectStatusIDs.SPIRIT, Resources._4RTools.Icons.burnt_incense),
                new Buff("Assumptio",  EffectStatusIDs.ASSUMPTIO, Resources._4RTools.Icons.assumptio),
                new Buff("Pergaminho de Esquiva Apurada", EffectStatusIDs.FLEE_SCROLL, Resources._4RTools.Icons.flee_scroll),
                new Buff("Pergaminho de Precisão Apurada", EffectStatusIDs.ACCURACY_SCROLL, Resources._4RTools.Icons.accuracy_Scroll),
                new Buff("Pergaminho de Magnificat", EffectStatusIDs.MAGNIFICAT, Resources._4RTools.Icons.pr_magnificat),
                
            };

            return skills;
        }

        public static List<Buff> GetETCBuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Cat Can", EffectStatusIDs.OVERLAPEXPUP, Resources._4RTools.Icons.cat_can),
                new Buff("Goma de Mascar", EffectStatusIDs.CASH_RECEIVEITEM, Resources._4RTools.Icons.he_bubble_gum),
                new Buff("Manual de Combate", EffectStatusIDs.CASH_PLUSEXP, Resources._4RTools.Icons.base_combat),
                new Buff("Manual de Combate de classe", EffectStatusIDs.CASH_PLUSECLASSXP, Resources._4RTools.Icons.class_combat),
                new Buff("Pergaminho de Ghostring", EffectStatusIDs.GHOSTRING, Resources._4RTools.Icons.perg_ghostring),
                new Buff("Pergaminho de Tao Gunka", EffectStatusIDs.TAO_GUNKA, Resources._4RTools.Icons.perg_taogunka),
                new Buff("Pergaminho de Senhor dos Orcs", EffectStatusIDs.SR_ORCS, Resources._4RTools.Icons.perg_senhororc),
                new Buff("Pergaminho de Orc Herói", EffectStatusIDs.ORC_HEROI, Resources._4RTools.Icons.perg_orcheroi),
                new Buff("Pergaminho de Abelha Rainha", EffectStatusIDs.ABELHA, Resources._4RTools.Icons.perg_abelha),
                new Buff("Repelente de Scaraba", EffectStatusIDs.EDDA_SCARABA_REPEL, Resources._4RTools.Icons.edda_scaraba_repel),
            };

            return skills;
        }
        //--------------------- DEBUFFS ------------------------------
        public static List<Buff> GetDebuffs()
        {
            List<Buff> skills = new List<Buff>
            {
                new Buff("Ferimento Crítico", EffectStatusIDs.CRITICALWOUND, Resources._4RTools.Icons.critical_wound),
                new Buff("Maldição", EffectStatusIDs.CURSE, Resources._4RTools.Icons.curse),
                new Buff("Sangramento", EffectStatusIDs.BLEEDING, Resources._4RTools.Icons.bleeding),
                new Buff("Silêncio", EffectStatusIDs.SILENCE, Resources._4RTools.Icons.silence),
                new Buff("Diminuir Agilidade", EffectStatusIDs.DECREASE_AGI, Resources._4RTools.Icons.decrease_agi),
                new Buff("Caos / Confusão", EffectStatusIDs.CONFUSION, Resources._4RTools.Icons.chaos),
                new Buff("Atordoamento", EffectStatusIDs.STUN, Resources._4RTools.Icons.stun),
                new Buff("Envenenamento", EffectStatusIDs.POISON, Resources._4RTools.Icons.poison_status),
                new Buff("Sentar", EffectStatusIDs.SIT, Resources._4RTools.Icons.sit),
                new Buff("Conjuração Lenta", EffectStatusIDs.SLOW_CAST, Resources._4RTools.Icons.slow_cast),

                new Buff("Petrificação", EffectStatusIDs.STONECURSE, Resources._4RTools.Icons.stone_curse),
                new Buff("Congelamento", EffectStatusIDs.FROZEN, Resources._4RTools.Icons.frozen),
                new Buff("Sono", EffectStatusIDs.SLEEP, Resources._4RTools.Icons.sleep),
                new Buff("Cegueira", EffectStatusIDs.BLIND, Resources._4RTools.Icons.blind),
            };

            return skills;
        }


    }
}
