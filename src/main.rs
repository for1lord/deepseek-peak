#![windows_subsystem = "windows"]

use std::ffi::{c_void, OsString};
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::OnceLock;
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
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }

#[repr(C)]
#[derive(Default)]
struct Point { x: i32, y: i32 }

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SysTimeW {
    year: u16, month: u16, day_of_week: u16, day: u16,
    hour: u16, minute: u16, second: u16, milliseconds: u16,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cls_extra: i32, wnd_extra: i32,
    instance: HINSTANCE, icon: HICON, cursor: HCURSOR, background: HBRUSH,
    menu_name: *const u16, class_name: *const u16,
}

#[repr(C)]
struct Msg { hwnd: HWND, message: u32, w_param: WPARAM, l_param: LPARAM, time: u32, pt: Point }

#[repr(C)]
struct PaintStruct { hdc: HDC, erase: i32, paint: Rect, restore: i32, inc_update: i32, reserved: [u8; 32] }

#[repr(C)]
struct TrackMouseEvent { size: u32, flags: u32, hwnd: HWND, hover_time: u32 }

#[repr(C)]
struct NotifyIconDataW {
    size: u32, hwnd: HWND, id: u32, flags: u32, callback_message: u32, icon: HICON,
    tip: [u16; 128], state: u32, state_mask: u32, info: [u16; 256], version: u32,
    info_title: [u16; 64], info_flags: u32, guid: [u8; 16], balloon_icon: HICON,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetTempPathW(n_buffer_length: u32, lp_buffer: *mut u16) -> u32;
    fn SystemTimeToTzSpecificLocalTime(zone: *const c_void, utc: *const SysTimeW, local: *mut SysTimeW) -> i32;
    fn CreateMutexW(attrs: *mut c_void, owner: i32, name: *const u16) -> *mut c_void;
    fn GetLastError() -> u32;
    fn SetLastError(err: u32);
    fn CloseHandle(handle: *mut c_void) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    fn CreateWindowExW(
        ex_style: u32, class_name: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, instance: HINSTANCE, param: *mut c_void,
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
    fn KillTimer(hwnd: HWND, id: usize) -> i32;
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
        height: i32, width: i32, escape: i32, orient: i32, weight: i32,
        italic: u32, underline: u32, strike: u32, charset: u32, out_prec: u32,
        clip_prec: u32, quality: u32, pitch: u32, face: *const u16,
    ) -> HFONT;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    fn DestroyIcon(icon: HICON) -> i32;
    fn CreateIconFromResourceEx(bits: *const u8, size: u32, is_icon: i32, version: u32, cx: i32, cy: i32, flags: u32) -> HICON;
    fn SendMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn MessageBoxW(hwnd: HWND, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const Rect) -> i32;
    fn DestroyMenu(menu: HMENU) -> i32;
    fn GetCursorPos(pt: *mut Point) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn TrackMouseEvent(event: *mut TrackMouseEvent) -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> *mut c_void;
    fn DeleteDC(hdc: HDC) -> i32;
    fn BitBlt(dst: HDC, x: i32, y: i32, cx: i32, cy: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const NotifyIconDataW) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const c_void, size: u32) -> i32;
}

const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | (g << 8) | (b << 16) }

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
const WM_QUERYENDSESSION: u32 = 0x0011;
const WM_ENDSESSION: u32 = 0x0016;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSELEAVE: u32 = 0x02a3;
const WM_APP: u32 = 0x8000;
const WM_NULL: u32 = 0x0000;
const SRCCOPY: u32 = 0x00CC0020;

const WS_STYLE: u32 = 0x00CA0000;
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
const ERROR_ALREADY_EXISTS: u32 = 183;
const WINDOW_CLASS: &str = "DeepSeekPeakWindow";
const INSTANCE_MUTEX: &str = "Local\\DeepSeekPeakInstance";
const APP_DIR: &str = "deepseek-peak";
const CONFIG_NAME: &str = "deepseek-peak.conf";
const DEFAULT_CONFIG: &str = include_str!("../deepseek-peak.conf");
const MENU_OPEN: i32 = 1;
const MENU_EXIT: i32 = 2;
const WM_LBUTTONUP: usize = 0x0202;
const WM_LBUTTONDBLCLK: usize = 0x0203;
const WM_RBUTTONUP: usize = 0x0205;

