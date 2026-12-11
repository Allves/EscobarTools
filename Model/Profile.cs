using System.Collections.Generic;
using Newtonsoft.Json;
using _4RTools.Utils;
using _4RTools.Forms;
using System.IO;
using System;
using System.Windows.Input;

namespace _4RTools.Model
{
    public class ProfileSingleton
    {
        public static Profile profile = new Profile("Default");

        public static void Load(string profileName)
        {
            try
            {
                string json = File.ReadAllText(AppConfig.ProfileFolder + profileName + ".json");
                dynamic rawObject = JsonConvert.DeserializeObject(json);

                if ((rawObject != null))
                {   
                    profile.Name = profileName;
                    profile.UserPreferences = JsonConvert.DeserializeObject<UserPreferences>(Profile.GetByAction(rawObject, profile.UserPreferences));
                    profile.AHK = JsonConvert.DeserializeObject<AHK>(Profile.GetByAction(rawObject, profile.AHK));
                    profile.Autopot = JsonConvert.DeserializeObject<Autopot>(Profile.GetByAction(rawObject, profile.Autopot));
                    profile.AutopotYgg = JsonConvert.DeserializeObject<Autopot>(Profile.GetByAction(rawObject, profile.AutopotYgg));
                    profile.StatusRecovery = JsonConvert.DeserializeObject<StatusRecovery>(Profile.GetByAction(rawObject, profile.StatusRecovery));
                    profile.AutoRefreshSpammer = JsonConvert.DeserializeObject<AutoRefreshSpammer>(Profile.GetByAction(rawObject, profile.AutoRefreshSpammer));
                    profile.AutobuffSkill = JsonConvert.DeserializeObject<AutoBuffSkill>(Profile.GetByAction(rawObject, profile.AutobuffSkill));
                    profile.AutobuffStuff = JsonConvert.DeserializeObject<AutoBuffStuff>(Profile.GetByAction(rawObject, profile.AutobuffStuff));
                    profile.SongMacro = JsonConvert.DeserializeObject<Macro>(Profile.GetByAction(rawObject, profile.SongMacro));
                    profile.AtkDefMode = JsonConvert.DeserializeObject<ATKDEFMode>(Profile.GetByAction(rawObject, profile.AtkDefMode));
                    profile.MacroSwitch = JsonConvert.DeserializeObject<Macro>(Profile.GetByAction(rawObject, profile.MacroSwitch));
                    profile.Custom = JsonConvert.DeserializeObject<Custom>(Profile.GetByAction(rawObject, profile.Custom));
                    profile.DebuffsRecovery = JsonConvert.DeserializeObject<DebuffsRecovery>(Profile.GetByAction(rawObject, profile.DebuffsRecovery));
                    profile.AutoSwitch = JsonConvert.DeserializeObject<AutoSwitch>(Profile.GetByAction(rawObject, profile.AutoSwitch));
                    profile.AutoSwitchHeal = JsonConvert.DeserializeObject<AutoSwitchHeal>(Profile.GetByAction(rawObject, profile.AutoSwitchHeal));
                    MigrateReplacedSwordsmanSkills();
                    PruneRemovedBuffs();
                }
            }
            catch {
                throw new Exception("Houve um problema ao carregar o perfil. Delete a pasta Profiles e tente novamente.");   
            }
        }

        private static void MigrateReplacedSwordsmanSkills()
        {
            bool autoBuffChanged = MigrateSkillMapping(profile.AutobuffSkill.buffMapping);
            bool autoSwitchChanged = MigrateSkillMapping(profile.AutoSwitch.buffMapping);

            autoSwitchChanged |= MigrateAutoSwitchConfigs(profile.AutoSwitch.autoSwitchGenericMapping);

            if (autoBuffChanged)
            {
                SetConfiguration(profile.AutobuffSkill);
            }

            if (autoSwitchChanged)
            {
                SetConfiguration(profile.AutoSwitch);
            }
        }

