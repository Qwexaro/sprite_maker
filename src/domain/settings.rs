#[derive(Debug, Clone, PartialEq)]
pub struct ProcessingSettings {
    /// Порог отсечения шума альфа-канала (0..=255)
    pub alpha_threshold: u8,

    /// Сила сглаживания/размытия краев маски (0.0..=5.0)
    pub feather_radius: f32,

    /// Сила устранения ореолов фона (0.0..=1.0)
    pub decontaminate_strength: f32,

    /// Автоматически обрезать прозрачные поля вокруг спрайта
    pub auto_crop: bool,

    /// Равномерный отступ (в пикселях) при включенном auto_crop
    pub padding: u32,
}

impl Default for ProcessingSettings {
    fn default() -> Self {
        Self {
            alpha_threshold: 15,
            feather_radius: 0.5,
            decontaminate_strength: 0.8,
            auto_crop: true,
            padding: 4,
        }
    }
}