#[derive(Clone, Copy, PartialEq, Eq)]
struct PeakWindow { start: u32, end: u32, days: [bool; 7] }

struct Config { windows: Vec<PeakWindow>, holidays: Vec<String>, discount: f64 }

struct Utc { year: i64, month: u32, day: u32, weekday: usize, minutes: u32, seconds: u32, date: String }

struct Fonts { header: HFONT, big: HFONT, small: HFONT, mono_big: HFONT, button: HFONT }

impl Fonts {
    unsafe fn destroy(&self) {
        for f in [self.header, self.big, self.small, self.mono_big, self.button] {
            if !f.is_null() { DeleteObject(f as *mut c_void); }
        }
    }
}

struct App {
    cfg: Config, config_path: PathBuf, config_mtime: Option<u64>, config_error: Option<String>,
    now_secs: u64, hover: bool, tracking: bool, scale: f64,
    fonts: Fonts, icon: HICON, peak: bool, tip: String,
}

static APP_PTR: OnceLock<usize> = OnceLock::new();

unsafe fn app() -> Option<&'static mut App> {
    APP_PTR.get().map(|&p| &mut *(p as *mut App))
}

fn sc(v: i32, scale: f64) -> i32 { (v as f64 * scale).round() as i32 }

fn parse_clock(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 { return None; }
    Some(h * 60 + m)
}

fn day_index(s: &str) -> Option<usize> {
    Some(match s.trim().to_ascii_lowercase().as_str() {
        "mon" => 0, "tue" => 1, "wed" => 2, "thu" => 3, "fri" => 4, "sat" => 5, "sun" => 6,
        _ => return None,
    })
}

fn parse_days(s: &str) -> Option<[bool; 7]> {
    if s.trim().eq_ignore_ascii_case("daily") { return Some([true; 7]); }
    let mut days = [false; 7];
    for part in s.split(',') {
        match part.trim().split_once('-') {
            Some((a, b)) => {
                let a = day_index(a)?; let b = day_index(b)?;
                let mut i = a;
                loop { days[i] = true; if i == b { break; } i = (i + 1) % 7; }
            }
            None => days[day_index(part)?] = true,
        }
    }
    if days.iter().all(|d| !d) { return None; }
    Some(days)
}

fn parse_peak(value: &str) -> Option<PeakWindow> {
    let mut parts = value.split_whitespace();
    let range = parts.next()?; let days = parts.next()?;
    if parts.next().is_some() { return None; }
    let (a, b) = range.split_once('-')?;
    Some(PeakWindow { start: parse_clock(a)?, end: parse_clock(b)?, days: parse_days(days)? })
}

fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' { return false; }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(|c| c.is_ascii_digit());
    if !digits(0..4) || !digits(5..7) || !digits(8..10) { return false; }
    let year: u32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn file_mtime_secs(path: &Path) -> Option<u64> {
    fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

fn parse_config(text: &str) -> Result<Config, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut windows = Vec::new();
    let mut holidays = Vec::new();
    let mut discount = None;
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=').ok_or_else(|| format!("строка {}: нет '=': {}", idx + 1, line))?;
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "peak" => windows.push(parse_peak(value).ok_or_else(|| format!("строка {}: плохое окно '{}'", idx + 1, value))?),
            "holiday" => {
                if !valid_date(value) { return Err(format!("строка {}: плохая дата '{}'", idx + 1, value)); }
                if !holidays.iter().any(|h| h == value) { holidays.push(value.to_string()); }
            }
            "discount" => {
                if discount.is_some() { return Err(format!("строка {}: повторный discount", idx + 1)); }
                discount = Some(value.parse::<f64>().map_err(|_| format!("строка {}: плохая скидка '{}'", idx + 1, value))?);
            }
            other => return Err(format!("строка {}: неизвестный ключ '{}'", idx + 1, other)),
        }
    }
    let discount = discount.ok_or("нет строки discount = 0.5")?;
    if !(0.0..1.0).contains(&discount) || !discount.is_finite() {
        return Err(format!("discount должен быть от 0 до 1, сейчас {}", discount));
    }
    Ok(Config { windows, holidays, discount })
}

fn load_config(path: &Path) -> Result<Config, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    parse_config(&text)
}

