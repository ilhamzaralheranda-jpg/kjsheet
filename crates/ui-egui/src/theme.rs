//! Design tokens and fonts.
//!
//! Colours are our own, tuned to read like a modern desktop spreadsheet. Fonts come from egui's
//! bundled faces and the operating system at runtime: the UI uses the platform UI font, cells use
//! the best available match for the workbook font (Calibri/Carlito/Aptos/Arial…), and egui's
//! bundled Ubuntu/Hack/egui-icons and monochrome emoji faces are the last resort. A build with
//! `CRAFT_FONTS_DIR` also embeds the permitted OFL craft-fonts faces (barred Adobe/Source/Noto CJK
//! families never enter it, and a web build keeps only its explicit allowlist). Native builds opt
//! into craft-fonts' OFL LXGW Chinese face, so a host without a Han system face still draws Chinese
//! interface text; no font file is stored in this repo.
//!
//! Chrome tokens follow the "Kertas & Tinta" design (warm paper canvas, night-ink
//! chrome, turmeric accent) from Ilham's HTML design file: ink `#10141C`–`#E7EAEF`,
//! paper `#FFFEFB`–`#9C917A`, turmeric `#FEF8E8`–`#875706`, plus moss/clay/sea/ochre/plum
//! semantics, in light and dark. It replaces the earlier izs-green/Astryx visual
//! language (Astryx, MIT, stays credited in `ATTRIBUTION.md`); where the HTML's muted
//! ink would miss WCAG AA on the paper surfaces, the semantic text tokens step one
//! ink shade darker and the exact HTML value remains the faint/disabled token.
//!
//! Chrome colours belong in [`Tokens`], each with a light and a dark value; the sheet
//! follows the theme too (paper-50 in light, the dark surface in dark), while colours
//! a workbook itself sets (cell fills, explicit font colours, table styles) always
//! win over the theme. The
//! foreground/background pairs are listed in `contrast_tests`, which holds them to WCAG 2 (4.5:1
//! for text, 3:1 for glyphs) in both themes: a new token goes there too.

use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use egui::epaint::text::Blob;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};

mod font_fallback;
mod font_setup;

