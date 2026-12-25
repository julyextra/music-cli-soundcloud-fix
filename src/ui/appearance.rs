use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use std::io::{self, IsTerminal};

pub fn auto_compatibility() -> bool {
    compatibility_reason().is_some()
}

pub fn compatibility_reason() -> Option<&'static str> {
    let no_color = std::env::var_os("NO_COLOR").is_some();
    let term = std::env::var("TERM").unwrap_or_default();
    let windows_console = cfg!(windows) && io::stdout().is_terminal();
    let modern_windows = windows_console && !no_color && windows_console_supports_color();
    compatibility_reason_for(no_color, &term, windows_console, modern_windows)
}

fn windows_console_supports_color() -> bool {
    #[cfg(windows)]
    if crossterm::ansi_support::supports_ansi() {
        return true;
    }
    [
        "WT_SESSION",
        "TERM_PROGRAM",
        "ConEmuANSI",
        "MSYSTEM",
        "ALACRITTY_WINDOW_ID",
        "ALACRITTY_SOCKET",
        "ALACRITTY_LOG",
        "WEZTERM_EXECUTABLE",
        "KITTY_WINDOW_ID",
        "COLORTERM",
    ]
    .iter()
    .any(|name| std::env::var_os(name).is_some())
}

fn compatibility_reason_for(
    no_color: bool,
    term: &str,
    windows_console: bool,
    modern_windows: bool,
) -> Option<&'static str> {
    if no_color {
        return Some("задана переменная NO_COLOR");
    }
    if matches!(term, "linux" | "vt100" | "vt220" | "cons25")
        || (term == "dumb" && !modern_windows)
    {
        return Some("базовый терминал (TERM)");
    }
    if windows_console && !modern_windows && !term.starts_with("xterm") {
        return Some("старый Windows conhost/cmd (запусти через Windows Terminal)");
    }
    None
}

pub fn detected_terminal() -> String {
    if std::env::var_os("WT_SESSION").is_some() {
        return "Windows Terminal".into();
    }
    if std::env::var_os("KITTY_WINDOW_ID").is_some() {
        return "Kitty".into();
    }
    if std::env::var_os("WEZTERM_EXECUTABLE").is_some() {
        return "WezTerm".into();
    }
    if std::env::var_os("ALACRITTY_WINDOW_ID").is_some()
        || std::env::var_os("ALACRITTY_SOCKET").is_some()
        || std::env::var_os("ALACRITTY_LOG").is_some()
    {
        return "Alacritty".into();
    }
    if std::env::var_os("KONSOLE_VERSION").is_some() {
        return "Konsole".into();
    }
    if let Ok(prog) = std::env::var("TERM_PROGRAM")
        && !prog.trim().is_empty()
    {
        return prog;
    }
    if let Ok(term) = std::env::var("TERM")
        && !term.trim().is_empty()
    {
        return term;
    }
    if cfg!(windows) {
        "Windows Console (conhost)".into()
    } else {
        "Неизвестный терминал".into()
    }
}

pub fn apply_compatibility(buffer: &mut Buffer) {
    for cell in &mut buffer.content {
        let fallback = match cell.symbol() {
            "─" | "–" | "−" | "—" | "▔" => "-",
            "━" => "=",
            "│" => "|",
            "┌" | "┐" | "└" | "┘" => "+",
            "▁" | "▂" | "▏" | "▎" => ".",
            "▃" | "▄" | "▀" | "▍" | "▌" | "▐" => ":",
            "▅" | "▆" | "▇" | "▋" | "▊" | "▉" => "*",
            "█" | "▓" | "■" | "▤" => "#",
            "⣿" | "◆" | "★" | "✦" => "*",
            "·" | "…" | "▪" => ".",
            "▶" | "→" | "▸" | "›" | "↗" | "»" => ">",
            "◀" | "←" | "‹" | "«" => "<",
            "↑" => "^",
            "↓" => "v",
            "✓" | "±" => "+",
            "×" => "x",
            "●" | "○" => "o",
            "♪" | "♫" | "•" => "*",
            "Ⅱ" => "|",
            "≡" => "=",
            _ => "",
        };
        if !fallback.is_empty() {
            cell.set_symbol(fallback);
        }
        cell.fg = Color::Reset;
        if cell.bg != Color::Reset && cell.symbol() != " " {
            cell.modifier.insert(Modifier::REVERSED);
        }
        cell.bg = Color::Reset;
        cell.modifier.remove(Modifier::DIM);
    }
}

#[derive(Default)]
pub struct ConsoleEncoding {
    #[cfg(windows)]
    previous: Option<u32>,
}

impl ConsoleEncoding {
    pub fn utf8() -> Self {
        #[cfg(windows)]
        if io::stdout().is_terminal() {
            use windows_sys::Win32::System::Console::{GetConsoleOutputCP, SetConsoleOutputCP};
            const UTF8: u32 = 65001;
            // Change the attached output console only. Rust already writes UTF-8 to pipes.
            let previous = unsafe { GetConsoleOutputCP() };
            if previous != 0 && previous != UTF8 && unsafe { SetConsoleOutputCP(UTF8) } != 0 {
                return Self {
                    previous: Some(previous),
                };
            }
        }
        Self::default()
    }
}

impl Drop for ConsoleEncoding {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(previous) = self.previous {
            use windows_sys::Win32::System::Console::{GetConsoleOutputCP, SetConsoleOutputCP};
            unsafe {
                if GetConsoleOutputCP() == 65001 {
                    SetConsoleOutputCP(previous);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn windows_console_color_support_takes_precedence_over_a_missing_or_dumb_term() {
        assert_eq!(compatibility_reason_for(false, "", true, true), None);
        assert_eq!(compatibility_reason_for(false, "dumb", true, true), None);
        assert!(compatibility_reason_for(false, "", true, false).is_some());
        assert!(compatibility_reason_for(false, "dumb", false, false).is_some());
        assert!(compatibility_reason_for(true, "", true, true).is_some());
    }

    #[test]
    fn compatibility_replaces_ui_symbols_and_keeps_wide_graphemes() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 1));
        buffer.set_string(0, 0, "┌─●█ 日本👩‍🎤", Color::Cyan);
        apply_compatibility(&mut buffer);
        assert_eq!(buffer[(0, 0)].symbol(), "+");
        assert_eq!(buffer[(1, 0)].symbol(), "-");
        assert_eq!(buffer[(2, 0)].symbol(), "o");
        assert_eq!(buffer[(3, 0)].symbol(), "#");
        assert_eq!(buffer[(5, 0)].symbol(), "日");
        assert_eq!(buffer[(7, 0)].symbol(), "本");
        assert_eq!(buffer[(9, 0)].symbol(), "👩‍🎤");
        assert!(buffer.content.iter().all(|cell| cell.fg == Color::Reset));
    }
}
