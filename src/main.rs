#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type HICON = *mut c_void;
type HFONT = *mut c_void;
type HBRUSH = *mut c_void;
type HPEN = *mut c_void;
type HDC = *mut c_void;
type HCURSOR = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SysTimeW {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: HINSTANCE,
    icon: HICON,
    cursor: HCURSOR,
    background: HBRUSH,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct PaintStruct {
    hdc: HDC,
    erase: i32,
    paint: Rect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct TrackMouseEvent {
    size: u32,
    flags: u32,
    hwnd: HWND,
    hover_time: u32,
}

#[repr(C)]
struct NotifyIconDataW {
    size: u32,
    hwnd: HWND,
    id: u32,
    flags: u32,
    callback_message: u32,
    icon: HICON,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: [u8; 16],
    balloon_icon: HICON,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn SystemTimeToTzSpecificLocalTime(
        zone: *const c_void,
        utc: *const SysTimeW,
        local: *mut SysTimeW,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn AdjustWindowRect(rect: *mut Rect, style: u32, menu: i32) -> i32;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, ms: u32, callback: *mut c_void) -> usize;
    fn InvalidateRect(hwnd: HWND, rect: *const Rect, erase: i32) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PaintStruct) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PaintStruct) -> i32;
    fn GetClientRect(hwnd: HWND, rect: *mut Rect) -> i32;
    fn FillRect(hdc: HDC, rect: *const Rect, brush: HBRUSH) -> i32;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(style: i32, width: i32, color: u32) -> HPEN;
    fn SelectObject(hdc: HDC, obj: *mut c_void) -> *mut c_void;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn DrawTextW(hdc: HDC, text: *const u16, len: i32, rect: *mut Rect, flags: u32) -> i32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn CreateFontW(
        height: i32,
        width: i32,
        escape: i32,
        orient: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_prec: u32,
        clip_prec: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HFONT;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    fn DestroyIcon(icon: HICON) -> i32;
    fn CreateIconFromResourceEx(
        bits: *const u8,
        size: u32,
        is_icon: i32,
        version: u32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> HICON;
    fn SendMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn MessageBoxW(hwnd: HWND, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(
        menu: HMENU,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: HWND,
        rect: *const Rect,
    ) -> i32;
    fn DestroyMenu(menu: HMENU) -> i32;
    fn GetCursorPos(pt: *mut Point) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetWindowPos(
        hwnd: HWND,
        after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn TrackMouseEvent(event: *mut TrackMouseEvent) -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const NotifyIconDataW) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const c_void, size: u32) -> i32;
}

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}

const CANVAS: u32 = rgb(0x11, 0x12, 0x13);
const SURFACE: u32 = rgb(0x18, 0x1a, 0x1b);
const BORDER: u32 = rgb(0x2b, 0x2e, 0x31);
const TEXT: u32 = rgb(0xe8, 0xeb, 0xed);
const SECONDARY: u32 = rgb(0xa6, 0xad, 0xb5);
const MUTED: u32 = rgb(0x7c, 0x84, 0x8d);
const ACCENT: u32 = rgb(0xff, 0xd4, 0x5c);
const ACCENT_HOVER: u32 = rgb(0xfa, 0xcc, 0x15);
const ACCENT_INK: u32 = rgb(0x18, 0x1a, 0x1b);
const GREEN: u32 = rgb(0x4a, 0xde, 0x80);
const RED: u32 = rgb(0xf8, 0x71, 0x71);

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000f;
const WM_CLOSE: u32 = 0x0010;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSELEAVE: u32 = 0x02a3;
const WM_APP: u32 = 0x8000;
const WM_NULL: u32 = 0x0000;

const WS_STYLE: u32 = 0x00CA0000; // caption + sysmenu + minimizebox
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SIZE_MINIMIZED: usize = 1;
const DT_CENTER: u32 = 0x0001;
const DT_SINGLELINE: u32 = 0x0020;
const DT_VCENTER: u32 = 0x0004;
const TRANSPARENT: i32 = 1;
const IDI_APPLICATION: usize = 32512;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const TME_LEAVE: u32 = 2;
const MB_ICONERROR: u32 = 0x10;
const TPM_RETURNCMD: u32 = 0x0100;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;
const TRAY_ID: u32 = 1;
const TRAY_MSG: u32 = WM_APP + 1;
const TIMER_ID: usize = 1;
const MENU_OPEN: i32 = 1;
const MENU_EXIT: i32 = 2;
const WM_LBUTTONUP: usize = 0x0202;
const WM_LBUTTONDBLCLK: usize = 0x0203;
const WM_RBUTTONUP: usize = 0x0205;

struct PeakWindow {
    start: u32, // минуты от 00:00 UTC
    end: u32,
    days: [bool; 7], // Mon..Sun
}

struct Config {
    windows: Vec<PeakWindow>,
    holidays: Vec<String>,
    discount: f64,
}

struct Utc {
    year: i64,
    month: u32,
    day: u32,
    weekday: usize,
    minutes: u32,
    seconds: u32,
    date: String,
}

struct Fonts {
    header: HFONT,
    big: HFONT,
    small: HFONT,
    mono_big: HFONT,
    button: HFONT,
}

struct App {
    cfg: Config,
    now_secs: u64,
    hover: bool,
    tracking: bool,
    scale: f64,
    fonts: Fonts,
    icon: HICON,
    peak: bool,
    tip: String,
}

static mut APP: *mut App = ptr::null_mut();

unsafe fn app() -> &'static mut App {
    &mut *APP
}