pub use font_fallback::symbol_face_installed;
#[cfg(test)]
use font_fallback::{
    Indic, PREFERRED_ARABIC, arabic, cjk_han_japanese, cjk_han_simplified, cjk_hangul, fallback_faces, hebrew, indic, lao, load_faces,
    preferred_file, symbols_more, thai,
};
#[cfg(all(test, unix, not(target_os = "macos")))]
use font_fallback::{covers_arabic, fontconfig_arabic, parse_fc_match};
use font_setup::pick;
pub use font_setup::{
    CELL, CELL_BOLD, CELL_BOLD_ITALIC, CELL_ITALIC, CraftFont, HanOrder, MATH, MATH_BOLD, MATH_ITALIC, MONO, SERIF, UI, UI_BOLD, available_text,
    cell_family, cell_text_width, chinese_font_loaded, craft_font_scripts, craft_fonts_cover, craft_fonts_loaded, craft_fonts_required,
    font_definitions, font_definitions_for_language, font_definitions_with, pinned_font_definitions, symbol_fallback, ui_bold, ui_font,
};
#[cfg(test)]
use font_setup::{candidates, craft_font_faces, font_definitions_impl, try_load};
#[cfg(test)]
pub(crate) use font_setup::{drop_unparseable_fonts, font_parses};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub window: Color32,
    pub ribbon: Color32,
    pub ribbon_border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub accent_dark: Color32,
    pub accent_soft: Color32,
    /// Kunyit (amber-400): primary buttons and the loading progress bar.
    pub brand: Color32,
    pub brand_dark: Color32,
    pub brand_soft: Color32,
    pub on_brand: Color32,
    /// The ink chrome band behind the title bar and tab strip (flat in the design;
    /// kept as two stops for the gradient helper).
    pub chrome_grad_top: Color32,
    pub chrome_grad_bottom: Color32,
    /// The thin kunyit gradient strip over dialogs (amber-400 fading to paper-300).
    pub chrome_accent_a: Color32,
    pub chrome_accent_b: Color32,
    /// Ribbon tabs on the ink strip: the active tab takes the ribbon surface and merges into it.
    pub tab_active_bg: Color32,
    pub tab_active_text: Color32,
    pub tab_active_border: Color32,
    pub tab_hover_bg: Color32,
    /// Ribbon group cards inside the ribbon card, and their caption label.
    pub group_bg: Color32,
    pub group_border: Color32,
    pub group_label: Color32,
    /// Ribbon command states: paper hover, amber-50 switched-on fill with amber-200 border.
    pub cmd_hover: Color32,
    pub cmd_pressed: Color32,
    pub cmd_on_bg: Color32,
    pub cmd_on_border: Color32,
    /// Keyboard focus ring on chrome controls (accent-ink amber-600).
    pub focus_ring: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub separator: Color32,
    pub grid_bg: Color32,
    /// Behind the pages in Page Layout view.
    pub desk: Color32,
    pub gridline: Color32,
    /// Normal view's dashed page breaks.
    pub page_break: Color32,
    pub header_bg: Color32,
    pub header_text: Color32,
    pub header_line: Color32,
    pub header_sel_bg: Color32,
    pub header_sel_text: Color32,
    pub header_all_bg: Color32,
    pub sel_fill: Color32,
    /// The selection tint painted over cells: alpha kunyit that composites to
    /// about `sel_fill` on the sheet, so cell text stays readable under it.
    pub sel_tint: Color32,
    /// The tint over the active cell's row (File ▸ Options ▸ General).
    pub active_row: Color32,
    pub sel_border: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub tab_bar: Color32,
    pub tab_active: Color32,
    pub status_bar: Color32,
    pub cell_text: Color32,
    pub menu_bg: Color32,
    pub shadow: Color32,
    /// Kertas & Tinta surfaces: the dark ink chrome band (title bar + tab strip),
    /// its raised variant, and the text drawn on it.
    pub chrome: Color32,
    pub chrome2: Color32,
    pub on_chrome: Color32,
    pub on_chrome_muted: Color32,
    /// Sunken surface (rail, inspector, headers, status bar) and raised surface
    /// (inputs, menus, dialogs, active sheet tab).
    pub sunken: Color32,
    pub raised: Color32,
    pub line_soft: Color32,
    pub text_strong: Color32,
    pub text_faint: Color32,
    /// Turmeric as a glyph/border (`accent_ink`, amber-600) and as text
    /// (`accent_text`, amber-700); `accent` itself is the text-safe value.
    pub accent_ink: Color32,
    pub accent_text: Color32,
    /// amber-100 fill and amber-200 border (selected headers, focus ring halo).
    pub amber_soft: Color32,
    pub amber_border: Color32,
    /// The subtle zebra row tint, painted only where a cell has no fill of its own.
    pub zebra: Color32,
    /// Data-type text colours, used only when the workbook sets no font colour.
    pub t_teks: Color32,
    pub t_angka: Color32,
    pub t_rupiah: Color32,
    pub t_tanggal: Color32,
    pub t_status: Color32,
    /// Semantic tint pairs (badge/note backgrounds and their text).
    pub moss_bg: Color32,
    pub moss_border: Color32,
    pub moss_text: Color32,
    pub clay_bg: Color32,
    pub clay_text: Color32,
    pub sea_bg: Color32,
    pub sea_text: Color32,
    pub ochre_bg: Color32,
    pub plum_bg: Color32,
    pub danger: Color32,
    /// Background error checking: the corner triangle, and the warning button's diamond and mark.
    pub error_check_green: Color32,
    pub warning_fill: Color32,
    pub warning_ink: Color32,
    /// Info-bar (notice strip) fills, by severity.
    pub notice_warn_bg: Color32,
    pub notice_warn_border: Color32,
    pub notice_info_bg: Color32,
    pub notice_info_border: Color32,
    /// Text and glyphs drawn on an `accent` fill (primary buttons, switched-on toggles).
    pub on_accent: Color32,
    /// The category palette, indexed by [`Cat`]: the coloured parts of icons, gallery highlights.
    pub cat: [Color32; 8],
    /// The page colour inside icons (documents, cells, clipboards).
    pub paper: Color32,
    /// Reference colours for formulas edited in the window-coloured formula bar.
    pub ref_colors: [Color32; 8],
    /// Reference colours on the sheet (outlines and the in-cell editor).
    pub sheet_ref_colors: [Color32; 8],
    /// Code colours in the code editor (and the window-coloured fields it sits in).
    pub syntax: Syntax,
    /// The message box warning disc and its glyph.
    pub warning: Color32,
    pub on_warning: Color32,
    /// Controls drawn on the sheet (filter and validation buttons, object handles).
    pub sheet_control_bg: Color32,
    pub sheet_control_border: Color32,
    pub sheet_control_text: Color32,
    /// A placeholder fill on the sheet (a picture that has not loaded), and a form slider's track.
    pub sheet_track: Color32,
    /// A form slider's thumb.
    pub sheet_thumb: Color32,
    /// A form button or spin arrow under the pointer, and pressed.
    pub sheet_control_hover: Color32,
    pub sheet_control_pressed: Color32,
    /// The filled part of a form slider's track (from the minimum to the thumb).
    pub sheet_fill: Color32,
    /// The ring around the form control that takes the arrow keys.
    pub sheet_focus: Color32,
    /// The macro recording dot (Record Macro, the status bar).
    pub recording: Color32,
    /// A breakpoint dot in the macro step editor's gutter.
    pub breakpoint: Color32,
    /// Macro overlays on the sheet (Check and debugging): the inputs, the cells the macro writes,
    /// the cells it would write over, and the current step's target. Sheet colours.
    pub sheet_macro_input: Color32,
    pub sheet_macro_footprint: Color32,
    pub sheet_macro_conflict: Color32,
    pub sheet_macro_target: Color32,
    /// The PY badge in the formula bar (Python mode) and its text.
    pub badge_py: Color32,
    pub on_badge: Color32,
    /// The PY tag on a Python cell and its text.
    pub sheet_py_tag: Color32,
    pub on_sheet_py_tag: Color32,
    /// Trace arrows on the sheet: precedents and dependents, and the links Trace Error follows
    /// between cells showing an error.
    pub sheet_trace_arrow: Color32,
    pub sheet_trace_error: Color32,
}

/// The eight category colours, in the order of [`Tokens::cat`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cat {
    Blue,
    Green,
    Orange,
    Red,
    Purple,
    Teal,
    Amber,
    Slate,
}

impl Cat {
    pub const ALL: [Cat; 8] = [Cat::Blue, Cat::Green, Cat::Orange, Cat::Red, Cat::Purple, Cat::Teal, Cat::Amber, Cat::Slate];
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}


/// Code colours for one background; plain text uses the surface's own text colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Syntax {
    pub keyword: Color32,
    pub string: Color32,
    pub number: Color32,
    pub comment: Color32,
    pub builtin: Color32,
}

const LIGHT_SYNTAX: Syntax =
    Syntax { keyword: rgb(0x15477A), string: rgb(0x8E2F1B), number: rgb(0x0A5B43), comment: rgb(0x48566F), builtin: rgb(0x6B4FA8) };
