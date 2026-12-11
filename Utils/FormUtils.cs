using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Linq;
using System.Reflection;
using System.Threading;
using System.Windows.Forms;
using System.Windows.Input;

namespace _4RTools.Utils
{
    public class FormUtils
    {

        public static void OnKeyDown(object sender, System.Windows.Forms.KeyEventArgs e)
        {
            try
            {
                TextBox textBox = (TextBox)sender;
                Key thisk;
                string keyDisplayName = string.Empty;

                // Mapeamento de teclas ABNT2 especiais
                switch (e.KeyCode)
                {
                    case Keys.Oemplus:
                        keyDisplayName = "OemPlus";
                        break;
                    case Keys.Oemcomma:
                        keyDisplayName = "OemComma";
                        break;
                    case Keys.Oemtilde:
                        keyDisplayName = "OemTilde";
                        break;
                    default:
                        keyDisplayName = e.KeyCode.ToString();
                        break;
                }

                thisk = (Key)Enum.Parse(typeof(Key), keyDisplayName);

                switch (thisk)
                {
                    case Key.Escape:
                    case Key.Back:
                        textBox.Text = Key.None.ToString();
                        break;
                    default:
                        textBox.Text = thisk.ToString();
                        break;
                }
                textBox.Parent.Focus();
                e.Handled = true;
            }
            catch { }
        }

        public static bool IsValidKey(Key key)
        {
            return (key != Key.Back && key != Key.Escape && key != Key.None);
        }

        public static void OnKeyPress(object sender, KeyPressEventArgs e)
        {
            e.Handled = true;
        }

        public static IEnumerable<Control> GetAll(Control control, Type type)
        {
            var controls = control.Controls.Cast<Control>();

            return controls.SelectMany(ctrl => GetAll(ctrl, type))
                                      .Concat(controls)
                                      .Where(c => c.GetType() == type);
        }

        private static void resetForm(Control control)
        {
            IEnumerable<Control> texts = GetAll(control, typeof(TextBox));
            IEnumerable<Control> checks = GetAll(control, typeof(CheckBox));
            IEnumerable<Control> combos = GetAll(control, typeof(ComboBox));
            IEnumerable<Control> numericUpDown = GetAll(control, typeof(NumericUpDown));

            foreach (Control c in texts)
            {
                TextBox textBox = (TextBox)c;
                textBox.Text = Key.None.ToString();
            }

            foreach (Control c in checks)
            {
                CheckBox checkBox = (CheckBox)c;
                checkBox.Checked = false;
                checkBox.CheckState = 0;
            }

            foreach (Control c in combos)
            {
                ComboBox comboBox = (ComboBox)c;
                if (comboBox.Items.Count > 0)
                    comboBox.SelectedIndex = 0;
            }

            foreach (Control n in numericUpDown)
            {
                NumericUpDown numeric = (NumericUpDown)n;
                numeric.Value = numeric.Minimum;
            }
        }

        private static void resetCheckboxForm(Control control)
        {

            IEnumerable<Control> checks = GetAll(control, typeof(CheckBox));
            IEnumerable<Control> combos = GetAll(control, typeof(ComboBox));

            foreach (Control c in checks)
            {
                CheckBox checkBox = (CheckBox)c;
                checkBox.Checked = false;
            }

            foreach (Control c in combos)
            {
                ComboBox comboBox = (ComboBox)c;
                if (comboBox.Items.Count > 0)
                    comboBox.SelectedIndex = 0;
            }
        }

        public static void ResetCheckboxForm(Form form)
        {
            resetCheckboxForm(form);
        }

        public static void ResetForm(Form form)
        {
            resetForm(form);
        }

        public static void ResetForm(Control form)
        {
            resetForm(form);
        }

        public static void ResetForm(Panel panel)
        {
            resetForm(panel);
        }

        public static void ResetForm(GroupBox group)
        {
            resetForm(group);
        }

        public static int EnsureMinimumDelay(NumericUpDown control, int configuredDelay, Action<int> persistAction = null)
        {
            int min = (int)control.Minimum;
            if (configuredDelay < min)
            {
                configuredDelay = min;
                persistAction?.Invoke(configuredDelay);
            }

            if (control.InvokeRequired)
            {
                control.Invoke((Action)(() => control.Value = configuredDelay));
            }
            else
            {
                control.Value = configuredDelay;
            }

            return configuredDelay;
        }