fn ensure_config_in(base: &Path) -> Result<PathBuf, String> {
    let dir = base.join(APP_DIR);
    let path = dir.join(CONFIG_NAME);
    if !path.is_file() {
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
        fs::write(&path, DEFAULT_CONFIG).map_err(|e| format!("{}: {}", path.display(), e))?;
    }
    Ok(path)
}

unsafe fn temp_config_path() -> Result<PathBuf, String> {
    let mut buf = vec![0u16; 32768];
    let len = GetTempPathW(buf.len() as u32, buf.as_mut_ptr());
    if len == 0 || len as usize >= buf.len() {
        return Err("не удалось получить временный каталог Windows".to_string());
    }
    let temp = PathBuf::from(OsString::from_wide(&buf[..len as usize]));
    ensure_config_in(&temp)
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
        year, month, day,
        weekday: ((days + 3).rem_euclid(7)) as usize,
        minutes: ((secs % 86400) / 60) as u32,
        seconds: (secs % 60) as u32,
        date: format!("{:04}-{:02}-{:02}", year, month, day),
    }
}

fn is_peak(t: &Utc, cfg: &Config) -> bool {
    if cfg.holidays.iter().any(|h| h == &t.date) { return false; }
    for w in &cfg.windows {
        if w.start == w.end {
            if w.days[t.weekday] { return true; }
        } else if w.start < w.end {
            if w.days[t.weekday] && t.minutes >= w.start && t.minutes < w.end { return true; }
        } else {
            let prev = (t.weekday + 6) % 7;
            if (w.days[t.weekday] && t.minutes >= w.start) || (w.days[prev] && t.minutes < w.end) { return true; }
        }
    }
    false
}

fn scan_limit_minutes(cfg: &Config) -> u64 {
    // N праздников могут отменить пик только в N неделях; ещё одна неделя гарантирует смену статуса.
    (7 * 1440u64).saturating_mul(cfg.holidays.len() as u64 + 1)
}

fn next_change(now_secs: u64, cfg: &Config, current: bool) -> Option<(u64, bool)> {
    let base = now_secs - now_secs % 60;
    for i in 1..=scan_limit_minutes(cfg) {
        let t = base + i * 60;
        let peak = is_peak(&utc_from_unix(t), cfg);
        if peak != current { return Some((t, peak)); }
    }
    None
}

fn discount_window(now_secs: u64, cfg: &Config) -> Option<(u64, u64)> {
    if cfg.windows.is_empty() { return None; }
    let now_peak = is_peak(&utc_from_unix(now_secs), cfg);
    let base = now_secs - now_secs % 60;
    if now_peak {
        let start = next_change(now_secs, cfg, true)?.0;
        let end = next_change(start, cfg, false)?.0;
        Some((start, end))
    } else {
        let end = next_change(now_secs, cfg, false)?.0;
        let mut start = None;
        for i in 1..=scan_limit_minutes(cfg) {
            let t = base.saturating_sub(i * 60);
            if is_peak(&utc_from_unix(t), cfg) { start = Some(t + 60); break; }
        }
        start.map(|start| (start, end))
    }
}

fn percent(discount: f64) -> String {
    let pct = discount * 100.0;
    if (pct - pct.round()).abs() < 0.05 { format!("{}%", pct.round() as i64) } else { format!("{:.1}%", pct) }
}

unsafe fn local_hm(secs: u64) -> (u16, u16) {
    let u = utc_from_unix(secs);
    let st = SysTimeW {
        year: u.year as u16, month: u.month as u16, day_of_week: u.weekday as u16, day: u.day as u16,
        hour: (u.minutes / 60) as u16, minute: (u.minutes % 60) as u16, second: u.seconds as u16, milliseconds: 0,
    };
    let mut local: SysTimeW = std::mem::zeroed();
    if SystemTimeToTzSpecificLocalTime(ptr::null(), &st, &mut local) == 0 { return (st.hour, st.minute); }
    (local.hour, local.minute)
}