unsafe fn sc(v: i32) -> i32 {
    (v as f64 * app().scale).round() as i32
}

// ---------- расписание ----------

fn parse_clock(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(h * 60 + m)
}

fn day_index(s: &str) -> Option<usize> {
    Some(match s.trim().to_ascii_lowercase().as_str() {
        "mon" => 0,
        "tue" => 1,
        "wed" => 2,
        "thu" => 3,
        "fri" => 4,
        "sat" => 5,
        "sun" => 6,
        _ => return None,
    })
}

fn parse_days(s: &str) -> Option<[bool; 7]> {
    if s.trim().eq_ignore_ascii_case("daily") {
        return Some([true; 7]);
    }
    let mut days = [false; 7];
    for part in s.split(',') {
        match part.trim().split_once('-') {
            Some((a, b)) => {
                let a = day_index(a)?;
                let b = day_index(b)?;
                let mut i = a;
                loop {
                    days[i] = true;
                    if i == b {
                        break;
                    }
                    i = (i + 1) % 7;
                }
            }
            None => days[day_index(part)?] = true,
        }
    }
    if days.iter().all(|d| !d) {
        return None;
    }
    Some(days)
}

fn parse_peak(value: &str) -> Option<PeakWindow> {
    let mut parts = value.split_whitespace();
    let range = parts.next()?;
    let days = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let (a, b) = range.split_once('-')?;
    Some(PeakWindow {
        start: parse_clock(a)?,
        end: parse_clock(b)?,
        days: parse_days(days)?,
    })
}

fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(|c| c.is_ascii_digit());
    if !digits(0..4) || !digits(5..7) || !digits(8..10) {
        return false;
    }
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn load_config(path: &PathBuf) -> Result<Config, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let text = text.trim_start_matches('\u{feff}'); // Notepad сохраняет UTF-8 с BOM
    let mut windows = Vec::new();
    let mut holidays = Vec::new();
    let mut discount = None;

    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("строка {}: нет '=': {}", idx + 1, line))?;
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "peak" => windows.push(parse_peak(value).ok_or_else(|| {
                format!(
                    "строка {}: плохое окно '{}' (пример: peak = 01:00-04:00 Mon-Fri)",
                    idx + 1,
                    value
                )
            })?),
            "holiday" => {
                if !valid_date(value) {
                    return Err(format!(
                        "строка {}: плохая дата '{}' (формат 2026-01-01)",
                        idx + 1,
                        value
                    ));
                }
                holidays.push(value.to_string());
            }
            "discount" => {
                discount = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("строка {}: плохая скидка '{}'", idx + 1, value))?,
                )
            }
            other => return Err(format!("строка {}: неизвестный ключ '{}'", idx + 1, other)),
        }
    }

    let discount = discount.ok_or("нет строки discount = 0.5")?;
    if !(0.0..1.0).contains(&discount) {
        return Err(format!("discount должен быть от 0 до 1, сейчас {}", discount));
    }
    Ok(Config {
        windows,
        holidays,
        discount,
    })
}

