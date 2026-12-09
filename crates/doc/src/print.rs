//! Print page and operator nudge values: millimetres at the UI boundary, document points in the model.
//!
//! This module is deliberately thin: artboards and `DocSetup.bleed` stay the canvas/document source
//! of truth. A `PrintPage` is a print-facing view that converts to and from those point values and
//! carries the local media presets. It does not write millimetres into the document.

use super::{Artboard, Deserialize, DocSetup, Rect, Serialize};
use crate::units::Unit;

/// The two page orientations an operator chooses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageOrientation {
    #[default]
    Portrait,
    Landscape,
}

/// A printable area inside the media, in millimetres from the media's top-left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PrintAreaMm {
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
}

impl PrintAreaMm {
    pub const fn full(width_mm: f64, height_mm: f64) -> Self {
        Self { x_mm: 0.0, y_mm: 0.0, width_mm, height_mm }
    }

    /// The area in document points.
    pub fn rect_pt(self) -> Rect {
        let x = Unit::Millimeters.to_pt(self.x_mm);
        let y = Unit::Millimeters.to_pt(self.y_mm);
        Rect::new(x, y, x + Unit::Millimeters.to_pt(self.width_mm), y + Unit::Millimeters.to_pt(self.height_mm))
    }
}

/// A print page: media size, orientation, bleed and the effective print area.
///
/// `width_mm`/`height_mm` are the oriented media dimensions. The effective area is kept separate
/// because large-format printers may have non-printable margins; a preset that does not specify one
/// defaults to the full media (the source did not give an A3+ effective-area value).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintPage {
    pub width_mm: f64,
    pub height_mm: f64,
    pub orientation: PageOrientation,
    pub bleed_mm: f64,
    pub effective_area: PrintAreaMm,
}

impl PrintPage {
    pub fn new(width_mm: f64, height_mm: f64, orientation: PageOrientation, bleed_mm: f64) -> Self {
        Self { width_mm, height_mm, orientation, bleed_mm, effective_area: PrintAreaMm::full(width_mm, height_mm) }
    }

    pub fn with_effective_area(mut self, area: PrintAreaMm) -> Self {
        self.effective_area = area;
        self
    }

    /// Read a page from the document's artboard and bleed (the canvas stays authoritative).
    pub fn from_artboard(artboard: &Artboard, setup: &DocSetup) -> Self {
        let width_mm = Unit::Millimeters.from_pt(artboard.rect.width());
        let height_mm = Unit::Millimeters.from_pt(artboard.rect.height());
        let bleed_pt = setup.bleed.iter().copied().fold(0.0_f64, f64::max);
        let orientation = if width_mm > height_mm { PageOrientation::Landscape } else { PageOrientation::Portrait };
        Self::new(width_mm, height_mm, orientation, Unit::Millimeters.from_pt(bleed_pt))
    }

    /// The media rectangle in document points, at the document origin.
    pub fn media_rect_pt(&self) -> Rect {
        Rect::new(0.0, 0.0, Unit::Millimeters.to_pt(self.width_mm), Unit::Millimeters.to_pt(self.height_mm))
    }

    /// The bleed in document points, the same on all four sides for this print-facing value.
    pub fn bleed_pt(&self) -> [f64; 4] {
        [Unit::Millimeters.to_pt(self.bleed_mm); 4]
    }

    /// The effective print area in document points.
    pub fn effective_area_pt(&self) -> Rect {
        self.effective_area.rect_pt()
    }

    /// Turn the page, keeping the same media size. Width and height swap.
    pub fn set_orientation(&mut self, orientation: PageOrientation) {
        if orientation != self.orientation {
            let old_height = self.height_mm;
            let area = self.effective_area;
            std::mem::swap(&mut self.width_mm, &mut self.height_mm);
            self.effective_area =
                PrintAreaMm { x_mm: old_height - (area.y_mm + area.height_mm), y_mm: area.x_mm, width_mm: area.height_mm, height_mm: area.width_mm };
            self.orientation = orientation;
        }
    }
}

/// Local media presets for print operators. The sizes are media sizes in millimetres; bleed and the
/// effective area remain configurable on the page. A3+ has no effective-area value in the source,
/// so it defaults to the full media and is kept as a separate value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaPreset {
    A3Plus,
    BusinessCard,
    XBanner,
    RollUp,
}

impl MediaPreset {
    pub const ALL: [MediaPreset; 4] = [MediaPreset::A3Plus, MediaPreset::BusinessCard, MediaPreset::XBanner, MediaPreset::RollUp];

    pub const fn id(self) -> &'static str {
        match self {
            MediaPreset::A3Plus => "a3-plus",
            MediaPreset::BusinessCard => "business-card",
            MediaPreset::XBanner => "x-banner",
            MediaPreset::RollUp => "roll-up",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            MediaPreset::A3Plus => "A3+",
            MediaPreset::BusinessCard => "Kartu Nama",
            MediaPreset::XBanner => "X-Banner",
            MediaPreset::RollUp => "Roll-Up",
        }
    }

    pub const fn page(self) -> PrintPage {
        match self {
            MediaPreset::A3Plus => PrintPage {
                width_mm: 320.0,
                height_mm: 480.0,
                orientation: PageOrientation::Portrait,
                bleed_mm: 0.0,
                effective_area: PrintAreaMm::full(320.0, 480.0),
            },
            MediaPreset::BusinessCard => PrintPage {
                width_mm: 90.0,
                height_mm: 55.0,
                orientation: PageOrientation::Landscape,
                bleed_mm: 0.0,
                effective_area: PrintAreaMm::full(90.0, 55.0),
            },
            MediaPreset::XBanner => PrintPage {
                width_mm: 600.0,
                height_mm: 1600.0,
                orientation: PageOrientation::Portrait,
                bleed_mm: 0.0,
                effective_area: PrintAreaMm::full(600.0, 1600.0),
            },
            MediaPreset::RollUp => PrintPage {
                width_mm: 850.0,
                height_mm: 2000.0,
                orientation: PageOrientation::Portrait,
                bleed_mm: 0.0,
                effective_area: PrintAreaMm::full(850.0, 2000.0),
            },
        }
    }
}

