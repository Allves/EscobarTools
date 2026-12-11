using System;
using System.Threading;
using System.Windows.Input;
using System.Windows.Forms;
using System.Collections.Generic;
using Newtonsoft.Json;
using _4RTools.Utils;
using System.Linq;
using static System.Windows.Forms.VisualStyles.VisualStyleElement;

namespace _4RTools.Model
{

    public class AutoSwitch : Action
    {
        public static string ACTION_NAME_AUTOSWITCH = "AutoSwitch";
        public const string item = "ITEM";
        public const string skill = "SKILL";
        public const string nextItem = "NEXTITEM";

        private _4RThread thread;
        public int delay { get; set; } = 500;
        public int switchEquipDelay { get; set; } = 3000;
        public Dictionary<EffectStatusIDs, Key> buffMapping = new Dictionary<EffectStatusIDs, Key>();
        public List<AutoSwitchConfig> autoSwitchGenericMapping = new List<AutoSwitchConfig>();

        [JsonIgnore]
        public List<String> listCities { get; set; }

        public class AutoSwitchConfig
        {
            public EffectStatusIDs skillId { get; set; }
            public Key itemKey { get; set; }
            public Key skillKey { get; set; }
            public Key nextItemKey { get; set; }

            public AutoSwitchConfig(EffectStatusIDs id, Key key, String type = null)
            {
                this.skillId = id;
                if (type != null)
                {
                    switch (type)
                    {
                        case item:
                            this.itemKey = key;
                            break;

                        case skill:
                            this.skillKey = key;
                            break;

                        case nextItem:
                            this.nextItemKey = key;
                            break;
                    }

                }
            }


        }

        public void Start()
        {
            Client roClient = ClientSingleton.GetClient();
            if (roClient != null)
            {
                Stop();
                if (this.listCities == null || this.listCities.Count == 0) this.listCities = GlobalVariablesHelper.CityList;
                this.thread = AutoSwitchThread(roClient);
                _4RThread.Start(this.thread);
            }
        }


        public _4RThread AutoSwitchThread(Client c)
        {
            _4RThread autoSwitchThread = new _4RThread(_ =>
            {
                List<AutoSwitchConfig> skillClone = new List<AutoSwitchConfig>(this.autoSwitchGenericMapping.Where(x => x.itemKey != Key.None));
                string currentMap = c.ReadCurrentMap();
                bool hasAntiBot = hasBuff(c, EffectStatusIDs.ANTI_BOT);
                bool stopBuffsCity = ProfileSingleton.GetCurrent().UserPreferences.stopBuffsCity;
                bool isInCityList = this.listCities.Contains(currentMap);
                bool hasOpenChat = c.ReadOpenChat();
                bool stopOpenChat = ProfileSingleton.GetCurrent().UserPreferences.stopWithChat;
                bool canSwitch = !hasAntiBot
                && !(hasOpenChat && stopOpenChat)
                && !(stopBuffsCity && isInCityList);

                if (KeyboardHookHelper.HandlePriorityKey())
                    return 0;

                if (canSwitch)
                {
                    for (int i = 1; i < Constants.MAX_BUFF_LIST_INDEX_SIZE; i++)
                    {
                        uint currentStatus = c.CurrentBuffStatusCode(i);

                        if (currentStatus == uint.MaxValue) { continue; }

                        EffectStatusIDs status = (EffectStatusIDs)currentStatus;
                        skillClone = skillClone.Where(skill => skill.skillId != status).ToList();
                    }

                    foreach (var skill in skillClone)
                    {
                        if (c.ReadCurrentSp() > 8)
                        {
                            this.useAutobuff(skill.itemKey, skill.skillKey);
                            Thread.Sleep(switchEquipDelay);
                            this.equipNextItem(skill.nextItemKey);
                            Thread.Sleep(switchEquipDelay);
                        }
                    }
                }
                Thread.Sleep(delay);
                return 0;

            });

            return autoSwitchThread;
        }

        private bool hasBuff(Client c, EffectStatusIDs buff)
        {
            for (int i = 1; i < Constants.MAX_BUFF_LIST_INDEX_SIZE; i++)
            {
                uint currentStatus = c.CurrentBuffStatusCode(i);
                if (currentStatus == (int)buff) { return true; }
            }
            return false;
        }

        public void ClearKeyMapping()
        {
            buffMapping.Clear();
        }

        public void Stop()
        {
            if (this.thread != null)
            {
                _4RThread.Stop(this.thread);
            }
        }

        public string GetConfiguration()
        {
            return JsonConvert.SerializeObject(this);
        }

        public string GetActionName()
        {
            return ACTION_NAME_AUTOSWITCH;
        }

        private void useAutobuff(Key item, Key skill)
        {
            if ((item != Key.None) && !Keyboard.IsKeyDown(Key.LeftAlt) && !Keyboard.IsKeyDown(Key.RightAlt))
                Interop.PostMessage(ClientSingleton.GetClient().process.MainWindowHandle, Constants.WM_KEYDOWN_MSG_ID, FormUtils.ConvertKeyToWinFormsKey(item), 0);
            Thread.Sleep(switchEquipDelay);
            if ((skill != Key.None) && !Keyboard.IsKeyDown(Key.LeftAlt) && !Keyboard.IsKeyDown(Key.RightAlt))
                Interop.PostMessage(ClientSingleton.GetClient().process.MainWindowHandle, Constants.WM_KEYDOWN_MSG_ID, FormUtils.ConvertKeyToWinFormsKey(skill), 0);
        }

        private void equipNextItem(Key next)
        {
            if ((next != Key.None) && !Keyboard.IsKeyDown(Key.LeftAlt) && !Keyboard.IsKeyDown(Key.RightAlt))
                Interop.PostMessage(ClientSingleton.GetClient().process.MainWindowHandle, Constants.WM_KEYDOWN_MSG_ID, FormUtils.ConvertKeyToWinFormsKey(next), 0);
        }

    }
}
