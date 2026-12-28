use mako_core::{Locale, ThemeId};

/// Localized strings owned exclusively by `mako-calculator`.
#[derive(Debug, Clone, Copy)]
pub struct Strings {
    pub app_title: &'static str,
    pub history_title: &'static str,
    pub history_empty: &'static str,
    pub clear_history: &'static str,
    pub mode_basic: &'static str,
    pub mode_scientific: &'static str,
    pub menu_copy: &'static str,
    pub menu_paste: &'static str,
    pub menu_toggle_mode: &'static str,
    pub menu_toggle_history: &'static str,
    pub menu_switch_theme: &'static str,
    pub menu_toggle_color_mode: &'static str,
    pub theme_golden_gate: &'static str,
    pub theme_macos_10: &'static str,
    pub error_label: &'static str,
    pub key_clear: &'static str,
    pub key_all_clear: &'static str,
}

pub const EN_US: Strings = Strings {
    app_title: "Calculator",
    history_title: "History",
    history_empty: "No calculations yet",
    clear_history: "Clear",
    mode_basic: "Basic",
    mode_scientific: "Scientific",
    menu_copy: "Copy Result",
    menu_paste: "Paste",
    menu_toggle_mode: "Toggle Scientific Mode",
    menu_toggle_history: "Toggle History Sidebar",
    menu_switch_theme: "Switch Era (Golden Gate / macOS 10)",
    menu_toggle_color_mode: "Toggle Light / Dark",
    theme_golden_gate: "Golden Gate",
    theme_macos_10: "macOS 10",
    error_label: "Error",
    key_clear: "C",
    key_all_clear: "AC",
};

pub const PT_BR: Strings = Strings {
    app_title: "Calculadora",
    history_title: "Histórico",
    history_empty: "Nenhum cálculo ainda",
    clear_history: "Limpar",
    mode_basic: "Básica",
    mode_scientific: "Científica",
    menu_copy: "Copiar Resultado",
    menu_paste: "Colar",
    menu_toggle_mode: "Alternar Modo Científico",
    menu_toggle_history: "Alternar Painel de Histórico",
    menu_switch_theme: "Trocar Era (Golden Gate / macOS 10)",
    menu_toggle_color_mode: "Alternar Claro / Escuro",
    theme_golden_gate: "Golden Gate",
    theme_macos_10: "macOS 10",
    error_label: "Erro",
    key_clear: "C",
    key_all_clear: "AC",
};

pub const fn strings(locale: Locale) -> &'static Strings {
    match locale {
        Locale::EnUs => &EN_US,
        Locale::PtBr => &PT_BR,
    }
}

pub const fn theme_badge(locale: Locale, id: ThemeId) -> &'static str {
    let s = strings(locale);
    match id {
        ThemeId::GoldenGate => s.theme_golden_gate,
        ThemeId::MacOs10 => s.theme_macos_10,
    }
}