        public static Keys ConvertKeyToWinFormsKey(Key key)
        {
            try
            {
                switch (key)
                {
                    case Key.OemPlus:
                        return Keys.Oemplus;
                    case Key.OemComma:
                        return Keys.Oemcomma;
                    case Key.OemTilde:
                        return Keys.Oemtilde;
                    default:
                        return (Keys)Enum.Parse(typeof(Keys), key.ToString());
                }
            }
            catch
            {
                return Keys.None;
            }
        }
    }
    public static class EnumExtensions
    {
        public static string ToDescriptionString(this EffectStatusIDs val)
        {
            DescriptionAttribute[] attributes = (DescriptionAttribute[])val
               .GetType()
               .GetField(val.ToString())
               .GetCustomAttributes(typeof(DescriptionAttribute), false);
            return attributes.Length > 0 ? attributes[0].Description : string.Empty;
        }
        public static string GetDescription(this Enum value)
        {
            Type type = value.GetType();
            string name = Enum.GetName(type, value);
            if (name != null)
            {
                FieldInfo field = type.GetField(name);
                if (field != null)
                {
                    DescriptionAttribute attr =
                           Attribute.GetCustomAttribute(field,
                             typeof(DescriptionAttribute)) as DescriptionAttribute;
                    if (attr != null)
                    {
                        return attr.Description;
                    }
                }
            }
            return null;
        }

        public static EffectStatusIDs ToEffectStatusId(this String val)
        {

            EffectStatusIDs t = Enum.GetValues(typeof(EffectStatusIDs))
                .Cast<EffectStatusIDs>()
                .FirstOrDefault(v => v.GetDescription() == val);
            return t;
        }


    }
    public static class KeyboardHookHelper
    {
        // Tempo (ms) que as ações automáticas ficam pausadas após cada toque numa tecla prioritária.
        // Permite apertar a tecla repetidamente (ex.: asa de mosca) sem o autopot voltar entre um toque e outro.
        public const int PRIORITY_PAUSE_WINDOW_MS = 500;
        public const int MAX_PRIORITY_KEYS = 3;

        private static Key[] _priorityKeys = new Key[0];
        private static Keys[] _priorityWinKeys = new Keys[0];
        public static IntPtr GameWindowHandle { get; set; }
        public static int PriorityDelay { get; set; }
        private static bool _wasPressed = false;
        private static readonly object _lock = new object();

        // Atualizados pelo hook global de teclado (KeyboardHook), não dependem de polling.
        private static long _lastPhysicalPressTicks = 0;
        private static readonly HashSet<Keys> _held = new HashSet<Keys>();
        private static Keys _lastPressedWinKey = Keys.None;

        /// <summary>
        /// Define as teclas prioritárias (Key.None é ignorada).
        /// </summary>
        public static void SetPriorityKeys(IEnumerable<Key> keys)
        {
            var valid = keys.Where(k => k != Key.None).Distinct().Take(MAX_PRIORITY_KEYS).ToArray();
            lock (_held)
            {
                _priorityKeys = valid;
                _priorityWinKeys = valid.Select(k => FormUtils.ConvertKeyToWinFormsKey(k)).ToArray();
                _held.Clear();
            }
        }

        /// <summary>
        /// Chamado pelo hook de teclado para cada tecla física (não injetada).
        /// </summary>
        public static void OnPhysicalKey(Keys key, bool isDown)
        {
            if (key == Keys.None || Array.IndexOf(_priorityWinKeys, key) < 0) return;
            lock (_held)
            {
                if (isDown)
                {
                    _held.Add(key);
                    _lastPressedWinKey = key;
                    Interlocked.Exchange(ref _lastPhysicalPressTicks, DateTime.UtcNow.Ticks);
                }
                else
                {
                    _held.Remove(key);
                }
            }
        }

        private static bool IsInPauseWindow()
        {
            long last = Interlocked.Read(ref _lastPhysicalPressTicks);
            if (last == 0) return false;
            return (DateTime.UtcNow.Ticks - last) < TimeSpan.FromMilliseconds(PRIORITY_PAUSE_WINDOW_MS).Ticks;
        }

        /// <summary>
        /// Retorna a tecla prioritária pressionada agora (Keys.None se nenhuma).
        /// </summary>
        private static Keys CurrentPressed()
        {
            lock (_held)
            {
                if (_held.Count > 0) return _held.Contains(_lastPressedWinKey) ? _lastPressedWinKey : _held.First();
            }
            Key[] keys = _priorityKeys;
            for (int i = 0; i < keys.Length; i++)
            {
                if (Keyboard.IsKeyDown(keys[i])) return FormUtils.ConvertKeyToWinFormsKey(keys[i]);
            }
            return Keys.None;
        }

        public static bool HandlePriorityKey()
        {
            if (_priorityKeys.Length == 0) return false;
            Keys pressed = CurrentPressed();
            bool isDown = pressed != Keys.None;
            bool pause = isDown || IsInPauseWindow();
            lock (_lock)
            {
                if (isDown && !_wasPressed)
                {
                    _wasPressed = true;
                    Thread.Sleep(PriorityDelay);
                    Interop.PostMessage(GameWindowHandle, Constants.WM_KEYDOWN_MSG_ID, pressed, 0);
                    Thread.Sleep(1);
                    Interop.PostMessage(GameWindowHandle, Constants.WM_KEYUP_MSG_ID, pressed, 0);
                    return true;
                }
                else if (!isDown)
                {
                    // Reseta o estado quando a tecla é solta
                    _wasPressed = false;
                }
            }
            return pause;
        }
    }
    public static class GlobalVariablesHelper
    {
        public static List<String> CityList { get; set; }

    }
}
