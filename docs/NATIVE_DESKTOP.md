# Native desktop integration decisions

Keep the native CPAL + Vosk C ABI + rtrb path as baseline. Kaldi can resample internally; external rubato is an experimental A/B option, not mandatory. Compare the same 44.1/48 kHz PCM and avoid double conversion. Do not equate 20 ms chunk accumulation with end-to-end delay.

Use windows-sys already in the lockfile for direct Win32. The diagnostic uses limited process query rights, foreground HWND/PID check, thread per-monitor V2 DPI awareness and client-pixel geometry. No process memory reads or elevation. PTT is a read-only 10 ms poll of one explicitly selected key only in a confirmed Dota foreground; focus loss cancels, key release re-arms. It is not a general keylogger or guaranteed lossless hook; future GUI can use RegisterHotKey for toggle actions and a separately tested hold/release path for PTT. No actual input yet. SendInput/UIPI failures must fail closed; never assume scan codes or 40 ms guarantee acceptance. Real input later requires a test window, verified per-hero bindings, focus, chat state, explicit enable and cancellation/cleanup.

Keep bounded localhost HTTP during the diagnostic stage; consider tiny_http for mature HTTP handling, axum/tokio only if multiplexing/OBS requirements justify the runtime. No remote control endpoints. Native GUI candidates egui/eframe, tray-icon; measure actual renderer/CPU/RAM on Windows 10/11 before choosing. GDI is a fallback candidate for transparent overlays where GPU contexts are undesirable. Tauri/WebView2 not default. Do not promise RAM numbers or overlay compatibility without tests. GSI chat state is not assumed to be available.

References:
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getasynckeystate
- https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-reference
- https://docs.rs/windows-sys/0.61.2/
- https://docs.rs/rubato/
- https://kaldi-asr.org/doc/structkaldi_1_1FrameExtractionOptions.html
- https://docs.rs/egui/latest/egui/viewport/struct.ViewportBuilder.html
