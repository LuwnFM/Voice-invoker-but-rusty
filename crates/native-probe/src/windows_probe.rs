//! Read-only Win32 window/PTT diagnostic. Does not send input or inspect game memory.
use ada_core::desktop::{ClientRect, PttEvent, PttGate};
use std::{ffi::OsString, io, os::windows::ffi::OsStringExt, path::Path, time::{Duration, Instant}};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, HWND, POINT, RECT},
    Graphics::Gdi::ClientToScreen,
    System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    UI::{HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, DPI_AWARENESS_CONTEXT, GetDpiForWindow},
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F8, VK_XBUTTON1, VK_XBUTTON2},
        WindowsAndMessaging::{GetClientRect, GetForegroundWindow, GetWindowThreadProcessId, IsIconic}},
};

struct Process(HANDLE);
impl Drop for Process {
    fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}
struct DpiScope(DPI_AWARENESS_CONTEXT);
impl Drop for DpiScope {
    fn drop(&mut self) { unsafe { SetThreadDpiAwarenessContext(self.0); } }
}

fn dota_process(hwnd: HWND) -> Option<u32> {
    let mut pid = 0;
    if unsafe { GetWindowThreadProcessId(hwnd, &mut pid) } == 0 || pid == 0 { return None; }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() { return None; }
    let process = Process(handle);
    let mut buf = vec![0_u16; 32768];
    let mut len = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(process.0, 0, buf.as_mut_ptr(), &mut len) } == 0 { return None; }
    let path = OsString::from_wide(buf.get(..len as usize)?);
    let name = Path::new(&path).file_name()?.to_str()?;
    name.eq_ignore_ascii_case("dota2.exe").then_some(pid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Window { hwnd: HWND, pid: u32, dpi: u32, rect: ClientRect }

fn foreground() -> Option<Window> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() || unsafe { IsIconic(hwnd) } != 0 { return None; }
    let pid = dota_process(hwnd)?;
    let mut rect = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut rect) } == 0 { return None; }
    let mut origin = POINT { x: rect.left, y: rect.top };
    if unsafe { ClientToScreen(hwnd, &mut origin) } == 0 { return None; }
    let width = u32::try_from(rect.right.checked_sub(rect.left)?).ok()?;
    let height = u32::try_from(rect.bottom.checked_sub(rect.top)?).ok()?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if width == 0 || height == 0 || dpi == 0 || unsafe { GetForegroundWindow() } != hwnd { return None; }
    Some(Window { hwnd, pid, dpi, rect: ClientRect { left: origin.x, top: origin.y, width, height } })
}

pub fn run(seconds: u64, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    if !(1..=120).contains(&seconds) { return Err("duration must be 1..120 seconds".into()); }
    let vk = match key { "f8" => VK_F8, "mouse4" => VK_XBUTTON1, "mouse5" => VK_XBUTTON2, _ => return Err("expected f8, mouse4 or mouse5".into()) };
    let previous_dpi = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    if previous_dpi.is_null() { return Err(io::Error::last_os_error().into()); }
    let _scope = DpiScope(previous_dpi);
    let mut previous: Option<Window> = None;
    let mut gate = PttGate::default();
    let deadline = Instant::now() + Duration::from_secs(seconds);
    println!("Window and selected PTT key diagnostics only; no input sent.");
    while Instant::now() < deadline {
        let current = foreground();
        if previous != current {
            if previous.map(|w| (w.hwnd, w.pid)) != current.map(|w| (w.hwnd, w.pid)) && gate.update(false, false) == PttEvent::Cancel {
                println!("PTT Cancel");
            }
            if let Some(window) = current {
                let center = window.rect.project(ada_core::grid::center(3, &[5]).unwrap());
                println!("Dota client={:?} dpi={} center={center:?}", window.rect, window.dpi);
            } else { println!("Dota not confirmed foreground"); }
            previous = current;
        }
        let eligible = current.is_some_and(|w| unsafe { GetForegroundWindow() } == w.hwnd);
        let down = eligible && unsafe { GetAsyncKeyState(i32::from(vk)) } < 0;
        let event = gate.update(eligible, down);
        if event != PttEvent::Idle { println!("PTT {event:?}"); }
        std::thread::sleep(Duration::from_millis(10));
    }
    if gate.update(false, false) == PttEvent::Cancel { println!("PTT Cancel"); }
    Ok(())
}
