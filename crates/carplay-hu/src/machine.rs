//! What the CarPlay half is told about the machine it runs on.
//!
//! Nothing here is read from `/etc` or from the device tree: the program that
//! owns the board reads those and hands the values over. The two radio names
//! are the settings file's; the rest are properties of the machine.

use std::path::PathBuf;

/// The panel's diagonal when the settings file does not name one: 12.3 inches,
/// which is what the wide panels these head units carry work out to.
pub const DEFAULT_PHYSICAL_INCH: f32 = 12.3;

/// The percent the size reported to the phone is scaled by when the settings
/// file does not pick one. 100% is the panel's own size.
pub const DEFAULT_SCREEN_SCALE: u32 = 100;

/// What the phone is told the panel is: its diagonal, and the percent the
/// reported size is scaled by.
///
/// The phone turns millimetres back into a dpi, and the dpi is what decides how
/// large the picture is drawn: a **smaller** panel at the same pixel count is a
/// finer one, so the same UI takes more pixels and lands bigger on the screen.
/// That is the direction the scale goes — 150% tells the phone the panel is a
/// third smaller, which is the same picture drawn half again as large, the way
/// a desktop's dpi setting works at a fixed resolution. A larger size would be
/// the opposite: a coarser panel and a picture shrunk into the corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physical {
    pub diagonal_inch: f32,
    pub scale: u32,
}

impl Default for Physical {
    fn default() -> Self {
        Self {
            diagonal_inch: DEFAULT_PHYSICAL_INCH,
            scale: DEFAULT_SCREEN_SCALE,
        }
    }
}

impl Physical {
    /// A canvas of `width`×`height` pixels on this panel, in millimetres.
    ///
    /// The diagonal is split by the aspect ratio rather than taken per axis:
    /// nothing in the protocol carries a size, so this is the only place the
    /// two numbers meet. Rounded to whole millimetres, which is the unit the
    /// answer carries.
    pub fn millimetres(&self, width: u32, height: u32) -> (u32, u32) {
        if width == 0 || height == 0 {
            return (0, 0);
        }
        // A zero or a nonsense diagonal is read as the default rather than
        // dividing by it: asking for a physical size of nothing is not a size.
        let diagonal_inch = match self.diagonal_inch {
            inch if inch.is_finite() && inch > 0.0 => f64::from(inch),
            _ => f64::from(DEFAULT_PHYSICAL_INCH),
        };
        // Divided rather than multiplied: a percent larger is a panel that much
        // smaller, which is a higher dpi and a picture that much bigger.
        let scale = self.scale.clamp(1, 1000) as f64 / 100.0;
        let diagonal_px = (f64::from(width).powi(2) + f64::from(height).powi(2)).sqrt();
        let per_pixel = diagonal_inch * 25.4 / diagonal_px / scale;
        let millimetres = |pixels: u32| (f64::from(pixels) * per_pixel).round() as u32;
        (millimetres(width), millimetres(height))
    }
}

/// Everything the CarPlay half is told about the machine.
pub struct Machine {
    /// The interface the access point runs on, which decides whose link-local
    /// address the phone is told to come back to.
    pub wifi_iface: String,
    /// Linux only: the Bluetooth adapter, as BlueZ names it.
    pub bt_adapter: String,
    /// The name the accessory goes by: the machine's hostname.
    pub name: String,
    /// The board's maker, from the device tree.
    pub vendor: String,
    /// The Bluetooth controller's own address.
    pub bt_address: String,
    /// Where the firmware installs the credentials and the pairing record.
    pub data_dir: PathBuf,
}

impl Default for Machine {
    /// What a machine that cannot say anything about itself reports.
    fn default() -> Self {
        Self {
            wifi_iface: "wlan0".to_string(),
            bt_adapter: "hci0".to_string(),
            name: "cp2cl".to_string(),
            vendor: "Unknown".to_string(),
            bt_address: "00:11:22:33:44:55".to_string(),
            data_dir: PathBuf::new(),
        }
    }
}