const DARK_SYNTAX: Syntax =
    Syntax { keyword: rgb(0x7FB2E8), string: rgb(0xE8A58F), number: rgb(0x5FCBA3), comment: rgb(0x9DA3AE), builtin: rgb(0xB9A2EC) };

impl Tokens {
    pub fn light() -> Tokens {
        Tokens::palette(false)
    }

    pub fn dark() -> Tokens {
        Tokens::palette(true)
    }

    /// One palette for both modes: each colour is written once, with its light and dark values.
    fn palette(dark: bool) -> Tokens {
        // Kertas & Tinta primitives (HTML :root / [data-theme=dark]).
        // ink: 950 #10141C 900 #181E2A 800 #232B3A 700 #323E54 600 #48566F 500 #66748C 400 #8B97AB
        // paper: 50 #FFFEFB 100 #FBF8F1 200 #F4F0E6 300 #EAE3D5 400 #DAD1BF 500 #C4B9A2
        // amber: 50 #FEF8E8 100 #FDEFC6 200 #FBE08E 300 #F7CC57 400 #F0B429 500 #DF9E10 600 #B57908 700 #875706
        Tokens {
            dark,
            window: pick(dark, rgb(0xF4F0E6), rgb(0x11141B)), // bg-app paper-200
            ribbon: pick(dark, rgb(0xFFFEFB), rgb(0x1A1F29)), // bg-surface paper-50
            ribbon_border: pick(dark, rgb(0xDAD1BF), rgb(0x2B313E)), // line paper-400
            text: pick(dark, rgb(0x232B3A), rgb(0xE6E2D8)), // ink-800
            // HTML text-muted is ink-500; on paper-200 that is 4.15:1, so the
            // semantic token steps to ink-600 (ink-500 stays as text_faint).
            text_dim: pick(dark, rgb(0x48566F), rgb(0x9DA3AE)),
            text_disabled: pick(dark, rgb(0x8B97AB), rgb(0x6B7282)), // ink-400 / dark text-faint
            accent: pick(dark, rgb(0x875706), rgb(0xF7CC57)), // accent-text amber-700 / amber-300
            accent_dark: pick(dark, rgb(0x875706), rgb(0xF0B429)),
            accent_soft: pick(dark, rgb(0xFDEFC6), rgb(0x3A3118)), // amber-100
            brand: rgb(0xF0B429), // kunyit amber-400, the primary-action fill
            brand_dark: rgb(0xF7CC57), // amber-300, its hover/pressed fill
            brand_soft: pick(dark, rgb(0xFEF8E8), rgb(0x2B2616)), // amber-50
            on_brand: rgb(0x10141C), // ink-950 text on kunyit
            chrome_grad_top: pick(dark, rgb(0x181E2A), rgb(0x0C0F15)), // bg-chrome ink-900
            chrome_grad_bottom: pick(dark, rgb(0x181E2A), rgb(0x0C0F15)),
            chrome_accent_a: rgb(0xF0B429),
            chrome_accent_b: pick(dark, rgb(0xEAE3D5), rgb(0x3C4556)), // modal strip fades to paper-300
            tab_active_bg: pick(dark, rgb(0xFFFEFB), rgb(0x1A1F29)), // active tab merges into the ribbon surface
            tab_active_text: pick(dark, rgb(0x10141C), rgb(0xF6F3EC)),
            tab_active_border: rgb(0xF0B429), // inset kunyit line over the active tab
            tab_hover_bg: pick(dark, rgb(0x232B3A), rgb(0x161B25)), // bg-chrome-2 ink-800
            group_bg: pick(dark, rgb(0xFFFEFB), rgb(0x1A1F29)),
            group_border: pick(dark, rgb(0xEAE3D5), rgb(0x232936)), // line-soft paper-300
            group_label: pick(dark, rgb(0x66748C), rgb(0x8D95A6)),
            cmd_hover: pick(dark, rgb(0xFBF8F1), rgb(0x212734)), // hover paper-100
            cmd_pressed: pick(dark, rgb(0xFDEFC6), rgb(0x3A3118)),
            cmd_on_bg: pick(dark, rgb(0xFEF8E8), rgb(0x2B2616)), // active amber-50
            cmd_on_border: pick(dark, rgb(0xFBE08E), rgb(0x6B5518)), // amber-200
            focus_ring: pick(dark, rgb(0xB57908), rgb(0xF7CC57)), // accent-ink amber-600
            hover: pick(dark, rgb(0xFBF8F1), rgb(0x212734)),
            pressed: pick(dark, rgb(0xFDEFC6), rgb(0x2A2A22)),
            separator: pick(dark, rgb(0xDAD1BF), rgb(0x2B313E)),
            grid_bg: pick(dark, rgb(0xFFFEFB), rgb(0x1A1F29)), // sheet surface paper-50
            desk: pick(dark, rgb(0xEAE3D5), rgb(0x0C0F15)),
            gridline: pick(dark, rgb(0xEAE3D5), rgb(0x232936)), // line-soft
            page_break: pick(dark, rgb(0x66748C), rgb(0x8D95A6)),
            header_bg: pick(dark, rgb(0xFBF8F1), rgb(0x151922)), // bg-sunken paper-100
            header_text: pick(dark, rgb(0x48566F), rgb(0x9DA3AE)),
            header_line: pick(dark, rgb(0xDAD1BF), rgb(0x2B313E)),
            header_sel_bg: pick(dark, rgb(0xFDEFC6), rgb(0x3A3118)), // amber-100
            header_sel_text: pick(dark, rgb(0x10141C), rgb(0xF6F3EC)),
            header_all_bg: pick(dark, rgb(0xFBE08E), rgb(0x4A3D1C)), // amber-200
            sel_fill: pick(dark, rgb(0xFDF0CC), rgb(0x39301A)),
            sel_tint: pick(
                dark,
                Color32::from_rgba_unmultiplied(0xF0, 0xB4, 0x29, 51),
                Color32::from_rgba_unmultiplied(0xF0, 0xB4, 0x29, 36),
            ),
            active_row: pick(
                dark,
                Color32::from_rgba_unmultiplied(0xF0, 0xB4, 0x29, 0x24),
                Color32::from_rgba_unmultiplied(0xF0, 0xB4, 0x29, 0x2E),
            ),
            sel_border: pick(dark, rgb(0xB57908), rgb(0xF0B429)), // sel-line amber-500, stepped to amber-600 for 3:1 on paper
            input_bg: pick(dark, Color32::WHITE, rgb(0x212734)), // bg-raised
            input_border: pick(dark, rgb(0xC4B9A2), rgb(0x4A5468)), // line-strong paper-500; dark raised for 3:1
            tab_bar: pick(dark, rgb(0xF4F0E6), rgb(0x11141B)), // sheet bar on bg-app
            tab_active: pick(dark, Color32::WHITE, rgb(0x212734)), // raised pill
            status_bar: pick(dark, rgb(0xFBF8F1), rgb(0x151922)), // sunken
            cell_text: pick(dark, rgb(0x323E54), rgb(0xC9CFDA)), // t-teks ink-700
            menu_bg: pick(dark, Color32::WHITE, rgb(0x212734)), // raised
            shadow: pick(dark, Color32::from_rgba_unmultiplied(0x10, 0x14, 0x1C, 46), Color32::from_black_alpha(140)),
            chrome: pick(dark, rgb(0x181E2A), rgb(0x0C0F15)),
            chrome2: pick(dark, rgb(0x232B3A), rgb(0x161B25)),
            on_chrome: pick(dark, rgb(0xE8E6E0), rgb(0xE6E2D8)),
            on_chrome_muted: pick(dark, rgb(0x98A1B2), rgb(0x8D95A6)),
            sunken: pick(dark, rgb(0xFBF8F1), rgb(0x151922)),
            raised: pick(dark, Color32::WHITE, rgb(0x212734)),
            line_soft: pick(dark, rgb(0xEAE3D5), rgb(0x232936)),
            text_strong: pick(dark, rgb(0x10141C), rgb(0xF6F3EC)),
            text_faint: pick(dark, rgb(0x626F87), rgb(0x8D95A6)), // ink-500 darkened a step: 4.5:1 on sunken
            accent_ink: pick(dark, rgb(0xB57908), rgb(0xF7CC57)),
            accent_text: pick(dark, rgb(0x875706), rgb(0xF7CC57)),
            amber_soft: pick(dark, rgb(0xFDEFC6), rgb(0x3A3118)),
            amber_border: pick(dark, rgb(0xFBE08E), rgb(0x57481F)), // amber-200; dark derivative (design doc 3.3)
            zebra: pick(dark, rgb(0xFBF8F1), rgb(0x1D222C)),
            t_teks: pick(dark, rgb(0x323E54), rgb(0xC9CFDA)),
            t_angka: pick(dark, rgb(0x1D5E9E), rgb(0x7FB2E8)), // sea-500
            t_rupiah: pick(dark, rgb(0x0E7C5A), rgb(0x5FCBA3)), // moss-500
            t_tanggal: pick(dark, rgb(0x8F5A12), rgb(0xE3B872)), // ochre-600
            t_status: pick(dark, rgb(0x6B4FA8), rgb(0xB9A2EC)), // plum-500
            moss_bg: pick(dark, rgb(0xEAF5F0), rgb(0x16281F)),
            moss_border: pick(dark, rgb(0xCFE8DD), rgb(0x1D3529)),
            moss_text: pick(dark, rgb(0x0A5B43), rgb(0x5FCBA3)),
            clay_bg: pick(dark, rgb(0xFBEFE9), rgb(0x2E1C18)),
            clay_text: pick(dark, rgb(0x8E2F1B), rgb(0xE8A58F)),
            sea_bg: pick(dark, rgb(0xE9F1F8), rgb(0x16212E)),
            sea_text: pick(dark, rgb(0x15477A), rgb(0x7FB2E8)),
            ochre_bg: pick(dark, rgb(0xFAF1E0), rgb(0x2A2216)),
            plum_bg: pick(dark, rgb(0xF1ECF8), rgb(0x241E33)),
            danger: pick(dark, rgb(0x8E2F1B), rgb(0xE88B6F)), // clay-700 text (clay-500 fills keep the HTML value)
            error_check_green: pick(dark, rgb(0x0E7C5A), rgb(0x5FCBA3)),
            warning_fill: rgb(0xF0B429),
            warning_ink: rgb(0x10141C),
            notice_warn_bg: pick(dark, rgb(0xFEF8E8), rgb(0x2B2616)),
            notice_warn_border: pick(dark, rgb(0xFBE08E), rgb(0x6B5518)),
            notice_info_bg: pick(dark, rgb(0xE9F1F8), rgb(0x16212E)),
            notice_info_border: pick(dark, rgb(0xCFDFEE), rgb(0x1C2C3D)),
            on_accent: pick(dark, Color32::WHITE, rgb(0x10141C)),
            cat: pick(
                dark,
                [rgb(0x1D5E9E), rgb(0x0E7C5A), rgb(0x8F5A12), rgb(0xC0452B), rgb(0x6B4FA8), rgb(0x15477A), rgb(0x875706), rgb(0x48566F)],
                [rgb(0x7FB2E8), rgb(0x5FCBA3), rgb(0xE3B872), rgb(0xE88B6F), rgb(0xB9A2EC), rgb(0x9CC4E8), rgb(0xF7CC57), rgb(0x9DA3AE)],
            ),
            paper: pick(dark, Color32::WHITE, rgb(0x2B313E)),
            ref_colors: pick(
                dark,
                [rgb(0x1D5E9E), rgb(0xC0452B), rgb(0x6B4FA8), rgb(0x0E7C5A), rgb(0x8F5A12), rgb(0x16798A), rgb(0xA03A7C), rgb(0x875706)],
                [rgb(0x7FB2E8), rgb(0xE88B6F), rgb(0xB9A2EC), rgb(0x5FCBA3), rgb(0xE3B872), rgb(0x5CC9DA), rgb(0xE77FC4), rgb(0xF7CC57)],
            ),
            sheet_ref_colors: pick(
                dark,
                [rgb(0x1D5E9E), rgb(0xC0452B), rgb(0x6B4FA8), rgb(0x0E7C5A), rgb(0x8F5A12), rgb(0x16798A), rgb(0xA03A7C), rgb(0x875706)],
                [rgb(0x7FB2E8), rgb(0xE88B6F), rgb(0xB9A2EC), rgb(0x5FCBA3), rgb(0xE3B872), rgb(0x5CC9DA), rgb(0xE77FC4), rgb(0xF7CC57)],
            ),
            syntax: pick(dark, LIGHT_SYNTAX, DARK_SYNTAX),
            warning: rgb(0xF0B429),
            on_warning: rgb(0x10141C),
            sheet_control_bg: pick(dark, rgb(0xFBF8F1), rgb(0x151922)),
            sheet_control_border: pick(dark, rgb(0x9C917A), rgb(0x6B7282)), // paper-600: 3:1 on the sheet
            sheet_control_text: pick(dark, rgb(0x232B3A), rgb(0xE6E2D8)),
            sheet_track: pick(dark, rgb(0xEAE3D5), rgb(0x2B313E)),
            sheet_thumb: pick(dark, rgb(0x66748C), rgb(0x9DA3AE)),
            sheet_control_hover: pick(dark, rgb(0xF4F0E6), rgb(0x212734)),
            sheet_control_pressed: pick(dark, rgb(0xEAE3D5), rgb(0x2B313E)),
            sheet_fill: pick(dark, rgb(0xA66E07), rgb(0xF0B429)), // amber-600 darkened a step: 3:1 on the track
            sheet_focus: pick(dark, rgb(0xB57908), rgb(0xF7CC57)),
            recording: pick(dark, rgb(0xC0452B), rgb(0xE88B6F)),
            breakpoint: pick(dark, rgb(0xC0452B), rgb(0xE88B6F)),
            sheet_macro_input: pick(dark, rgb(0x1D5E9E), rgb(0x7FB2E8)),
            sheet_macro_footprint: pick(dark, rgb(0x0E7C5A), rgb(0x5FCBA3)),
            sheet_macro_conflict: pick(dark, rgb(0xC0452B), rgb(0xE88B6F)),
            sheet_macro_target: pick(dark, rgb(0x6B4FA8), rgb(0xB9A2EC)),
            badge_py: pick(dark, rgb(0x0A5B43), rgb(0x5FCBA3)),
            on_badge: pick(dark, Color32::WHITE, rgb(0x10141C)),
            sheet_py_tag: pick(dark, rgb(0x0A5B43), rgb(0x5FCBA3)),
            on_sheet_py_tag: pick(dark, Color32::WHITE, rgb(0x10141C)),
            sheet_trace_arrow: pick(dark, rgb(0x1D5E9E), rgb(0x7FB2E8)),
            sheet_trace_error: pick(dark, rgb(0xC0452B), rgb(0xE88B6F)),
        }
    }