        /// <summary>
        /// Remove do perfil skills/itens que não existem mais nas listas (ex.: 3ª/4ª classe),
        /// para que não continuem sendo usados sem aparecer na tela.
        /// </summary>
        private static void PruneRemovedBuffs()
        {
            var skillIds = new HashSet<EffectStatusIDs>();
            foreach (var list in new[] { Buff.GetArcherSkills(), Buff.GetSwordmanSkill(), Buff.GetMageSkills(),
                Buff.GetMerchantSkills(), Buff.GetThiefSkills(), Buff.GetAcolyteSkills(), Buff.GetTaekwonSkills(),
                Buff.GetNinjaSkills(), Buff.GetGunsSkills() })
                foreach (var b in list) skillIds.Add(b.effectStatusID);

            var stuffIds = new HashSet<EffectStatusIDs>();
            foreach (var list in new[] { Buff.GetPotionsBuffs(), Buff.GetElementalsBuffs(), Buff.GetBoxesBuffs(),
                Buff.GetFoodBuffs(), Buff.GetScrollBuffs(), Buff.GetETCBuffs() })
                foreach (var b in list) stuffIds.Add(b.effectStatusID);

            var debuffIds = new HashSet<EffectStatusIDs>();
            foreach (var b in Buff.GetDebuffs()) debuffIds.Add(b.effectStatusID);

            if (PruneMapping(profile.AutobuffSkill.buffMapping, skillIds)) SetConfiguration(profile.AutobuffSkill);
            var stuffMap = profile.AutobuffStuff.buffMapping;
            bool stuffChanged = false;
            if (stuffMap != null)
            {
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.STR_Biscuit_Stick, EffectStatusIDs.FOOD_STR_CASH);
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.AGI_Biscuit_Stick, EffectStatusIDs.FOOD_AGI_CASH);
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.VIT_Biscuit_Stick, EffectStatusIDs.FOOD_VIT_CASH);
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.INT_Biscuit_Stick, EffectStatusIDs.FOOD_INT_CASH);
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.DEX_Biscuit_Stick, EffectStatusIDs.FOOD_DEX_CASH);
                stuffChanged |= ReplaceSkill(stuffMap, EffectStatusIDs.LUK_Biscuit_Stick, EffectStatusIDs.FOOD_LUK_CASH);
            }
            stuffChanged |= PruneMapping(stuffMap, stuffIds);
            if (stuffChanged) SetConfiguration(profile.AutobuffStuff);
            if (PruneMapping(profile.DebuffsRecovery.buffMapping, debuffIds)) SetConfiguration(profile.DebuffsRecovery);

            // Auto Switch "Customizados" aceita as skills + Incenso Queimado
            var switchIds = new HashSet<EffectStatusIDs>(skillIds) { EffectStatusIDs.SPIRIT };
            var generic = profile.AutoSwitch.autoSwitchGenericMapping;
            bool switchChanged = false;
            if (generic != null)
            {
                foreach (var c in generic)
                {
                    if (OldStatusIds.TryGetValue((int)c.skillId, out EffectStatusIDs newId)) { c.skillId = newId; switchChanged = true; }
                }
                switchChanged |= generic.RemoveAll(c => !switchIds.Contains(c.skillId)) > 0;
            }
            if (switchChanged) SetConfiguration(profile.AutoSwitch);

            var order = profile.UserPreferences.autoBuffOrder;
            if (order != null)
            {
                bool orderChanged = false;
                for (int i = 0; i < order.Count; i++)
                {
                    if (OldStatusIds.TryGetValue((int)order[i], out EffectStatusIDs newId)) { order[i] = newId; orderChanged = true; }
                }
                if (orderChanged) SetConfiguration(profile.UserPreferences);
            }
        }

        // IDs antigos (de versoes anteriores da ferramenta) -> IDs do cliente EddaWorld.
        // Listas do perfil guardam o número do status, então precisam ser convertidas.
        private static readonly Dictionary<int, EffectStatusIDs> OldStatusIds = new Dictionary<int, EffectStatusIDs>
        {
            { 2015, EffectStatusIDs.PROVOKE },
            { 2108, EffectStatusIDs.BERSERK },
            { 1402, EffectStatusIDs.KAITE },
            { 145, EffectStatusIDs.RUN },
            { 1400, EffectStatusIDs.CASH_PLUSEXP },
            { 2113, EffectStatusIDs.MIRACLE },
            { 2063, EffectStatusIDs.FUSION },
            { 298, EffectStatusIDs.MENTAL_POTION },
            { 131, EffectStatusIDs.EDDA_MAGNUM_ATK },
            { 2045, EffectStatusIDs.PROTECTARMOR },
        };

        private static bool PruneMapping(Dictionary<EffectStatusIDs, Key> mapping, HashSet<EffectStatusIDs> allowed)
        {
            if (mapping == null) return false;
            var toRemove = new List<EffectStatusIDs>();
            foreach (var id in mapping.Keys)
                if (!allowed.Contains(id)) toRemove.Add(id);
            foreach (var id in toRemove) mapping.Remove(id);
            return toRemove.Count > 0;
        }

        private static bool MigrateSkillMapping(Dictionary<EffectStatusIDs, Key> mapping)
        {
            if (mapping == null)
            {
                return false;
            }

            bool changed = false;
            changed |= ReplaceSkill(mapping, EffectStatusIDs.AURABLADE, EffectStatusIDs.ENCHANT_BLADE);
            changed |= ReplaceSkill(mapping, EffectStatusIDs.LKCONCENTRATION, EffectStatusIDs.EFST_EXEEDBREAK);
            changed |= ReplaceSkill(mapping, EffectStatusIDs.MAGNUM, EffectStatusIDs.EDDA_MAGNUM_ATK);
            changed |= ReplaceSkill(mapping, EffectStatusIDs.FULL_PROTECTION, EffectStatusIDs.PROTECTARMOR);
            return changed;
        }

        private static bool ReplaceSkill(Dictionary<EffectStatusIDs, Key> mapping, EffectStatusIDs oldSkill, EffectStatusIDs newSkill)
        {
            if (!mapping.TryGetValue(oldSkill, out Key key))
            {
                return false;
            }

            mapping.Remove(oldSkill);

            if (!mapping.ContainsKey(newSkill))
            {
                mapping.Add(newSkill, key);
            }

            return true;
        }

        private static bool MigrateAutoSwitchConfigs(List<AutoSwitch.AutoSwitchConfig> configs)
        {
            if (configs == null)
            {
                return false;
            }

            bool changed = false;
            foreach (AutoSwitch.AutoSwitchConfig config in configs)
            {
                if (config.skillId == EffectStatusIDs.AURABLADE)
                {
                    config.skillId = EffectStatusIDs.ENCHANT_BLADE;
                    changed = true;
                }
                else if (config.skillId == EffectStatusIDs.LKCONCENTRATION)
                {
                    config.skillId = EffectStatusIDs.EFST_EXEEDBREAK;
                    changed = true;
                }
            }

            return changed;
        }

        public static void ClearProfile(string profileName)
        {
            if (profileName != profile.Name)
            {
                profile = new Profile(profileName);
            }
        }


        public static void Create(string profileName)
        {
            string jsonFileName = AppConfig.ProfileFolder + profileName + ".json";

            if (!File.Exists(jsonFileName))
            {
                ClearProfile(profileName);
                if (!Directory.Exists(AppConfig.ProfileFolder)) { Directory.CreateDirectory(AppConfig.ProfileFolder); }
                FileStream fs = File.Create(jsonFileName);
                fs.Close();

                Profile profile = new Profile(profileName);
                string output = JsonConvert.SerializeObject(profile, Formatting.Indented);
                File.WriteAllText(jsonFileName, output);

            }

            ProfileSingleton.Load(profileName);
        }

        public static void Delete(string profileName)
        {
            try
            {
                if (profileName != "Default") { File.Delete(AppConfig.ProfileFolder + profileName + ".json"); }
            }
            catch { }
        }

        public static void SetConfiguration(Action action)
        {
            if (profile != null)
            {
                string jsonData = File.ReadAllText(AppConfig.ProfileFolder + profile.Name + ".json");
                dynamic jsonObj = JsonConvert.DeserializeObject(jsonData);
                jsonObj[action.GetActionName()] = action.GetConfiguration();
                string output = JsonConvert.SerializeObject(jsonObj, Formatting.Indented);
                File.WriteAllText(AppConfig.ProfileFolder + profile.Name + ".json", output);
            }
        }

        public static Profile GetCurrent()
        {
            return profile;
        }
    }

    public class Profile
    {
        public string Name { get; set; }
        public UserPreferences UserPreferences { get; set; }
        public AHK AHK { get; set; }
        public Autopot Autopot { get; set; }
        public Autopot AutopotYgg { get; set; }
        public AutoRefreshSpammer AutoRefreshSpammer { get; set; }
        public AutoBuffSkill AutobuffSkill { get; set; }
        public AutoBuffStuff AutobuffStuff { get; set; }
        public StatusRecovery StatusRecovery { get; set; }
        public DebuffsRecovery DebuffsRecovery { get; set; }
        public Macro SongMacro { get; set;}
        public Macro MacroSwitch { get; set;}

        public Custom Custom { get; set; }
        public ATKDEFMode AtkDefMode { get; set; }
        public AutoSwitch AutoSwitch { get; set; }
        public AutoSwitchHeal AutoSwitchHeal { get; set; }

        public Profile(string name)
        {
            this.Name = name;

            this.UserPreferences = new UserPreferences();
            this.AHK = new AHK(); 
            this.Autopot = new Autopot(Autopot.ACTION_NAME_AUTOPOT);
            this.AutopotYgg = new Autopot(Autopot.ACTION_NAME_AUTOPOT_YGG);
            this.AutoRefreshSpammer = new AutoRefreshSpammer();
            this.AutobuffSkill = new AutoBuffSkill(AutoBuffSkill.ACTION_NAME_AUTOBUFFSKILL);
            this.AutobuffStuff = new AutoBuffStuff(AutoBuffStuff.ACTION_NAME_AUTOBUFFSTUFF);
            this.StatusRecovery = new StatusRecovery();
            this.SongMacro = new Macro(Macro.ACTION_NAME_SONG_MACRO,MacroSongForm.TOTAL_MACRO_LANES_FOR_SONGS);
            this.MacroSwitch = new Macro(Macro.ACTION_NAME_MACRO_SWITCH, MacroSwitchForm.TOTAL_MACRO_LANES);
            this.AtkDefMode = new ATKDEFMode(ATKDEFForm.TOTAL_ATKDEF_LANES);
            this.DebuffsRecovery = new DebuffsRecovery();
            this.Custom = new Custom();
            this.AutoSwitch = new AutoSwitch();
            this.AutoSwitchHeal = new AutoSwitchHeal();
        }

        public static object GetByAction(dynamic obj, Action action)
        {
           if(obj != null && obj[action.GetActionName()] != null) {
                return obj[action.GetActionName()].ToString();
           }

            return action.GetConfiguration();
        }

    public static List<string> ListAll()
        {
            List<string> profiles = new List<string>();
            try
            {
                string[] files =  Directory.GetFiles(AppConfig.ProfileFolder);
                
                foreach(string fileName in files)
                {
                    string[] len = fileName.Split('\\');
                    string profileName = len[len.Length - 1].Split('.')[0];
                    profiles.Add(profileName);
                }
            }
            catch { }
            return profiles;
        }
    }

}