fn discount_text(cfg: &Config, now_secs: u64) -> (String, String) {
    if cfg.windows.is_empty() {
        return ("СКИДКА ВСЁ ВРЕМЯ".to_string(), format!("пиковых окон нет, множитель ×{}", cfg.discount));
    }
    let peak = is_peak(&utc_from_unix(now_secs), cfg);
    let Some((start, end)) = discount_window(now_secs, cfg) else {
        if peak {
            return ("СКИДКА НЕ ДЕЙСТВУЕТ".to_string(), "сейчас и далее полная цена".to_string());
        }
        return ("СКИДКА ВСЁ ВРЕМЯ".to_string(), format!("сейчас скидка {}", percent(cfg.discount)));
    };
    let (sh, sm) = unsafe { local_hm(start) };
    let (eh, em) = unsafe { local_hm(end) };
    let head = format!("СКИДКА С {:02}:{:02} ДО {:02}:{:02}", sh, sm, eh, em);
    let sub = if peak {
        let delta = (start.saturating_sub(now_secs) + 59) / 60;
        format!("сейчас полная цена, начнётся через {} ч {:02} мин", delta / 60, delta % 60)
    } else {
        format!("сейчас скидка {} по местному времени", percent(cfg.discount))
    };
    (head, sub)
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().collect() }
fn wide0(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

unsafe fn text(hdc: HDC, s: &str, x: i32, y: i32, w: i32, h: i32, font: HFONT, color: u32, flags: u32) {
    let buf = wide(s);
    SelectObject(hdc, font as *mut c_void);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    let mut r = Rect { left: x, top: y, right: x + w, bottom: y + h };
    DrawTextW(hdc, buf.as_ptr(), buf.len() as i32, &mut r, flags | DT_SINGLELINE | DT_VCENTER);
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
    let name = wide0(face);
    CreateFontW(-size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, name.as_ptr())
}

fn button_rect(scale: f64) -> (i32, i32, i32, i32) { (sc(20, scale), sc(324, scale), sc(190, scale), sc(40, scale)) }
fn point_in_rect(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool { x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3 }

unsafe fn paint(hwnd: HWND) {
    let Some(a) = app() else { return; };
    let mut ps: PaintStruct = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: Rect = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;

    let mem_dc = CreateCompatibleDC(hdc);
    let mem_bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
    let old_bmp = SelectObject(mem_dc, mem_bmp);

    let bg = CreateSolidBrush(CANVAS);
    FillRect(mem_dc, &rc, bg);
    DeleteObject(bg as *mut c_void);

    let peak = is_peak(&utc_from_unix(a.now_secs), &a.cfg);
    let disc = percent(a.cfg.discount);
    let f = &a.fonts;
    let s = a.scale;

    text(mem_dc, "DEEPSEEK API", sc(24, s), sc(18, s), sc(250, s), sc(16, s), f.header, MUTED, 0);
    card(mem_dc, sc(20, s), sc(44, s), sc(420, s), sc(140, s), sc(12, s), SURFACE, BORDER);
    text(mem_dc, "СТАТУС СЕЙЧАС", sc(40, s), sc(60, s), sc(200, s), sc(14, s), f.header, MUTED, 0);
    if peak {
        card(mem_dc, sc(40, s), sc(84, s), sc(380, s), sc(68, s), sc(10, s), RED, RED);
        text(mem_dc, "ПОЛНАЯ ЦЕНА", sc(40, s), sc(84, s), sc(380, s), sc(68, s), f.big, ACCENT_INK, DT_CENTER);
    } else {
        card(mem_dc, sc(40, s), sc(84, s), sc(380, s), sc(68, s), sc(10, s), GREEN, GREEN);
        text(mem_dc, &format!("СКИДКА {}", disc), sc(40, s), sc(84, s), sc(380, s), sc(68, s), f.big, ACCENT_INK, DT_CENTER);
    }
    card(mem_dc, sc(20, s), sc(196, s), sc(420, s), sc(108, s), sc(12, s), SURFACE, BORDER);
    text(mem_dc, "КОГДА СКИДКА, МЕСТНОЕ ВРЕМЯ", sc(40, s), sc(212, s), sc(380, s), sc(14, s), f.header, MUTED, 0);
    let (head, sub) = discount_text(&a.cfg, a.now_secs);
    let (sub, sub_color) = match &a.config_error {
        Some(err) => (format!("конфиг не применён: {}", err), RED),
        None => (sub, SECONDARY),
    };
    text(mem_dc, &head, sc(38, s), sc(230, s), sc(390, s), sc(34, s), f.mono_big, TEXT, 0);
    text(mem_dc, &sub, sc(40, s), sc(268, s), sc(380, s), sc(18, s), f.small, sub_color, 0);

    let (bx, by, bw, bh) = button_rect(s);
    card(mem_dc, bx, by, bw, bh, sc(8, s), if a.hover { ACCENT_HOVER } else { ACCENT }, ACCENT);
    text(mem_dc, "Свернуть в трей", bx, by, bw, bh, f.button, ACCENT_INK, DT_CENTER);
    text(mem_dc, "ПКМ по иконке в трее → Выход", sc(222, s), sc(324, s), sc(220, s), sc(40, s), f.small, MUTED, 0);

    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    DeleteObject(mem_bmp);
    DeleteDC(mem_dc);
    EndPaint(hwnd, &ps);
}

const APP_ICO: &[u8] = include_bytes!("../assets/app.ico");
const TRAY_GREEN_ICO: &[u8] = include_bytes!("../assets/tray-green.ico");
const TRAY_RED_ICO: &[u8] = include_bytes!("../assets/tray-red.ico");

fn ico_frame(data: &'static [u8], want: i32) -> Option<(i32, &'static [u8])> {
    if data.len() < 6 || data[2] != 1 { return None; }
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    let mut best: Option<(i32, usize, u32)> = None;
    for i in 0..count {
        let e = 6 + i * 16;
        if e + 16 > data.len() { return None; }
        let side = if data[e] == 0 { 256 } else { data[e] as i32 };
        let len = u32::from_le_bytes([data[e + 8], data[e + 9], data[e + 10], data[e + 11]]);
        let off = u32::from_le_bytes([data[e + 12], data[e + 13], data[e + 14], data[e + 15]]) as usize;
        let better = match best {
            None => true,
            Some((s, _, _)) => (side >= want && side < s) || (side < want && (s < want || side > s)),
        };
        if better { best = Some((side, off, len)); }
    }
    let (side, off, len) = best?;
    let end = off.checked_add(len as usize)?;
    if end > data.len() { return None; }
    Some((side, &data[off..end]))
}

unsafe fn icon_from_ico(data: &'static [u8], want: i32) -> HICON {
    if let Some((side, frame)) = ico_frame(data, want) {
        let icon = CreateIconFromResourceEx(frame.as_ptr(), frame.len() as u32, 1, 0x0003_0000, side, side, 0);
        if !icon.is_null() { return icon; }
    }
    LoadIconW(ptr::null_mut(), IDI_APPLICATION as *const u16)
}

unsafe fn tray_icon(peak: bool, size: i32) -> HICON { icon_from_ico(if peak { TRAY_RED_ICO } else { TRAY_GREEN_ICO }, size) }
unsafe fn small_tray_size() -> i32 { GetSystemMetrics(49) }

unsafe fn tray_data(hwnd: HWND, icon: HICON, tip: &str) -> NotifyIconDataW {
    let mut data: NotifyIconDataW = std::mem::zeroed();
    data.size = std::mem::size_of::<NotifyIconDataW>() as u32;
    data.hwnd = hwnd; data.id = TRAY_ID;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback_message = TRAY_MSG; data.icon = icon;
    for (dst, ch) in data.tip.iter_mut().zip(tip.encode_utf16().take(127)) { *dst = ch; }
    data
}

fn tray_tip(cfg: &Config, now_secs: u64, config_error: Option<&str>) -> String {
    let peak = is_peak(&utc_from_unix(now_secs), cfg);
    let (head, _) = discount_text(cfg, now_secs);
    let mut tip = if peak {
        format!("DeepSeek: полная цена, {}", head.to_lowercase())
    } else {
        format!("DeepSeek: скидка {}, {}", percent(cfg.discount), head.to_lowercase())
    };
    if config_error.is_some() { tip.push_str(" | конфиг не применён"); }
    tip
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
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, ptr::null());
    DestroyMenu(menu);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    match cmd {
        MENU_OPEN => show_window(hwnd),
        MENU_EXIT => {
            if let Some(a) = app() {
                let data = tray_data(hwnd, a.icon, "");
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe fn refresh(hwnd: HWND) {
    let Some(a) = app() else { return; };
    let old_minute = a.now_secs / 60;
    if let Ok(d) = SystemTime::now().duration_since(UNIX_EPOCH) { a.now_secs = d.as_secs(); }
    let minute_changed = old_minute != a.now_secs / 60;

    let mut config_changed = false;
    if let Some(mtime) = file_mtime_secs(&a.config_path) {
        if Some(mtime) != a.config_mtime {
            a.config_mtime = Some(mtime);
            config_changed = true;
            match load_config(&a.config_path) {
                Ok(new_cfg) => { a.cfg = new_cfg; a.config_error = None; }
                Err(e) => { a.config_error = Some(e); }
            }
            a.tip.clear();
        }
    }
    if !minute_changed && !config_changed { return; }

    let peak = is_peak(&utc_from_unix(a.now_secs), &a.cfg);
    let tip = tray_tip(&a.cfg, a.now_secs, a.config_error.as_deref());
    let mut changed = false;
    if peak != a.peak {
        a.peak = peak;
        let old = a.icon;
        a.icon = tray_icon(peak, small_tray_size());
        if !old.is_null() { DestroyIcon(old); }
        changed = true;
    }
    if tip != a.tip { a.tip = tip; changed = true; }
    if changed {
        let data = tray_data(hwnd, a.icon, &a.tip);
        Shell_NotifyIconW(NIM_MODIFY, &data);
    }
    InvalidateRect(hwnd, ptr::null(), 0);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { if app().is_none() { let mut ps: PaintStruct = std::mem::zeroed(); BeginPaint(hwnd, &mut ps); EndPaint(hwnd, &ps); return 0; } paint(hwnd); 0 }
        WM_TIMER => { if wp == TIMER_ID { refresh(hwnd); } 0 }
        WM_MOUSEMOVE => {
            if let Some(a) = app() {
                let x = (lp & 0xffff) as i16 as i32; let y = ((lp >> 16) & 0xffff) as i16 as i32;
                let hover = point_in_rect(x, y, button_rect(a.scale));
                if hover != a.hover { a.hover = hover; InvalidateRect(hwnd, ptr::null(), 0); }
                let cursor_id = if hover { IDC_HAND } else { IDC_ARROW };
                SetCursor(LoadCursorW(ptr::null_mut(), cursor_id as *const u16));
                if !a.tracking {
                    let mut ev = TrackMouseEvent { size: std::mem::size_of::<TrackMouseEvent>() as u32, flags: TME_LEAVE, hwnd, hover_time: 0 };
                    if TrackMouseEvent(&mut ev) != 0 { a.tracking = true; }
                }
            }
            0
        }
        WM_MOUSELEAVE => { if let Some(a) = app() { a.tracking = false; if a.hover { a.hover = false; InvalidateRect(hwnd, ptr::null(), 0); } } 0 }
        WM_LBUTTONDOWN => {
            if let Some(a) = app() {
                let x = (lp & 0xffff) as i16 as i32; let y = ((lp >> 16) & 0xffff) as i16 as i32;
                if point_in_rect(x, y, button_rect(a.scale)) { ShowWindow(hwnd, SW_HIDE); }
            }
            0
        }
        WM_SIZE => { if wp == SIZE_MINIMIZED { ShowWindow(hwnd, SW_HIDE); } 0 }
        WM_CLOSE => { ShowWindow(hwnd, SW_HIDE); 0 }
        WM_QUERYENDSESSION => 1,
        WM_ENDSESSION => { if wp != 0 { DestroyWindow(hwnd); } 0 }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            if let Some(&ptr_val) = APP_PTR.get() {
                let a = Box::from_raw(ptr_val as *mut App);
                let data = tray_data(hwnd, a.icon, "");
                Shell_NotifyIconW(NIM_DELETE, &data);
                if !a.icon.is_null() { DestroyIcon(a.icon); }
                a.fonts.destroy();
            }
            PostQuitMessage(0); 0
        }
        _ if msg == TRAY_MSG => { match (lp as usize) & 0xffff { WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_window(hwnd), WM_RBUTTONUP => tray_menu(hwnd), _ => {} } 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn message_box(text_str: &str, title: &str) {
    let t = wide0(text_str); let h = wide0(title);
    MessageBoxW(ptr::null_mut(), t.as_ptr(), h.as_ptr(), MB_ICONERROR);
}

fn main() {
    unsafe {
        SetProcessDPIAware();

        let mutex_name = wide0(INSTANCE_MUTEX);
        SetLastError(0);
        let instance_mutex = CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr());
        if !instance_mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let class_name = wide0(WINDOW_CLASS);
            let existing = FindWindowW(class_name.as_ptr(), ptr::null());
            if !existing.is_null() { show_window(existing); }
            CloseHandle(instance_mutex);
            return;
        }

        let screen = GetDC(ptr::null_mut());
        let scale = GetDeviceCaps(screen, 88) as f64 / 96.0;
        ReleaseDC(ptr::null_mut(), screen);

        let config_path = match temp_config_path() {
            Ok(p) => p,
            Err(e) => { message_box(&format!("Не удалось создать конфиг:\n\n{}", e), "DeepSeek API — цена"); return; }
        };
        let cfg = match load_config(&config_path) {
            Ok(c) => c,
            Err(e) => { message_box(&format!("Ошибка конфига:\n\n{}\n\nФайл: {}", e, config_path.display()), "DeepSeek API — цена"); return; }
        };
        let config_mtime = file_mtime_secs(&config_path);

        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide0(WINDOW_CLASS);
        let title = wide0("DeepSeek API — цена");
        let icon_big = icon_from_ico(APP_ICO, GetSystemMetrics(11));
        let icon_small = icon_from_ico(APP_ICO, GetSystemMetrics(49));
        let wc = WndClassW {
            style: 0x0003, wnd_proc: Some(wnd_proc), cls_extra: 0, wnd_extra: 0,
            instance, icon: icon_big, cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW as *const u16),
            background: CreateSolidBrush(CANVAS), menu_name: ptr::null(), class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 { return; }

        let client_w = (460.0 * scale).round() as i32;
        let client_h = (388.0 * scale).round() as i32;
        let mut frame = Rect { left: 0, top: 0, right: client_w, bottom: client_h };
        AdjustWindowRect(&mut frame, WS_STYLE, 0);
        let hwnd = CreateWindowExW(
            0, class_name.as_ptr(), title.as_ptr(), WS_STYLE,
            (GetSystemMetrics(0) - (frame.right - frame.left)) / 2,
            (GetSystemMetrics(1) - (frame.bottom - frame.top)) / 2,
            frame.right - frame.left, frame.bottom - frame.top,
            ptr::null_mut(), ptr::null_mut(), instance, ptr::null_mut(),
        );
        if hwnd.is_null() { return; }
        SendMessageW(hwnd, 0x0080, 1, icon_big as LPARAM);
        SendMessageW(hwnd, 0x0080, 0, icon_small as LPARAM);

        let fonts = Fonts {
            header: create_font((10.0 * scale) as i32, 700, "Segoe UI"),
            big: create_font((24.0 * scale) as i32, 700, "Segoe UI"),
            small: create_font((10.0 * scale) as i32, 400, "Segoe UI"),
            mono_big: create_font((18.0 * scale) as i32, 700, "Consolas"),
            button: create_font((11.0 * scale) as i32, 700, "Segoe UI"),
        };
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let peak = is_peak(&utc_from_unix(now_secs), &cfg);
        let boxed = Box::into_raw(Box::new(App {
            cfg, config_path, config_mtime, config_error: None, now_secs, hover: false, tracking: false, scale,
            fonts, icon: tray_icon(peak, small_tray_size()), peak, tip: String::new(),
        }));
        let _ = APP_PTR.set(boxed as usize);

        let dark: u32 = 1;
        DwmSetWindowAttribute(hwnd, 20, &dark as *const u32 as *const c_void, 4);
        DwmSetWindowAttribute(hwnd, 19, &dark as *const u32 as *const c_void, 4);
        SetWindowPos(hwnd, ptr::null_mut(), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0020);

        if let Some(a) = app() {
            a.tip = tray_tip(&a.cfg, a.now_secs, None);
            let data = tray_data(hwnd, a.icon, &a.tip);
            if Shell_NotifyIconW(NIM_ADD, &data) == 0 {
                message_box("Не удалось добавить иконку в трей.", "DeepSeek API — цена");
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn unix_utc(year: i64, month: u32, day: u32, hour: u32, minute: u32) -> u64 {
        let y = year - i64::from(month <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let doy = (153 * (month as i64 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146097 + doe - 719468;
        (days * 86400 + hour as i64 * 3600 + minute as i64 * 60) as u64
    }

    #[test]
    fn test_parse_and_peak() {
        let w = parse_peak("01:00-04:00 Mon-Fri").unwrap();
        assert_eq!(w.start, 60);
        assert_eq!(w.end, 240);
        let cfg = Config { windows: vec![w], holidays: vec!["2026-01-01".into()], discount: 0.5 };
        let hol = utc_from_unix(1767225600);
        assert!(!is_peak(&hol, &cfg));
        let mon_peak = utc_from_unix(1767578400);
        assert!(is_peak(&mon_peak, &cfg));
    }

    #[test]
    fn test_valid_date() {
        assert!(valid_date("2026-01-01"));
        assert!(valid_date("2024-02-29"));
        assert!(valid_date("2000-02-29"));
        assert!(!valid_date("2026-02-29"));
        assert!(!valid_date("1900-02-29"));
        assert!(!valid_date("2026-02-31"));
        assert!(!valid_date("2026-04-31"));
        assert!(!valid_date("2026-13-01"));
        assert!(!valid_date("2026-00-01"));
    }

    #[test]
    fn test_parse_config_errors() {
        let err = match parse_config("peak = 01:00-04:00 Mon-Fri\ndiscount = 0.5\ndiscount = 0.4\n") {
            Err(e) => e,
            Ok(_) => panic!("повторный discount принят"),
        };
        assert!(err.contains("повторный discount"), "{}", err);
        assert!(parse_config("peak = 01:00-04:00 Mon-Fri\nholiday = 2026-02-29\ndiscount = 0.5\n").is_err());
        let cfg = parse_config("\u{feff}peak = 01:00-04:00 Mon-Fri\nholiday = 2024-02-29\ndiscount = 0.5\n").unwrap();
        assert_eq!(cfg.windows.len(), 1);
        assert_eq!(cfg.holidays, vec!["2024-02-29".to_string()]);
    }

    #[test]
    fn test_weekend_discount_text() {
        let cfg = parse_config("peak = 01:00-04:00 Mon-Fri\ndiscount = 0.5\n").unwrap();
        let (head, sub) = discount_text(&cfg, unix_utc(2026, 1, 3, 12, 0));
        assert!(head.starts_with("СКИДКА С "), "{}", head);
        assert!(sub.contains("сейчас скидка 50%"), "{}", sub);
    }

    #[test]
    fn test_long_holiday_window() {
        let cfg = parse_config(
            "peak = 01:00-04:00 Mon-Fri\n\
             discount = 0.5\n\
             holiday = 2026-01-05\nholiday = 2026-01-06\nholiday = 2026-01-07\n\
             holiday = 2026-01-08\nholiday = 2026-01-09\nholiday = 2026-01-12\n\
             holiday = 2026-01-13\nholiday = 2026-01-14\nholiday = 2026-01-15\n",
        ).unwrap();
        let expected = Some((unix_utc(2026, 1, 2, 4, 0), unix_utc(2026, 1, 16, 1, 0)));
        assert_eq!(discount_window(unix_utc(2026, 1, 3, 12, 0), &cfg), expected);
        assert_eq!(discount_window(unix_utc(2026, 1, 13, 12, 0), &cfg), expected);
        assert_eq!(
            discount_window(unix_utc(2026, 1, 16, 2, 0), &cfg),
            Some((unix_utc(2026, 1, 16, 4, 0), unix_utc(2026, 1, 19, 1, 0)))
        );
    }

    #[test]
    fn test_always_peak_text() {
        let cfg = parse_config("peak = 00:00-00:00 Daily\ndiscount = 0.5\n").unwrap();
        let now = unix_utc(2026, 1, 3, 12, 0);
        assert!(is_peak(&utc_from_unix(now), &cfg));
        assert_eq!(discount_text(&cfg, now).0, "СКИДКА НЕ ДЕЙСТВУЕТ");
    }

    #[test]
    fn test_default_config_created_and_preserved() {
        let base = std::env::temp_dir().join(format!("deepseek-peak-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let path = ensure_config_in(&base).unwrap();
        let cfg = load_config(&path).unwrap();
        assert!(!cfg.windows.is_empty());
        fs::write(&path, "discount = 0.4\n").unwrap();
        assert_eq!(ensure_config_in(&base).unwrap(), path);
        assert_eq!(fs::read_to_string(&path).unwrap(), "discount = 0.4\n");
        let _ = fs::remove_dir_all(&base);
    }
}