    pub fn get(ctx: &egui::Context) -> Tokens {
        if ctx.global_style().visuals.dark_mode { Tokens::dark() } else { Tokens::light() }
    }

    /// The ring around a focused control on a popup or menu surface. The sheet's own focus colour
    /// is too dim on the dark popup (2.5:1), so this follows the theme's accent instead.
    pub fn popup_focus_ring(&self) -> Color32 {
        self.accent
    }

    /// Kertas & Tinta corner radii (px): r-xs 4, r-sm 6, r-md 9, r-lg 14, pill.
    pub const RADIUS_XS: f32 = 4.0;
    pub const RADIUS_INNER: f32 = 6.0;
    pub const RADIUS_ELEMENT: f32 = 9.0;
    pub const RADIUS_CONTAINER: f32 = 14.0;
    /// Control heights (px): small, medium (the design's 30px button), large (36px input).
    pub const CONTROL_SM: f32 = 28.0;
    pub const CONTROL_MD: f32 = 30.0;
    pub const CONTROL_LG: f32 = 36.0;

    /// The popover surface: r-lg radius, 1px line border, sh-3 shadow (one egui
    /// layer), 16px padding — one design language for filter popups and dialogs.
    pub fn popup_frame(&self, style: &egui::Style) -> egui::Frame {
        egui::Frame::popup(style)
            .fill(self.menu_bg)
            .stroke(Stroke::new(1.0, self.separator))
            .corner_radius(Self::RADIUS_CONTAINER)
            .inner_margin(egui::Margin::same(16))
    }

