using System;
using System.Windows.Forms;
using _4RTools.Utils;
using _4RTools.Model;
using System.Windows.Input;

namespace _4RTools.Forms
{
    public partial class CustomButtonForm : Form, IObserver
    {

        private Custom custom;
        public CustomButtonForm(Subject subject)
        {
            InitializeComponent();
            toolTip1.SetToolTip(label1, "Simula alt+botão direito do mouse para transferencia rapida de itens entre armazem e inventario");
            // Ícone da Asa de Mosca no lugar do texto "+Prio"
            labelExtras.AutoSize = false;
            labelExtras.Text = string.Empty;
            labelExtras.Size = new System.Drawing.Size(26, 24);
            labelExtras.Location = new System.Drawing.Point(8, 36);
            labelExtras.Image = Resources._4RTools.Icons.fly_wing;
            labelExtras.ImageAlign = System.Drawing.ContentAlignment.MiddleCenter;
            toolTip1.SetToolTip(labelExtras,"Teclas prioritárias extras (ex.: Asa de Borboleta, Teleporte). Ao apertar qualquer uma, autopot/autobuff pausam por 500 ms.");
            subject.Attach(this);
        }

        public void Update(ISubject subject)
        {

            switch ((subject as Subject).Message.code)
            {
                case MessageCode.PROFILE_CHANGED:
                    InitializeApplicationForm();
                    break;
                case MessageCode.TURN_OFF:
                    this.custom.Stop();
                    break;
                case MessageCode.TURN_ON:
                    this.custom.Start();
                    break;
            }
        }

        private void InitializeApplicationForm()
        {
            Client roClient = ClientSingleton.GetClient();
            ApplyPriorityKeys(ProfileSingleton.GetCurrent().Custom);
            KeyboardHookHelper.PriorityDelay = ProfileSingleton.GetCurrent().Custom.priorityDelay;
            if (roClient != null)
            {
                KeyboardHookHelper.GameWindowHandle = roClient.process.MainWindowHandle;
            }
            this.custom = ProfileSingleton.GetCurrent().Custom; 
            this.txtTransferKey.Text = custom.tiMode.ToString();
            this.txtPriorityKey.Text = custom.priorityKey.ToString();
            this.txtPriorityKey2.Text = custom.priorityKey2.ToString();
            this.txtPriorityKey3.Text = custom.priorityKey3.ToString();
            this.txtPriorityDelay.Text = this.custom.priorityDelay.ToString();

            this.txtTransferKey.KeyDown += new System.Windows.Forms.KeyEventHandler(FormUtils.OnKeyDown);
            this.txtTransferKey.KeyPress += new KeyPressEventHandler(FormUtils.OnKeyPress);
            this.txtTransferKey.TextChanged += new EventHandler(onTransferKeyChange);
            this.txtPriorityKey.KeyDown += new System.Windows.Forms.KeyEventHandler(FormUtils.OnKeyDown);
            this.txtPriorityKey.KeyPress += new KeyPressEventHandler(FormUtils.OnKeyPress);
            this.txtPriorityKey.TextChanged += new EventHandler(onPriorityKeyChange);
            foreach (TextBox extra in new[] { this.txtPriorityKey2, this.txtPriorityKey3 })
            {
                extra.KeyDown += new System.Windows.Forms.KeyEventHandler(FormUtils.OnKeyDown);
                extra.KeyPress += new KeyPressEventHandler(FormUtils.OnKeyPress);
                extra.TextChanged += new EventHandler(onPriorityKeyChange);
            }
            this.ActiveControl = null;
        }
        private void txtPriorityDelay_TextChanged(object sender, EventArgs e)
        {
            try
            {
                ProfileSingleton.GetCurrent().Custom.priorityDelay = Convert.ToInt16(this.txtPriorityDelay.Value);
                KeyboardHookHelper.PriorityDelay = ProfileSingleton.GetCurrent().Custom.priorityDelay;
                ProfileSingleton.SetConfiguration(ProfileSingleton.GetCurrent().Custom);
            }
            catch { }
        }

        private void onTransferKeyChange(object sender, EventArgs e)
        {
            Key key = (Key)Enum.Parse(typeof(Key), this.txtTransferKey.Text.ToString());
            try
            {
                this.custom.tiMode = key;
                ProfileSingleton.SetConfiguration(this.custom);
            }
            catch { }
            this.ActiveControl = null;
        }

        private void onPriorityKeyChange(object sender, EventArgs e)
        {
            try
            {
                TextBox txt = (TextBox)sender;
                Key key = (Key)Enum.Parse(typeof(Key), txt.Text.ToString());
                if (txt == this.txtPriorityKey2) this.custom.priorityKey2 = key;
                else if (txt == this.txtPriorityKey3) this.custom.priorityKey3 = key;
                else this.custom.priorityKey = key;
                ApplyPriorityKeys(this.custom);
                Client roClient = ClientSingleton.GetClient();
                if (roClient != null) KeyboardHookHelper.GameWindowHandle = roClient.process.MainWindowHandle;
                ProfileSingleton.SetConfiguration(this.custom);
            }
            catch { }
            this.ActiveControl = null;
        }

        private static void ApplyPriorityKeys(Custom c)
        {
            KeyboardHookHelper.SetPriorityKeys(new[] { c.priorityKey, c.priorityKey2, c.priorityKey3 });
        }
    }
}