/// Operator nudge setting in millimetres. Arrow = 1x, Shift = 10x, Ctrl/Cmd = 1/10; all values
/// convert to document points only when the command runs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NudgeSettings {
    pub step_mm: f64,
    pub shift_multiplier: f64,
    pub fine_divisor: f64,
}

impl Default for NudgeSettings {
    fn default() -> Self {
        Self { step_mm: 1.0, shift_multiplier: 10.0, fine_divisor: 10.0 }
    }
}

impl NudgeSettings {
    /// Read the existing point-based preference (General › Keyboard Increment) as a millimetre
    /// setting for the operator UI.
    pub fn from_points(step_pt: f64) -> Self {
        Self { step_mm: Unit::Millimeters.from_pt(step_pt), ..Self::default() }
    }

    pub fn step_points(&self, shift: bool, fine: bool) -> f64 {
        let mut step = self.step_mm * Unit::Millimeters.points();
        if shift {
            step *= self.shift_multiplier;
        }
        if fine {
            step /= self.fine_divisor;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::{cm_to_points, mm_to_points, points_to_cm, points_to_mm};

    #[test]
    fn millimetres_and_centimetres_round_trip_without_changing_the_model() {
        assert!((mm_to_points(25.4) - 72.0).abs() < 1e-12);
        assert!((cm_to_points(2.54) - 72.0).abs() < 1e-12);
        assert!((points_to_mm(72.0) - 25.4).abs() < 1e-12);
        assert!((points_to_cm(72.0) - 2.54).abs() < 1e-12);
        for mm in [0.1, 1.0, 55.0, 90.0, 320.0, 480.0, 1600.0, 2000.0] {
            let back = points_to_mm(mm_to_points(mm));
            assert!((back - mm).abs() < 1e-9, "{mm} -> {back}");
        }
    }

    #[test]
    fn local_media_presets_keep_the_supplied_media_sizes_and_a_separate_effective_area() {
        let a3 = MediaPreset::A3Plus.page();
        assert_eq!((a3.width_mm, a3.height_mm), (320.0, 480.0));
        assert_eq!(a3.effective_area, PrintAreaMm::full(320.0, 480.0));
        assert_eq!(MediaPreset::BusinessCard.page().width_mm, 90.0);
        assert_eq!(MediaPreset::BusinessCard.page().height_mm, 55.0);
        assert_eq!(MediaPreset::XBanner.page().width_mm, 600.0);
        assert_eq!(MediaPreset::XBanner.page().height_mm, 1600.0);
        assert_eq!(MediaPreset::RollUp.page().width_mm, 850.0);
        assert_eq!(MediaPreset::RollUp.page().height_mm, 2000.0);
        assert_eq!(MediaPreset::ALL.map(MediaPreset::id), ["a3-plus", "business-card", "x-banner", "roll-up"]);
    }

    #[test]
    fn page_rects_are_converted_to_document_points_and_orientation_swaps_the_media() {
        let mut page = PrintPage::new(320.0, 480.0, PageOrientation::Portrait, 3.0);
        let rect = page.media_rect_pt();
        assert!((rect.width() - mm_to_points(320.0)).abs() < 1e-9);
        assert!((rect.height() - mm_to_points(480.0)).abs() < 1e-9);
        assert!((page.bleed_pt()[0] - mm_to_points(3.0)).abs() < 1e-9);
        page.effective_area = PrintAreaMm { x_mm: 5.0, y_mm: 7.0, width_mm: 300.0, height_mm: 460.0 };
        let area_pt = page.effective_area_pt();
        assert!((area_pt.x0 - mm_to_points(5.0)).abs() < 1e-9);
        assert!((area_pt.y0 - mm_to_points(7.0)).abs() < 1e-9);
        assert!((area_pt.width() - mm_to_points(300.0)).abs() < 1e-9);
        page.set_orientation(PageOrientation::Landscape);
        assert_eq!((page.width_mm, page.height_mm), (480.0, 320.0));
        assert_eq!(page.effective_area, PrintAreaMm { x_mm: 13.0, y_mm: 5.0, width_mm: 460.0, height_mm: 300.0 });
        page.set_orientation(PageOrientation::Portrait);
        assert_eq!(page.effective_area, PrintAreaMm { x_mm: 15.0, y_mm: 13.0, width_mm: 300.0, height_mm: 460.0 });
    }

    #[test]
    fn nudge_settings_are_one_millimetre_ten_times_with_shift_and_a_tenth_with_ctrl() {
        let n = NudgeSettings::default();
        assert!((n.step_points(false, false) - mm_to_points(1.0)).abs() < 1e-12);
        assert!((n.step_points(true, false) - mm_to_points(10.0)).abs() < 1e-12);
        assert!((n.step_points(false, true) - mm_to_points(0.1)).abs() < 1e-12);
        assert!((n.step_points(true, true) - mm_to_points(1.0)).abs() < 1e-12);
        let from_pref = NudgeSettings::from_points(mm_to_points(2.0));
        assert!((from_pref.step_mm - 2.0).abs() < 1e-12);
    }
}