    /// The context-menu surface: same language, r-md radius, tighter 8px padding.
    pub fn menu_frame(&self, style: &egui::Style) -> egui::Frame {
        egui::Frame::popup(style)
            .fill(self.menu_bg)
            .stroke(Stroke::new(1.0, self.separator))
            .corner_radius(Self::RADIUS_ELEMENT)
            .inner_margin(egui::Margin::same(8))
    }

    /// A primary action button: kunyit fill, ink-950 text, r-sm radius, 30px.
    pub fn primary_button(&self, text: &str) -> egui::Button<'static> {
        egui::Button::new(egui::RichText::new(text.to_string()).color(self.on_brand).strong())
            .fill(self.brand)
            .stroke(Stroke::NONE)
            .corner_radius(Self::RADIUS_INNER)
            .min_size(egui::vec2(0.0, Self::CONTROL_MD))
    }

    /// A quiet secondary button: raised fill, line-strong border, r-sm radius.
    pub fn secondary_button(&self, text: &str) -> egui::Button<'static> {
        egui::Button::new(egui::RichText::new(text.to_string()).color(self.text_strong))
            .fill(self.raised)
            .stroke(Stroke::new(1.0, self.input_border))
            .corner_radius(Self::RADIUS_INNER)
            .min_size(egui::vec2(0.0, Self::CONTROL_MD))
    }

    /// A vertical two-stop gradient over `rect`: one 4-vertex
    /// mesh, so it costs nothing per frame beyond a single shape.
    pub fn gradient_v(&self, painter: &egui::Painter, rect: egui::Rect) {
        gradient(painter, rect, self.chrome_grad_top, self.chrome_grad_bottom, true);
    }

    /// The thin kunyit accent strip: a horizontal amber-to-paper gradient.
    pub fn accent_strip(&self, painter: &egui::Painter, rect: egui::Rect) {
        gradient(painter, rect, self.chrome_accent_a, self.chrome_accent_b, false);
    }

    /// One colour of the category palette.
    pub fn cat(&self, c: Cat) -> Color32 {
        self.cat.get(c as usize).copied().unwrap_or(self.text)
    }

    /// The reference colour for a formula's `index`-th reference, on the bar or on the sheet.
    pub fn ref_color(&self, index: usize, on_sheet: bool) -> Color32 {
        let set = if on_sheet { &self.sheet_ref_colors } else { &self.ref_colors };
        set.get(index % set.len()).copied().unwrap_or(self.text)
    }
}

