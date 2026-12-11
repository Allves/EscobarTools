using _4RTools.Utils;
using System.Windows.Forms;
using System;

namespace _4RTools.Forms
{
    partial class AutoSwitchForm
    {
        /// <summary>
        /// Required designer variable.
        /// </summary>
        private System.ComponentModel.IContainer components = null;

        /// <summary>
        /// Clean up any resources being used.
        /// </summary>
        /// <param name="disposing">true if managed resources should be disposed; otherwise, false.</param>
        protected override void Dispose(bool disposing)
        {
            if (disposing && (components != null))
            {
                components.Dispose();
            }
            base.Dispose(disposing);
        }

        #region Windows Form Designer generated code

        /// <summary>
        /// Required method for Designer support - do not modify
        /// the contents of this method with the code editor.
        /// </summary>
        private void InitializeComponent()
        {
            this.components = new System.ComponentModel.Container();
            System.ComponentModel.ComponentResourceManager resources = new System.ComponentModel.ComponentResourceManager(typeof(AutoSwitchForm));
            this.toolTip1 = new System.Windows.Forms.ToolTip(this.components);
            this.label1 = new System.Windows.Forms.Label();
            this.label4 = new System.Windows.Forms.Label();
            this.AutoSwitchGP = new System.Windows.Forms.GroupBox();
            this.btnAddAutoSwitch = new System.Windows.Forms.Button();
            this.skillCB = new System.Windows.Forms.ComboBox();
            this.numDelay = new System.Windows.Forms.NumericUpDown();
            this.numSwitchDelay = new System.Windows.Forms.NumericUpDown();
            ((System.ComponentModel.ISupportInitialize)(this.numDelay)).BeginInit();
            ((System.ComponentModel.ISupportInitialize)(this.numSwitchDelay)).BeginInit();
            this.SuspendLayout();
            // 
            // toolTip1
            // 
            this.toolTip1.AutomaticDelay = 10;
            this.toolTip1.AutoPopDelay = 5000;
            this.toolTip1.InitialDelay = 10;
            this.toolTip1.ReshowDelay = 2;
            // 
            // label1
            // 
            this.label1.AutoSize = true;
            this.label1.Location = new System.Drawing.Point(330, 11);
            this.label1.Name = "label1";
            this.label1.Size = new System.Drawing.Size(34, 13);
            this.label1.TabIndex = 321;
            this.label1.Tag = "";
            this.label1.Text = "Delay";
            this.toolTip1.SetToolTip(this.label1, "Delay geral Recomendado 300 ms");
            // 
            // label4
            // 
            this.label4.AutoSize = true;
            this.label4.Location = new System.Drawing.Point(447, 11);
            this.label4.Name = "label4";
            this.label4.Size = new System.Drawing.Size(65, 13);
            this.label4.TabIndex = 322;
            this.label4.Text = "Troca Delay";
            this.toolTip1.SetToolTip(this.label4, "Delay entre Item e Próximo Item Recomendado 1000 ms");
            // 
            // AutoSwitchGP
            // 
            this.AutoSwitchGP.AutoSize = true;
            this.AutoSwitchGP.FlatStyle = System.Windows.Forms.FlatStyle.Flat;
            this.AutoSwitchGP.ForeColor = System.Drawing.Color.FromArgb(((int)(((byte)(165)))), ((int)(((byte)(157)))), ((int)(((byte)(189)))));
            this.AutoSwitchGP.Location = new System.Drawing.Point(12, 38);
            this.AutoSwitchGP.Name = "AutoSwitchGP";
            this.AutoSwitchGP.Size = new System.Drawing.Size(302, 37);
            this.AutoSwitchGP.TabIndex = 314;
            this.AutoSwitchGP.TabStop = false;
            this.AutoSwitchGP.Text = "Customizados";
            // 
            // btnAddAutoSwitch
            // 
            this.btnAddAutoSwitch.BackColor = System.Drawing.Color.FromArgb(((int)(((byte)(19)))), ((int)(((byte)(13)))), ((int)(((byte)(32)))));
            this.btnAddAutoSwitch.FlatStyle = System.Windows.Forms.FlatStyle.Flat;
            this.btnAddAutoSwitch.ForeColor = System.Drawing.Color.White;
            this.btnAddAutoSwitch.Location = new System.Drawing.Point(269, 5);
            this.btnAddAutoSwitch.Name = "btnAddAutoSwitch";
            this.btnAddAutoSwitch.Size = new System.Drawing.Size(45, 23);
            this.btnAddAutoSwitch.TabIndex = 316;
            this.btnAddAutoSwitch.Text = "Add";
            this.btnAddAutoSwitch.UseVisualStyleBackColor = false;
            this.btnAddAutoSwitch.Click += new System.EventHandler(this.btnNewSwitch);
            // 
            // skillCB
            // 
            this.skillCB.BackColor = System.Drawing.Color.FromArgb(((int)(((byte)(19)))), ((int)(((byte)(13)))), ((int)(((byte)(32)))));
            this.skillCB.FlatStyle = System.Windows.Forms.FlatStyle.Flat;
            this.skillCB.ForeColor = System.Drawing.Color.White;
            this.skillCB.Location = new System.Drawing.Point(12, 7);
            this.skillCB.Name = "skillCB";
            this.skillCB.Size = new System.Drawing.Size(251, 21);
            this.skillCB.TabIndex = 317;
            // 
            // numDelay
            // 
            this.numDelay.BackColor = System.Drawing.Color.FromArgb(((int)(((byte)(19)))), ((int)(((byte)(13)))), ((int)(((byte)(32)))));
            this.numDelay.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.numDelay.ForeColor = System.Drawing.Color.White;
            this.numDelay.Location = new System.Drawing.Point(369, 8);
            this.numDelay.Maximum = new decimal(new int[] {
            5000,
            0,
            0,
            0});
            this.numDelay.Name = "numDelay";
            this.numDelay.Size = new System.Drawing.Size(60, 20);
            this.numDelay.TabIndex = 319;
            this.numDelay.Tag = "delay";
            this.numDelay.Value = new decimal(new int[] {
            500,
            0,
            0,
            0});
            this.numDelay.ValueChanged += new System.EventHandler(this.txtDelay_TextChanged);
            // 
            // numSwitchDelay
            // 
            this.numSwitchDelay.BackColor = System.Drawing.Color.FromArgb(((int)(((byte)(19)))), ((int)(((byte)(13)))), ((int)(((byte)(32)))));
            this.numSwitchDelay.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.numSwitchDelay.ForeColor = System.Drawing.Color.White;
            this.numSwitchDelay.Location = new System.Drawing.Point(517, 8);
            this.numSwitchDelay.Maximum = new decimal(new int[] {
            5000,
            0,
            0,
            0});
            this.numSwitchDelay.Name = "numSwitchDelay";
            this.numSwitchDelay.Size = new System.Drawing.Size(60, 20);
            this.numSwitchDelay.TabIndex = 320;
            this.numSwitchDelay.Tag = "switchDelay";
            this.numSwitchDelay.Value = new decimal(new int[] {
            3000,
            0,
            0,
            0});
            this.numSwitchDelay.ValueChanged += new System.EventHandler(this.txtSwitchDelay_TextChanged);
            // 
            // AutoSwitchForm
            // 
            this.AutoScaleDimensions = new System.Drawing.SizeF(6F, 13F);
            this.AutoScaleMode = System.Windows.Forms.AutoScaleMode.Font;
            this.AutoScroll = true;
            this.BackColor = System.Drawing.Color.FromArgb(((int)(((byte)(26)))), ((int)(((byte)(18)))), ((int)(((byte)(40)))));
            this.ClientSize = new System.Drawing.Size(606, 388);
            this.Controls.Add(this.label4);
            this.Controls.Add(this.label1);
            this.Controls.Add(this.numSwitchDelay);
            this.Controls.Add(this.numDelay);
            this.Controls.Add(this.skillCB);
            this.Controls.Add(this.btnAddAutoSwitch);
            this.Controls.Add(this.AutoSwitchGP);
            this.ForeColor = System.Drawing.Color.FromArgb(((int)(((byte)(165)))), ((int)(((byte)(157)))), ((int)(((byte)(189)))));
            this.FormBorderStyle = System.Windows.Forms.FormBorderStyle.None;
            this.Name = "AutoSwitchForm";
            this.Text = "AutoSwitchForm";
            ((System.ComponentModel.ISupportInitialize)(this.numDelay)).EndInit();
            ((System.ComponentModel.ISupportInitialize)(this.numSwitchDelay)).EndInit();
            this.ResumeLayout(false);
            this.PerformLayout();

        }

        #endregion
        private System.Windows.Forms.ToolTip toolTip1;
        private GroupBox AutoSwitchGP;
        private Button btnAddAutoSwitch;
        private ComboBox skillCB;
        private NumericUpDown numDelay;
        private NumericUpDown numSwitchDelay;
        private Label label1;
        private Label label4;
    }
}