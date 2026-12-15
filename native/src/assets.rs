include!(concat!(env!("OUT_DIR"), "/icons_gen.rs"));

pub const WAV_SPEECH_ON: &[u8] = include_bytes!("../../assets/etc/Speech_On.wav");
pub const WAV_SPEECH_OFF: &[u8] = include_bytes!("../../assets/etc/Speech_Off.wav");
pub const WAV_HEALING_ON: &[u8] = include_bytes!("../../assets/etc/Healing_On.wav");
pub const WAV_HEALING_OFF: &[u8] = include_bytes!("../../assets/etc/Healing_Off.wav");

pub const APP_ICON_ON_PNG: &[u8] = include_bytes!("../../assets/etc/EscobarIcon_on.png");
pub const APP_ICON_OFF_PNG: &[u8] = include_bytes!("../../assets/etc/EscobarIcon_off.png");
pub const HP_ICON_PNG: &[u8] = include_bytes!("../../assets/etc/HP.png");
pub const SP_ICON_PNG: &[u8] = include_bytes!("../../assets/etc/SP.png");
pub const YGG_ICON_BMP: &[u8] = include_bytes!("../../assets/etc/Yggdrasil.bmp");

pub fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON_ON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}