/// One quad, `a` at the top (or left) and `b` at the bottom (or right).
pub(crate) fn gradient(painter: &egui::Painter, rect: egui::Rect, a: Color32, b: Color32, vertical: bool) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let (tl, tr, br, bl) = if vertical { (a, a, b, b) } else { (a, b, b, a) };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), tl);
    mesh.colored_vertex(rect.right_top(), tr);
    mesh.colored_vertex(rect.right_bottom(), br);
    mesh.colored_vertex(rect.left_bottom(), bl);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// WCAG 2 relative luminance of an opaque colour.
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG 2 contrast ratio between two opaque colours (1 to 21).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Installs light and dark Kertas & Tinta token visuals in both theme slots (widget fills,
/// strokes, radii, shadows, cursor), and sets spacing, text styles and the active theme.
pub fn apply(ctx: &egui::Context, dark: bool) {
    // Install both palettes before System can switch between the style slots.
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let dark = theme == egui::Theme::Dark;
        let t = if dark { Tokens::dark() } else { Tokens::light() };
        let mut v = if dark { Visuals::dark() } else { Visuals::light() };
        v.panel_fill = t.window;
        v.window_fill = t.menu_bg;
        v.extreme_bg_color = t.input_bg;
        v.selection.bg_fill = t.amber_soft;
        v.selection.stroke = Stroke::new(1.0, t.accent_ink);
        v.hyperlink_color = t.accent_text;
        // Widget states: raised fill, paper hover, amber pressed, line-strong
        // border, ink text in every state — what plain egui buttons, checkboxes,
        // radios, combo boxes and text edits draw with.
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.noninteractive.bg_fill = t.window;
        v.widgets.noninteractive.weak_bg_fill = t.window;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.separator);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.inactive.bg_fill = t.raised;
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, t.input_border);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.hovered.bg_fill = t.hover;
        v.widgets.hovered.weak_bg_fill = t.hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, t.input_border);
        v.widgets.active.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.active.bg_fill = t.pressed;
        v.widgets.active.weak_bg_fill = t.pressed;
        v.widgets.active.bg_stroke = Stroke::new(1.0, t.accent_ink);
        v.widgets.open.fg_stroke = Stroke::new(1.0, t.text);
        v.widgets.open.bg_fill = t.hover;
        v.widgets.open.weak_bg_fill = t.hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, t.input_border);
        // Radii: r-sm 6 controls, r-lg 14 windows, r-md 9 menus.
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = egui::CornerRadius::same(Tokens::RADIUS_INNER as u8);
            w.expansion = 0.0;
        }
        v.window_corner_radius = egui::CornerRadius::same(Tokens::RADIUS_CONTAINER as u8);
        v.menu_corner_radius = egui::CornerRadius::same(Tokens::RADIUS_ELEMENT as u8);
        v.window_stroke = Stroke::new(1.0, t.separator);
        // sh-2/sh-3 approximated in egui's single shadow layer (no backdrop blur).
        v.popup_shadow = egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: t.shadow };
        v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: t.shadow };
        v.text_cursor.stroke = Stroke::new(2.0, t.accent_ink);
        v.faint_bg_color = t.hover;
        v.code_bg_color = t.input_bg;
        v.warn_fg_color = t.danger;
        v.error_fg_color = t.danger;
        ctx.set_visuals_of(theme, v);
    }
    ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        // 4px spacing scale, kept dense for spreadsheet chrome.
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = Tokens::CONTROL_SM;
        s.spacing.menu_margin = egui::Margin::same(8);
        // Type scale from the design: 13.5 body, 12.5 button, 11.5 small, 18 heading.
        s.text_styles.insert(egui::TextStyle::Body, ui_font(13.5));
        s.text_styles.insert(egui::TextStyle::Button, ui_font(12.5));
        s.text_styles.insert(egui::TextStyle::Small, ui_font(11.5));
        s.text_styles.insert(egui::TextStyle::Heading, ui_bold(18.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::new(12.5, FontFamily::Name(MONO.into())));
    });
}

