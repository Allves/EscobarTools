using System;
using System.Windows.Forms;
using System.Windows.Input;
using System.Collections.Generic;
using _4RTools.Utils;
using _4RTools.Model;
using System.Linq;
using static _4RTools.Model.AutoSwitch;
using System.Diagnostics;

namespace _4RTools.Forms
{
    public partial class AutoSwitchForm : Form, IObserver
    {
        private List<Buff> allBuffs = new List<Buff>();
        private Subject _subject;
        class ComboboxValue
        {
            public int Id { get; private set; }
            public string Name { get; private set; }

            public ComboboxValue(int id, string name)
            {
                Id = id;
                Name = name;
            }

            public override string ToString()
            {
                return Name;
            }
        }

        public AutoSwitchForm(Subject subject)
        {
            InitializeComponent();

            _subject = subject;

            this.allBuffs.Add(new Buff("Incenso Queimado", EffectStatusIDs.SPIRIT, Resources._4RTools.Icons.burnt_incense));
            this.allBuffs.AddRange(Buff.GetArcherSkills());
            this.allBuffs.AddRange(Buff.GetSwordmanSkill());
            this.allBuffs.AddRange(Buff.GetMageSkills());
            this.allBuffs.AddRange(Buff.GetMerchantSkills());
            this.allBuffs.AddRange(Buff.GetThiefSkills());
            this.allBuffs.AddRange(Buff.GetAcolyteSkills());
            this.allBuffs.AddRange(Buff.GetTaekwonSkills());
            this.allBuffs.AddRange(Buff.GetNinjaSkills());
            this.allBuffs.AddRange(Buff.GetGunsSkills());

            foreach (var skill in this.allBuffs.OrderBy(o => o.name).ToList())
            {
                this.skillCB.Items.Add(skill.name);
            }

            subject.Attach(this);
        }

        private void loadCustomSkills(Subject subject)
        {
            List<Buff> filteredBuffs = new List<Buff>();
            foreach (var skill in ProfileSingleton.GetCurrent().AutoSwitch.autoSwitchGenericMapping)
            {
                if (this.allBuffs.Exists(x => x.effectStatusID == skill.skillId))
                {
                    filteredBuffs.Add(this.allBuffs.FirstOrDefault(x => x.effectStatusID == skill.skillId));
                }
            }

            AutoSwitchContainer skillContainer = new AutoSwitchContainer();
            skillContainer = new AutoSwitchContainer(this.AutoSwitchGP, filteredBuffs);
            new AutoSwitchRenderer(skillContainer, toolTip1, subject, this).doRender();
        }

        public void Update(ISubject subject)
        {
            switch ((subject as Subject).Message.code)
            {
                case MessageCode.PROFILE_CHANGED:
                    loadExclusiveSkills();
                    loadCustomSkills(subject as Subject);
                    break;
                case MessageCode.TURN_OFF:
                    ProfileSingleton.GetCurrent().AutoSwitch.Stop();
                    break;
                case MessageCode.TURN_ON:
                    ProfileSingleton.GetCurrent().AutoSwitch.Start();
                    break;
                case MessageCode.CHANGED_AUTOSWITCH_SKILL:
                    loadCustomSkills(subject as Subject);
                    break;
            }
        }

        private void loadExclusiveSkills()
        {
            Control[] cDelay = this.Controls.Find("numDelay", true);
            if (cDelay.Length > 0)
            {
                NumericUpDown numeric = (NumericUpDown)cDelay[0];
                numeric.Value = Convert.ToInt16(ProfileSingleton.GetCurrent().AutoSwitch.delay);
            }

            Control[] cSwitchDelay = this.Controls.Find("numSwitchDelay", true);
            if (cSwitchDelay.Length > 0)
            {
                NumericUpDown numeric = (NumericUpDown)cSwitchDelay[0];
                numeric.Value = Convert.ToInt16(ProfileSingleton.GetCurrent().AutoSwitch.switchEquipDelay);
            }
        }
        private void btnNewSwitch(object sender, EventArgs e)
        {
            var txtSkill = skillCB.Text;

            var skill = this.allBuffs.FirstOrDefault(x => x.name == txtSkill);
            var _autoSwitchGenericMapping = ProfileSingleton.GetCurrent().AutoSwitch.autoSwitchGenericMapping;
            if (!_autoSwitchGenericMapping.Exists(x => x.skillId == skill.effectStatusID))
            {
                _autoSwitchGenericMapping.Add(new AutoSwitchConfig(skill.effectStatusID, Key.None));
                ProfileSingleton.SetConfiguration(ProfileSingleton.GetCurrent().AutoSwitch);
                _subject.Notify(new Utils.Message(Utils.MessageCode.CHANGED_AUTOSWITCH_SKILL, null));
            }


        }

        private void txtDelay_TextChanged(object sender, EventArgs e)
        {
            try
            {
                ProfileSingleton.GetCurrent().AutoSwitch.delay = Convert.ToInt16(this.numDelay.Value);
                ProfileSingleton.SetConfiguration(ProfileSingleton.GetCurrent().AutoSwitch);
            }
            catch { }
        }

        private void txtSwitchDelay_TextChanged(object sender, EventArgs e)
        {
            try
            {
                ProfileSingleton.GetCurrent().AutoSwitch.switchEquipDelay = Convert.ToInt16(this.numSwitchDelay.Value);
                ProfileSingleton.SetConfiguration(ProfileSingleton.GetCurrent().AutoSwitch);
            }
            catch { }
        }

    }
}