fn find_config() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("deepseek-peak.conf"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("deepseek-peak.conf"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

fn utc_from_unix(secs: u64) -> Utc {
    let days = (secs / 86400) as i64;
    let (year, month, day) = civil_from_days(days);
    Utc {
        year,
        month,
        day,
        weekday: ((days + 3).rem_euclid(7)) as usize,
        minutes: ((secs % 86400) / 60) as u32,
        seconds: (secs % 60) as u32,
        date: format!("{:04}-{:02}-{:02}", year, month, day),
    }
}

fn is_peak(t: &Utc, cfg: &Config) -> bool {
    if cfg.holidays.iter().any(|h| h == &t.date) {
        return false;
    }
    for w in &cfg.windows {
        if w.start == w.end {
            if w.days[t.weekday] {
                return true;
            }
        } else if w.start < w.end {
            if w.days[t.weekday] && t.minutes >= w.start && t.minutes < w.end {
                return true;
            }
        } else {
            // окно через полночь: вечер относится к сегодняшнему дню, утро — к вчерашнему
            let prev = (t.weekday + 6) % 7;
            if (w.days[t.weekday] && t.minutes >= w.start) || (w.days[prev] && t.minutes < w.end) {
                return true;
            }
        }
    }
    false
}

fn next_change(now_secs: u64, cfg: &Config, current: bool) -> Option<(u64, bool)> {
    let base = now_secs - now_secs % 60;
    for i in 1..=(8 * 1440) {
        let t = utc_from_unix(base + i * 60);
        let peak = is_peak(&t, cfg);
        if peak != current {
            return Some((base + i * 60, peak));
        }
    }
    None
}

/// Интервал скидки в UTC, который сейчас идёт или начнётся следующим.
fn discount_window(now_secs: u64, cfg: &Config) -> Option<(u64, u64)> {
    let now_peak = is_peak(&utc_from_unix(now_secs), cfg);
    let base = now_secs - now_secs % 60;
    if now_peak {
        let start = next_change(now_secs, cfg, true)?.0;
        let end = next_change(start, cfg, false)
            .map(|c| c.0)
            .unwrap_or(start + 8 * 86400);
        Some((start, end))
    } else {
        let end = next_change(now_secs, cfg, false)?.0;
        let mut start = None;
        for i in 1..=(8 * 1440) {
            let t = base.saturating_sub(i * 60);
            if is_peak(&utc_from_unix(t), cfg) {
                start = Some(t + 60);
                break;
            }
        }
        Some((start.unwrap_or(base.saturating_sub(8 * 86400)), end))
    }
}

fn percent(discount: f64) -> String {
    let pct = discount * 100.0;
    if (pct - pct.round()).abs() < 0.05 {
        format!("{}%", pct.round() as i64)
    } else {
        format!("{:.1}%", pct)
    }
}

/// Перевод момента UTC в час:минуту по часовому поясу компьютера.
unsafe fn local_hm(secs: u64) -> (u16, u16) {
    let u = utc_from_unix(secs);
    let st = SysTimeW {
        year: u.year as u16,
        month: u.month as u16,
        day_of_week: u.weekday as u16,
        day: u.day as u16,
        hour: (u.minutes / 60) as u16,
        minute: (u.minutes % 60) as u16,
        second: u.seconds as u16,
        milliseconds: 0,
    };
    let mut local: SysTimeW = std::mem::zeroed();
    if SystemTimeToTzSpecificLocalTime(ptr::null(), &st, &mut local) == 0 {
        return (st.hour, st.minute);
    }
    (local.hour, local.minute)
}

fn discount_text(cfg: &Config, now_secs: u64) -> (String, String) {
    if let Some((start, end)) = discount_window(now_secs, cfg) {
        let (sh, sm) = unsafe { local_hm(start) };
        let (eh, em) = unsafe { local_hm(end) };
        let head = format!("СКИДКА С {:02}:{:02} ДО {:02}:{:02}", sh, sm, eh, em);
        let peak = is_peak(&utc_from_unix(now_secs), cfg);
        let sub = if peak {
            let delta = (start.saturating_sub(now_secs) + 59) / 60;
            format!("сейчас полная цена, начнётся через {} ч {:02} мин", delta / 60, delta % 60)
        } else {
            format!("сейчас скидка {} по местному времени", percent(cfg.discount))
        };
        (head, sub)
    } else {
        (
            "СКИДКА ВСЁ ВРЕМЯ".to_string(),
            format!("пиковых окон в конфиге нет, цена ×{}", cfg.discount),
        )
    }
}

// ---------- рисование ----------

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn wide0(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn text(
    hdc: HDC,
    s: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
    color: u32,
    flags: u32,
) {
    let mut buf = wide(s);
    SelectObject(hdc, font as *mut c_void);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    let mut r = Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    DrawTextW(
        hdc,
        buf.as_mut_ptr(),
        buf.len() as i32,
        &mut r,
        flags | DT_SINGLELINE | DT_VCENTER,
    );
}

unsafe fn card(hdc: HDC, x: i32, y: i32, w: i32, h: i32, radius: i32, fill: u32, border: u32) {
    let brush = CreateSolidBrush(fill);
    let pen = CreatePen(0, 1, border);
    let old_brush = SelectObject(hdc, brush as *mut c_void);
    let old_pen = SelectObject(hdc, pen as *mut c_void);
    RoundRect(hdc, x, y, x + w, y + h, radius, radius);
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    DeleteObject(brush as *mut c_void);
    DeleteObject(pen as *mut c_void);
}

unsafe fn create_font(size: i32, weight: i32, face: &str) -> HFONT {
    let mut name = wide0(face);
    CreateFontW(
        -size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        name.as_mut_ptr(),
    )
}

unsafe fn button_rect() -> (i32, i32, i32, i32) {
    (sc(20), sc(324), sc(190), sc(40))
}

fn point_in_rect(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool {
    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
}

unsafe fn paint(hwnd: HWND) {
    let app = app();
    let mut ps: PaintStruct = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);

    let mut rc: Rect = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let bg = CreateSolidBrush(CANVAS);
    FillRect(hdc, &rc, bg);
    DeleteObject(bg as *mut c_void);

    let peak = is_peak(&utc_from_unix(app.now_secs), &app.cfg);
    let disc = percent(app.cfg.discount);
    let f = &app.fonts;

    text(hdc, "DEEPSEEK API", sc(24), sc(18), sc(250), sc(16), f.header, MUTED, 0);

    // статус: одна цветная плашка
    card(hdc, sc(20), sc(44), sc(420), sc(140), sc(12), SURFACE, BORDER);
    text(hdc, "СТАТУС СЕЙЧАС", sc(40), sc(60), sc(200), sc(14), f.header, MUTED, 0);
    if peak {
        card(hdc, sc(40), sc(84), sc(380), sc(68), sc(10), RED, RED);
        text(hdc, "ПОЛНАЯ ЦЕНА", sc(40), sc(84), sc(380), sc(68), f.big, ACCENT_INK, DT_CENTER);
    } else {
        card(hdc, sc(40), sc(84), sc(380), sc(68), sc(10), GREEN, GREEN);
        text(
            hdc,
            &format!("СКИДКА {}", disc),
            sc(40),
            sc(84),
            sc(380),
            sc(68),
            f.big,
            ACCENT_INK,
            DT_CENTER,
        );
    }

    // когда скидка, по местному времени компьютера
    card(hdc, sc(20), sc(196), sc(420), sc(108), sc(12), SURFACE, BORDER);
    text(
        hdc,
        "КОГДА СКИДКА, МЕСТНОЕ ВРЕМЯ",
        sc(40),
        sc(212),
        sc(380),
        sc(14),
        f.header,
        MUTED,
        0,
    );
    let (head, sub) = discount_text(&app.cfg, app.now_secs);
    text(hdc, &head, sc(38), sc(230), sc(390), sc(34), f.mono_big, TEXT, 0);
    text(hdc, &sub, sc(40), sc(268), sc(380), sc(18), f.small, SECONDARY, 0);

    // кнопка
    let (bx, by, bw, bh) = button_rect();
    card(
        hdc,
        bx,
        by,
        bw,
        bh,
        sc(8),
        if app.hover { ACCENT_HOVER } else { ACCENT },
        ACCENT,
    );
    text(hdc, "Свернуть в трей", bx, by, bw, bh, f.button, ACCENT_INK, DT_CENTER);
    text(
        hdc,
        "ПКМ по иконке в трее → Выход",
        sc(222),
        sc(324),
        sc(220),
        sc(40),
        f.small,
        MUTED,
        0,
    );

    EndPaint(hwnd, &ps);
}

// ---------- иконки ----------

const APP_ICO: &[u8] = include_bytes!("../assets/app.ico");
const TRAY_GREEN_ICO: &[u8] = include_bytes!("../assets/tray-green.ico");
const TRAY_RED_ICO: &[u8] = include_bytes!("../assets/tray-red.ico");

/// Кадр ICO ближайшего размера: (сторона кадра, данные 32-битного DIB).
fn ico_frame(data: &'static [u8], want: i32) -> Option<(i32, &'static [u8])> {
    if data.len() < 6 || data[2] != 1 {
        return None;
    }
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    let mut best: Option<(i32, usize, u32)> = None;
    for i in 0..count {
        let e = 6 + i * 16;
        if e + 16 > data.len() {
            return None;
        }
        let side = if data[e] == 0 { 256 } else { data[e] as i32 };
        let len = u32::from_le_bytes([data[e + 8], data[e + 9], data[e + 10], data[e + 11]]);
        let off = u32::from_le_bytes([data[e + 12], data[e + 13], data[e + 14], data[e + 15]])
            as usize;
        let better = match best {
            None => true,
            // меньше нужного — только если точного размера нет
            Some((s, _, _)) => {
                (side >= want && side < s) || (side < want && (s < want || side > s))
            }
        };
        if better {
            best = Some((side, off, len));
        }
    }
    let (side, off, len) = best?;
    let end = off.checked_add(len as usize)?;
    if end > data.len() {
        return None;
    }
    Some((side, &data[off..end]))
}

/// HICON из встроенного ICO-файла.
unsafe fn icon_from_ico(data: &'static [u8], want: i32) -> HICON {
    if let Some((side, frame)) = ico_frame(data, want) {
        let icon = CreateIconFromResourceEx(
            frame.as_ptr(),
            frame.len() as u32,
            1,
            0x0003_0000,
            side,
            side,
            0,
        );
        if !icon.is_null() {
            return icon;
        }
    }
    LoadIconW(ptr::null_mut(), IDI_APPLICATION as *const u16)
}

/// Иконка трея: зелёная при скидке, красная при полной цене.
unsafe fn tray_icon(peak: bool, size: i32) -> HICON {
    icon_from_ico(if peak { TRAY_RED_ICO } else { TRAY_GREEN_ICO }, size)
}

unsafe fn small_tray_size() -> i32 {
    GetSystemMetrics(49) // SM_CXSMICON
}

// ---------- трей и меню ----------

unsafe fn tray_data(hwnd: HWND, icon: HICON, tip: &str) -> NotifyIconDataW {
    let mut data: NotifyIconDataW = std::mem::zeroed();
    data.size = std::mem::size_of::<NotifyIconDataW>() as u32;
    data.hwnd = hwnd;
    data.id = TRAY_ID;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback_message = TRAY_MSG;
    data.icon = icon;
    for (dst, ch) in data.tip.iter_mut().zip(tip.encode_utf16()) {
        *dst = ch;
    }
    data
}

fn tray_tip(cfg: &Config, now_secs: u64) -> String {
    let peak = is_peak(&utc_from_unix(now_secs), cfg);
    let (head, _) = discount_text(cfg, now_secs);
    if peak {
        format!("DeepSeek: полная цена, {}", head.to_lowercase())
    } else {
        format!("DeepSeek: скидка {}, {}", percent(cfg.discount), head.to_lowercase())
    }
}

unsafe fn show_window(hwnd: HWND) {
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    InvalidateRect(hwnd, ptr::null(), 0);
}

unsafe fn tray_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    let open = wide0("Открыть");
    let quit = wide0("Выход");
    AppendMenuW(menu, 0, MENU_OPEN as usize, open.as_ptr());
    AppendMenuW(menu, 0, MENU_EXIT as usize, quit.as_ptr());
    let mut pt = Point::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        ptr::null(),
    );
    DestroyMenu(menu);
    PostMessageW(hwnd, WM_NULL, 0, 0);

    match cmd {
        MENU_OPEN => show_window(hwnd),
        MENU_EXIT => {
            if !APP.is_null() {
                let data = tray_data(hwnd, app().icon, "");
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

// ---------- окно ----------

unsafe fn refresh(hwnd: HWND) {
    let a = app();
    if let Ok(d) = SystemTime::now().duration_since(UNIX_EPOCH) {
        a.now_secs = d.as_secs();
    }
    let peak = is_peak(&utc_from_unix(a.now_secs), &a.cfg);
    let tip = tray_tip(&a.cfg, a.now_secs);
    let mut changed = false;
    if peak != a.peak {
        a.peak = peak;
        let old = a.icon;
        a.icon = tray_icon(peak, small_tray_size());
        if !old.is_null() {
            DestroyIcon(old);
        }
        changed = true;
    }
    if tip != a.tip {
        a.tip = tip;
        changed = true;
    }
    if changed {
        let data = tray_data(hwnd, a.icon, &a.tip);
        Shell_NotifyIconW(NIM_MODIFY, &data);
    }
    InvalidateRect(hwnd, ptr::null(), 0);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            if APP.is_null() {
                let mut ps: PaintStruct = std::mem::zeroed();
                BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
                return 0;
            }
            paint(hwnd);
            0
        }
        WM_TIMER => {
            if !APP.is_null() && wp == TIMER_ID {
                refresh(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            if !APP.is_null() {
                let x = (lp & 0xffff) as i16 as i32;
                let y = ((lp >> 16) & 0xffff) as i16 as i32;
                let hover = point_in_rect(x, y, button_rect());
                let a = app();
                if hover != a.hover {
                    a.hover = hover;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
                let cursor_id = if hover { IDC_HAND } else { IDC_ARROW };
                SetCursor(LoadCursorW(ptr::null_mut(), cursor_id as *const u16));
                if !a.tracking {
                    let mut ev = TrackMouseEvent {
                        size: std::mem::size_of::<TrackMouseEvent>() as u32,
                        flags: TME_LEAVE,
                        hwnd,
                        hover_time: 0,
                    };
                    if TrackMouseEvent(&mut ev) != 0 {
                        a.tracking = true;
                    }
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            if !APP.is_null() {
                let a = app();
                a.tracking = false;
                if a.hover {
                    a.hover = false;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            if !APP.is_null() {
                let x = (lp & 0xffff) as i16 as i32;
                let y = ((lp >> 16) & 0xffff) as i16 as i32;
                if point_in_rect(x, y, button_rect()) {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            0
        }
        WM_SIZE => {
            if wp == SIZE_MINIMIZED {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DESTROY => {
            if !APP.is_null() {
                let a = app();
                let data = tray_data(hwnd, a.icon, "");
                Shell_NotifyIconW(NIM_DELETE, &data);
                if !a.icon.is_null() {
                    DestroyIcon(a.icon);
                }
            }
            PostQuitMessage(0);
            0
        }
        _ if msg == TRAY_MSG => {
            match (lp as usize) & 0xffff {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_window(hwnd),
                WM_RBUTTONUP => tray_menu(hwnd),
                _ => {}
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn message_box(text_str: &str, title: &str) {
    let t = wide0(text_str);
    let h = wide0(title);
    MessageBoxW(ptr::null_mut(), t.as_ptr(), h.as_ptr(), MB_ICONERROR);
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        let screen = GetDC(ptr::null_mut());
        let scale = GetDeviceCaps(screen, 88) as f64 / 96.0; // LOGPIXELSX
        ReleaseDC(ptr::null_mut(), screen);

        let cfg = match find_config() {
            Some(p) => match load_config(&p) {
                Ok(c) => c,
                Err(e) => {
                    message_box(
                        &format!(
                            "Ошибка конфига deepseek-peak.conf:\n\n{}\n\nФайл: {}",
                            e,
                            p.display()
                        ),
                        "DeepSeek API — цена",
                    );
                    return;
                }
            },
            None => {
                message_box(
                    "Файл deepseek-peak.conf не найден рядом с exe.\n\nПоложите конфиг (peak / holiday / discount) рядом с программой.",
                    "DeepSeek API — цена",
                );
                return;
            }
        };

        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide0("DeepSeekPeakWindow");
        let title = wide0("DeepSeek API — цена");
        let icon_big = icon_from_ico(APP_ICO, GetSystemMetrics(11)); // SM_CXICON
        let icon_small = icon_from_ico(APP_ICO, GetSystemMetrics(49)); // SM_CXSMICON

        let wc = WndClassW {
            style: 0x0003, // CS_HREDRAW | CS_VREDRAW
            wnd_proc: Some(wnd_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: icon_big,
            cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW as *const u16),
            background: CreateSolidBrush(CANVAS),
            menu_name: ptr::null(),
            class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }

        let client_w = (460.0 * scale).round() as i32;
        let client_h = (388.0 * scale).round() as i32;
        let mut frame = Rect {
            left: 0,
            top: 0,
            right: client_w,
            bottom: client_h,
        };
        AdjustWindowRect(&mut frame, WS_STYLE, 0);
        let win_w = frame.right - frame.left;
        let win_h = frame.bottom - frame.top;
        let x = (GetSystemMetrics(0) - win_w) / 2;
        let y = (GetSystemMetrics(1) - win_h) / 2;

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_STYLE,
            x,
            y,
            win_w,
            win_h,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        SendMessageW(hwnd, 0x0080, 1, icon_big as LPARAM); // WM_SETICON / ICON_BIG
        SendMessageW(hwnd, 0x0080, 0, icon_small as LPARAM); // WM_SETICON / ICON_SMALL

        let fonts = Fonts {
            header: create_font((10.0 * scale) as i32, 700, "Segoe UI"),
            big: create_font((24.0 * scale) as i32, 700, "Segoe UI"),
            small: create_font((10.0 * scale) as i32, 400, "Segoe UI"),
            mono_big: create_font((18.0 * scale) as i32, 700, "Consolas"),
            button: create_font((11.0 * scale) as i32, 700, "Segoe UI"),
        };

        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let peak = is_peak(&utc_from_unix(now_secs), &cfg);

        APP = Box::into_raw(Box::new(App {
            cfg,
            now_secs,
            hover: false,
            tracking: false,
            scale,
            fonts,
            icon: tray_icon(peak, small_tray_size()),
            peak,
            tip: String::new(),
        }));

        // тёмный заголовок ставится только на показанном окне
        let dark: u32 = 1;
        DwmSetWindowAttribute(hwnd, 20, &dark as *const u32 as *const c_void, 4);
        DwmSetWindowAttribute(hwnd, 19, &dark as *const u32 as *const c_void, 4);
        SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            0x0001 | 0x0002 | 0x0004 | 0x0020, // NOSIZE|NOMOVE|NOZORDER|FRAMECHANGED
        );

        app().tip = tray_tip(&app().cfg, app().now_secs);
        let data = tray_data(hwnd, app().icon, &app().tip);
        if Shell_NotifyIconW(NIM_ADD, &data) == 0 {
            message_box(
                "Не удалось добавить иконку в трей.",
                "DeepSeek API — цена",
            );
        }

        SetTimer(hwnd, TIMER_ID, 1000, ptr::null_mut());
        show_window(hwnd);

        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