/// Model colour → egui colour.
pub fn color32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// The app mark drawn with the painter: a kunyit tile carrying the ink grid
/// glyph (the design's logo), readable from title-bar size up. `rect` is the tile.
pub fn logo(painter: &egui::Painter, rect: egui::Rect) {
    let t = Tokens::get(painter.ctx());
    painter.rect_filled(rect, rect.width() * 0.24, t.brand);
    let g = rect.shrink(rect.width() * 0.24);
    let ink = Stroke::new((rect.width() * 0.09).max(1.2), t.on_brand);
    painter.rect_stroke(g, rect.width() * 0.08, ink, egui::StrokeKind::Inside);
    let y = g.top() + g.height() * 0.38;
    painter.line_segment([egui::pos2(g.left(), y), egui::pos2(g.right(), y)], ink);
    let x = g.left() + g.width() * 0.38;
    painter.line_segment([egui::pos2(x, y), egui::pos2(x, g.bottom())], ink);
    // Filled square in the bottom-right cell: the selection handle's echo.
    let hs = rect.width() * 0.16;
    painter.rect_filled(
        egui::Rect::from_min_size(egui::pos2(g.right() - hs * 1.4, g.bottom() - hs * 1.4), egui::vec2(hs, hs)),
        1.0,
        t.on_brand,
    );
}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    /// Body text needs 4.5:1 (WCAG AA); glyphs, icons and other graphics need 3:1.
    const TEXT: f32 = 4.5;
    const GLYPH: f32 = 3.0;

    /// Every foreground/background pair the chrome draws: ribbon, popups, dialogs, panes, formula
    /// bar, status bar, plus the colours that sit on the sheet.
    fn pairs(t: &Tokens) -> Vec<(String, Color32, Color32, f32)> {
        let mut v: Vec<(String, Color32, Color32, f32)> = Vec::new();
        let mut add = |name: &str, fg: Color32, bg: Color32, min: f32| v.push((name.to_string(), fg, bg, min));
        let surfaces = [
            ("window", t.window),
            ("ribbon", t.ribbon),
            ("menu", t.menu_bg),
            ("input", t.input_bg),
            ("status bar", t.status_bar),
            ("tab bar", t.tab_bar),
            ("active tab", t.tab_active),
            ("hover", t.hover),
        ];
        for (name, bg) in surfaces {
            add(&format!("text on {name}"), t.text, bg, TEXT);
            add(&format!("dim text on {name}"), t.text_dim, bg, TEXT);
            add(&format!("accent glyph on {name}"), t.accent, bg, GLYPH);
            add(&format!("danger on {name}"), t.danger, bg, TEXT);
        }
        // The ink chrome band (title bar + tab strip): on-chrome text on chrome
        // and chrome-2, and the active tab merging into
        // the ribbon surface with its kunyit inset line.
        for (name, bg) in [("chrome", t.chrome), ("chrome-2", t.chrome2)] {
            add(&format!("on-chrome text on {name}"), t.on_chrome, bg, TEXT);
            add(&format!("on-chrome muted on {name}"), t.on_chrome_muted, bg, TEXT);
            add(&format!("kunyit glyph on {name}"), t.brand, bg, GLYPH);
        }
        add("active tab text", t.tab_active_text, t.tab_active_bg, TEXT);
        add("active tab kunyit inset on chrome", t.tab_active_border, t.chrome, GLYPH);
        add("group label on ribbon", t.group_label, t.group_bg, TEXT);
        // Ribbon command states and the rail/inspector surfaces.
        for (name, bg) in [
            ("command hover", t.cmd_hover),
            ("command pressed", t.cmd_pressed),
            ("command on", t.cmd_on_bg),
            ("sunken", t.sunken),
            ("raised", t.raised),
            ("zebra", t.zebra),
            ("selection fill", t.sel_fill),
        ] {
            add(&format!("text on {name}"), t.text, bg, TEXT);
            add(&format!("strong text on {name}"), t.text_strong, bg, TEXT);
            add(&format!("focus ring on {name}"), t.focus_ring, bg, GLYPH);
            for c in Cat::ALL {
                add(&format!("{c:?} icon colour on {name}"), t.cat(c), bg, GLYPH);
            }
        }
        add("faint label on ribbon", t.text_faint, t.ribbon, TEXT);
        add("faint label on sunken", t.text_faint, t.sunken, TEXT);
        add("accent text on amber-50", t.accent_text, t.brand_soft, TEXT);
        add("moss note text", t.moss_text, t.moss_bg, TEXT);
        add("clay badge text", t.clay_text, t.clay_bg, TEXT);
        add("sea badge text", t.sea_text, t.sea_bg, TEXT);
        for (name, c) in [
            ("t-teks", t.t_teks),
            ("t-angka", t.t_angka),
            ("t-rupiah", t.t_rupiah),
            ("t-tanggal", t.t_tanggal),
            ("t-status", t.t_status),
        ] {
            add(&format!("{name} on sheet"), c, t.grid_bg, TEXT);
            add(&format!("{name} on zebra"), c, t.zebra, TEXT);
            add(&format!("{name} on selection"), c, t.sel_fill, TEXT);
        }
        add("text on pressed", t.text, t.pressed, TEXT);
        add("accent text (File, contextual tabs) on window", t.accent, t.window, TEXT);
        for (name, bg) in [("ribbon", t.ribbon), ("menu", t.menu_bg), ("hover", t.hover), ("pressed", t.pressed)] {
            for c in Cat::ALL {
                add(&format!("{c:?} icon colour on {name}"), t.cat(c), bg, GLYPH);
            }
        }
        add("icon stroke on paper", t.text, t.paper, GLYPH);
        add("on_accent on accent", t.on_accent, t.accent, TEXT);
        add("on_brand on brand", t.on_brand, t.brand, TEXT);
        add("accent-ink glyph on menu", t.accent_ink, t.menu_bg, GLYPH);
        add("warning glyph", t.on_warning, t.warning, TEXT);
        add("notice text (warning)", t.text, t.notice_warn_bg, TEXT);
        add("notice text (info)", t.text, t.notice_info_bg, TEXT);
        add("header text", t.header_text, t.header_bg, TEXT);
        add("selected header text", t.header_sel_text, t.header_sel_bg, TEXT);
        for (i, c) in t.ref_colors.iter().enumerate() {
            add(&format!("formula bar reference {i}"), *c, t.input_bg, TEXT);
        }
        let s = t.syntax;
        for (name, c) in [("keyword", s.keyword), ("string", s.string), ("number", s.number), ("comment", s.comment), ("builtin", s.builtin)] {
            add(&format!("code {name} on input"), c, t.input_bg, TEXT);
        }
        // On the sheet.
        add("cell text", t.cell_text, t.grid_bg, TEXT);
        for (i, c) in t.sheet_ref_colors.iter().enumerate() {
            add(&format!("sheet reference {i}"), *c, t.grid_bg, TEXT);
        }
        add("selection border on sheet", t.sel_border, t.grid_bg, GLYPH);
        add("sheet control text", t.sheet_control_text, t.sheet_control_bg, TEXT);
        add("sheet control border on sheet", t.sheet_control_border, t.grid_bg, GLYPH);
        add("slider thumb on track", t.sheet_thumb, t.sheet_track, GLYPH);
        add("sheet control text on hover", t.sheet_control_text, t.sheet_control_hover, TEXT);
        add("sheet control text when pressed", t.sheet_control_text, t.sheet_control_pressed, TEXT);
        add("slider fill on sheet", t.sheet_fill, t.grid_bg, GLYPH);
        add("slider fill on track", t.sheet_fill, t.sheet_track, GLYPH);
        add("control focus ring on sheet", t.sheet_focus, t.grid_bg, GLYPH);
        for (name, bg) in [("menu", t.menu_bg), ("hover", t.hover), ("pressed", t.pressed)] {
            add(&format!("popup control focus ring on {name}"), t.popup_focus_ring(), bg, GLYPH);
        }
        add("recording dot on ribbon", t.recording, t.ribbon, GLYPH);
        add("recording dot on status bar", t.recording, t.status_bar, GLYPH);
        for (name, c) in [
            ("macro input", t.sheet_macro_input),
            ("macro footprint", t.sheet_macro_footprint),
            ("macro conflict", t.sheet_macro_conflict),
            ("macro target", t.sheet_macro_target),
        ] {
            add(&format!("{name} outline on sheet"), c, t.grid_bg, GLYPH);
        }
        add("trace arrow on sheet", t.sheet_trace_arrow, t.grid_bg, GLYPH);
        add("trace error arrow on sheet", t.sheet_trace_error, t.grid_bg, GLYPH);
        // The macro step editor: breakpoint dots in the gutter, error markers, the current step.
        add("breakpoint on window", t.breakpoint, t.window, GLYPH);
        add("breakpoint on current step", t.breakpoint, t.accent_soft, GLYPH);
        add("text on current step", t.text, t.accent_soft, TEXT);
        add("current step arrow", t.accent, t.accent_soft, GLYPH);
        add("error marker on window", t.danger, t.window, GLYPH);
        add("PY badge text", t.on_badge, t.badge_py, TEXT);
        add("PY badge on window", t.badge_py, t.window, GLYPH);
        add("PY badge on input", t.badge_py, t.input_bg, GLYPH);
        add("PY tag text", t.on_sheet_py_tag, t.sheet_py_tag, TEXT);
        add("PY tag on sheet", t.sheet_py_tag, t.grid_bg, GLYPH);
        v
    }

    #[test]
    fn token_pairs_meet_wcag_contrast_in_both_themes() {
        let mut failures = Vec::new();
        for t in [Tokens::light(), Tokens::dark()] {
            for (name, fg, bg, min) in pairs(&t) {
                let ratio = contrast(fg, bg);
                if ratio < min {
                    failures.push(format!("{} theme: {name} is {ratio:.2}:1, needs {min}:1", if t.dark { "dark" } else { "light" }));
                }
            }
        }
        assert!(failures.is_empty(), "contrast failures:\n{}", failures.join("\n"));
    }

    #[test]
    fn contrast_matches_wcag_reference_values() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
        // #767676 on white is the classic 4.54:1 grey.
        assert!((contrast(rgb(0x767676), Color32::WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn sheet_follows_the_theme_and_brand_is_kunyit_in_both() {
        let (l, d) = (Tokens::light(), Tokens::dark());
        // The sheet is paper-50 in light and the dark surface in dark; the
        // kunyit primary and its ink text are the same in both themes.
        assert_ne!(l.grid_bg, d.grid_bg);
        assert_ne!(l.cell_text, d.cell_text);
        assert_eq!(l.brand, d.brand);
        assert_eq!(l.on_brand, d.on_brand);
        assert_eq!(l.chrome, rgb(0x181E2A));
        assert_eq!(d.chrome, rgb(0x0C0F15));
        for c in Cat::ALL {
            assert_ne!(l.cat(c), d.cat(c), "{c:?} has a dark-mode value of its own");
        }
    }
}
