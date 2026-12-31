//! Pictures in and out of memory: icons, files, bitmaps.
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Premultiplied BGRA.
#[derive(Clone, PartialEq)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}
impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.w, self.h)
    }
}

impl Pixels {
    pub fn rgba(&self) -> Vec<u8> {
        self.bgra.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect()
    }
    /// Shrink by averaging; used for colour extraction and blurring.
    pub fn shrink(&self, w: u32, h: u32) -> Pixels {
        let (w, h) = (w.clamp(1, self.w.max(1)), h.clamp(1, self.h.max(1)));
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let (y0, y1) = (y * self.h / h, ((y + 1) * self.h / h).max(y * self.h / h + 1));
            for x in 0..w {
                let (x0, x1) = (x * self.w / w, ((x + 1) * self.w / w).max(x * self.w / w + 1));
                let mut s = [0u32; 4];
                for yy in y0..y1 {
                    for p in self.bgra[((yy * self.w + x0) * 4) as usize..((yy * self.w + x1) * 4) as usize].as_chunks::<4>().0 {
                        for i in 0..4 {
                            s[i] += p[i] as u32;
                        }
                    }
                }
                let n = (y1 - y0) * (x1 - x0);
                out.extend(s.map(|v| (v / n) as u8));
            }
        }
        Pixels { w, h, bgra: out }
    }
    /// Three box passes: close to a Gaussian and fast.
    pub fn blur(&mut self, radius: usize) {
        let (w, h) = (self.w as usize, self.h as usize);
        if w == 0 || h == 0 || radius == 0 {
            return;
        }
        let mut tmp = vec![0u8; self.bgra.len()];
        let pass = |src: &[u8], dst: &mut [u8], n: usize, lines: usize, step: usize, line: usize| {
            for l in 0..lines {
                let at = |i: isize| l * line + (i.clamp(0, n as isize - 1) as usize) * step;
                for c in 0..4 {
                    let r = radius as isize;
                    let mut sum: u32 = (-r..=r).map(|i| src[at(i) + c] as u32).sum();
                    for i in 0..n as isize {
                        dst[at(i) + c] = (sum / (2 * r as u32 + 1)) as u8;
                        sum = sum + src[at(i + r + 1) + c] as u32 - src[at(i - r) + c] as u32;
                    }
                }
            }
        };
        for _ in 0..3 {
            pass(&self.bgra, &mut tmp, w, h, 4, w * 4);
            pass(&tmp, &mut self.bgra, h, w, w * 4, 4);
        }
    }
}

pub(crate) fn wic() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}
fn copy_out(f: &IWICImagingFactory, src: &IWICBitmapSource, max: u32) -> Result<Pixels> {
    unsafe {
        let (mut w, mut h) = (0, 0);
        src.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(E_FAIL.into());
        }
        let mut src = src.clone();
        if max > 0 && w.max(h) > max {
            let k = max as f64 / w.max(h) as f64;
            (w, h) = (((w as f64 * k) as u32).max(1), ((h as f64 * k) as u32).max(1));
            let s = f.CreateBitmapScaler()?;
            s.Initialize(&src, w, h, WICBitmapInterpolationModeFant)?;
            src = s.cast()?;
        }
        let c = f.CreateFormatConverter()?;
        c.Initialize(&src, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut bgra = vec![0u8; w as usize * h as usize * 4];
        c.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        Ok(Pixels { w, h, bgra })
    }
}
/// Decode a picture file, scaled down so that its longer side is at most `max` (0: as it is).
pub fn load(path: &str, max: u32) -> Result<Pixels> {
    unsafe {
        let f = wic()?;
        let d = f.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        // Icon files hold several sizes; take the biggest.
        let mut best: Option<(u32, IWICBitmapFrameDecode)> = None;
        for i in 0..d.GetFrameCount()?.min(16) {
            let fr = d.GetFrame(i)?;
            let (mut w, mut h) = (0, 0);
            fr.GetSize(&mut w, &mut h)?;
            if best.as_ref().is_none_or(|b| w > b.0) {
                best = Some((w, fr));
            }
        }
        let (_, fr) = best.ok_or(Error::from(E_FAIL))?;
        copy_out(&f, &fr.cast()?, max)
    }
}
pub fn decode(bytes: &[u8], max: u32) -> Result<Pixels> {
    unsafe {
        let f = wic()?;
        let s = f.CreateStream()?;
        s.InitializeFromMemory(bytes)?;
        let d = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        copy_out(&f, &d.GetFrame(0)?.cast()?, max)
    }
}
pub fn save_png(path: &std::path::Path, p: &Pixels) -> Result<()> {
    unsafe {
        let f = wic()?;
        let bmp = f.CreateBitmapFromMemory(p.w, p.h, &GUID_WICPixelFormat32bppPBGRA, p.w * 4, &p.bgra)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&bmp, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let s = f.CreateStream()?;
        s.InitializeFromFilename(&HSTRING::from(path.as_os_str()), GENERIC_WRITE.0)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let mut fr = None;
        e.CreateNewFrame(&mut fr, std::ptr::null_mut())?;
        let fr = fr.ok_or(Error::from(E_FAIL))?;
        fr.Initialize(None)?;
        fr.SetSize(p.w, p.h)?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        fr.SetPixelFormat(&mut fmt)?;
        fr.WriteSource(&c, std::ptr::null())?;
        fr.Commit()?;
        e.Commit()
    }
}

/// A single word detected by offline OCR, with normalized `[0..1]` coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Offline OCR using Windows.Media.Ocr on an image file, returning full text and normalized word boxes.
pub fn ocr_words(path: &std::path::Path) -> Option<(String, Vec<OcrWord>)> {
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::{FileAccessMode, StorageFile};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let engine = OcrEngine::TryCreateFromUserProfileLanguages().ok()?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str())).ok()?.join().ok()?;
        let stream = file.OpenAsync(FileAccessMode::Read).ok()?.join().ok()?;
        let dec = BitmapDecoder::CreateAsync(&stream).ok()?.join().ok()?;
        let bmp = dec.GetSoftwareBitmapAsync().ok()?.join().ok()?;
        let iw = bmp.PixelWidth().ok()?.max(1) as f32;
        let ih = bmp.PixelHeight().ok()?.max(1) as f32;
        let res = engine.RecognizeAsync(&bmp).ok()?.join().ok()?;
        let text = res.Text().ok()?.to_string();
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            return None;
        }
        let mut words = Vec::new();
        if let Ok(lines) = res.Lines() {
            for line in lines {
                if let Ok(ws) = line.Words() {
                    for w in ws {
                        if let (Ok(t), Ok(r)) = (w.Text(), w.BoundingRect()) {
                            words.push(OcrWord { text: t.to_string(), x: r.X / iw, y: r.Y / ih, w: r.Width / iw, h: r.Height / ih });
                        }
                    }
                }
            }
        }
        Some((trimmed, words))
    }
}

/// Offline OCR using Windows.Media.Ocr on an image file.
pub fn ocr_file(path: &std::path::Path) -> Option<String> {
    ocr_words(path).map(|(t, _)| t)
}

/// Capture a screen rectangle in virtual-screen coordinates.
pub fn capture_rect(x: i32, y: i32, w: i32, h: i32) -> Option<Pixels> {
    if w <= 0 || h <= 0 {
        return None;
    }
    unsafe {
        let screen = GetDC(None);
        if screen.is_invalid() {
            return None;
        }
        let mem = CreateCompatibleDC(Some(screen));
        if mem.is_invalid() {
            ReleaseDC(None, screen);
            return None;
        }
        let bmp = CreateCompatibleBitmap(screen, w, h);
        if bmp.is_invalid() {
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            return None;
        }
        let old = SelectObject(mem, bmp.into());
        let ok = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT).is_ok();
        SelectObject(mem, old);
        let mut px = ok.then(|| from_hbitmap(bmp)).flatten();
        if let Some(p) = &mut px {
            for q in p.bgra.as_chunks_mut::<4>().0 {
                q[3] = 255;
            }
        }
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        px
    }
}

/// Capture the current foreground window.
pub fn capture_active_window() -> Option<Pixels> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r).ok()?;
        capture_rect(r.left, r.top, r.right - r.left, r.bottom - r.top)
    }
}

/// Capture all connected monitors as a single virtual-screen image.
pub fn capture_all_monitors() -> Option<Pixels> {
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        capture_rect(x, y, w, h)
    }
}

/// Extract up to 5 distinct dominant hex colors (`#RRGGBB`) from an image file.
pub fn palette_hex(path: &std::path::Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(path) else { return vec![] };
    let Ok(px) = decode(&bytes, 64) else { return vec![] };
    let tiny = px.shrink(24, 24);
    let mut bins: std::collections::BTreeMap<(u8, u8, u8), usize> = std::collections::BTreeMap::new();
    for q in tiny.bgra.as_chunks::<4>().0 {
        if q[3] < 64 {
            continue;
        }
        let (r, g, b) = ((q[2] / 24) * 24 + 12, (q[1] / 24) * 24 + 12, (q[0] / 24) * 24 + 12);
        *bins.entry((r, g, b)).or_insert(0) += 1;
    }
    let mut ranked: Vec<((u8, u8, u8), usize)> = bins.into_iter().collect();
    ranked.sort_by_key(|e| std::cmp::Reverse(e.1));
    let mut out: Vec<(u8, u8, u8)> = Vec::new();
    for (rgb, _) in ranked {
        let distinct = out.iter().all(|&(r, g, b)| {
            let dr = rgb.0 as i32 - r as i32;
            let dg = rgb.1 as i32 - g as i32;
            let db = rgb.2 as i32 - b as i32;
            dr * dr + dg * dg + db * db > 2200
        });
        if distinct {
            out.push(rgb);
            if out.len() == 5 {
                break;
            }
        }
    }
    out.into_iter().map(|(r, g, b)| format!("#{r:02X}{g:02X}{b:02X}")).collect()
}

/// Encode an image file as a `data:image/png;base64,...` URI.
pub fn file_data_uri(path: &std::path::Path) -> Option<String> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = std::fs::read(path).ok()?;
    let mut out = String::with_capacity("data:image/png;base64,".len() + bytes.len().div_ceil(3) * 4);
    out.push_str("data:image/png;base64,");
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[(n >> 18) & 63] as char);
        out.push(T[(n >> 12) & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n & 63] as char } else { '=' });
    }
    Some(out)
}

/// Wrap an image file in a clean gradient card with padding.
pub fn card_export(path: &std::path::Path, accent_rgb: u32) -> Option<Pixels> {
    let bytes = std::fs::read(path).ok()?;
    let src = decode(&bytes, 1920).ok()?;
    let pad = 28u32;
    let (w, h) = (src.w + pad * 2, src.h + pad * 2);
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    let ar = ((accent_rgb >> 16) & 0xFF) as f32;
    let ag = ((accent_rgb >> 8) & 0xFF) as f32;
    let ab = (accent_rgb & 0xFF) as f32;
    for y in 0..h {
        let fy = y as f32 / h.max(1) as f32;
        for x in 0..w {
            let fx = x as f32 / w.max(1) as f32;
            let k = (fx * 0.55 + fy * 0.45) * 0.35 + 0.10;
            let r = (18.0 + ar * k).min(255.0) as u8;
            let g = (20.0 + ag * k).min(255.0) as u8;
            let b = (28.0 + ab * k).min(255.0) as u8;
            let i = ((y * w + x) * 4) as usize;
            bgra[i..i + 4].copy_from_slice(&[b, g, r, 255]);
        }
    }
    for y in 0..src.h {
        for x in 0..src.w {
            let si = ((y * src.w + x) * 4) as usize;
            let di = (((y + pad) * w + (x + pad)) * 4) as usize;
            bgra[di..di + 4].copy_from_slice(&src.bgra[si..si + 4]);
        }
    }
    Some(Pixels { w, h, bgra })
}

/// Float an image in a borderless always-on-top window (drag anywhere, right-click or Esc to close).
pub fn pin_to_screen(px: Pixels) {
    std::thread::spawn(move || unsafe {
        let mut w = px.w as i32;
        let mut h = px.h as i32;
        if w <= 0 || h <= 0 {
            return;
        }
        let max_w = 720;
        let max_h = 540;
        if w > max_w || h > max_h {
            let k = (max_w as f32 / w as f32).min(max_h as f32 / h as f32);
            w = ((w as f32 * k) as i32).max(120);
            h = ((h as f32 * k) as i32).max(80);
        }
        let cls = w!("PrismPinSnip");
        let wc = WNDCLASSW { lpfnWndProc: Some(pin_proc), lpszClassName: cls, hCursor: LoadCursorW(None, IDC_SIZEALL).unwrap_or_default(), ..Default::default() };
        RegisterClassW(&wc);
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let data = Box::into_raw(Box::new(px));
        let hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, cls, w!("Prism Pin"), WS_POPUP | WS_VISIBLE | WS_BORDER, (sw - w) / 2, (sh - h) / 2, w, h, None, None, None, Some(data as _));
        if hwnd.is_err() {
            drop(Box::from_raw(data));
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

unsafe extern "system" fn pin_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            let cs = &*(l.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            LRESULT(1)
        }
        WM_NCHITTEST => LRESULT(HTCAPTION as isize),
        WM_NCRBUTTONUP | WM_NCLBUTTONDBLCLK => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN if w.0 as u16 == 0x1B => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Pixels;
            if !ptr.is_null() {
                let px = &*ptr;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: px.w as i32, biHeight: -(px.h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() },
                    ..Default::default()
                };
                SetStretchBltMode(hdc, HALFTONE);
                StretchDIBits(hdc, 0, 0, rc.right - rc.left, rc.bottom - rc.top, 0, 0, px.w as i32, px.h as i32, Some(px.bgra.as_ptr() as _), &bi, DIB_RGB_COLORS, SRCCOPY);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Pixels;
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

/// Stamp a subtle privacy-clean badge in the bottom-right corner of a capture.
pub fn stamp_watermark(px: &mut Pixels) {
    let bw = 72i32.min(px.w as i32);
    let bh = 18i32.min(px.h as i32);
    if bw <= 8 || bh <= 8 {
        return;
    }
    let x0 = px.w as i32 - bw - 8;
    let y0 = px.h as i32 - bh - 8;
    if x0 < 0 || y0 < 0 {
        return;
    }
    for y in y0..y0 + bh {
        for x in x0..x0 + bw {
            let i = ((y * px.w as i32 + x) * 4) as usize;
            for c in 0..3 {
                px.bgra[i + c] = (px.bgra[i + c] as u16 * 45 / 100) as u8;
            }
            px.bgra[i + 3] = 255;
        }
    }
    // Crisp "PRISM" 3x5 bar emblem inside the badge.
    for dy in 5..13 {
        let dx = x0 + 10 + (dy - 5);
        for k in 0..4 {
            let i = ((y0 + dy) * px.w as i32 + (dx + k)) as usize * 4;
            px.bgra[i..i + 4].copy_from_slice(&[245, 210, 130, 255]);
        }
    }
}

/// Delete unpinned captures in `Pictures\Prism Captures` older than `days` days.
pub fn cleanup_old_captures(days: u64) {
    let Some(u) = std::env::var_os("USERPROFILE") else { return };
    let dir = std::path::PathBuf::from(u).join("Pictures").join("Prism Captures");
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let max_age = std::time::Duration::from_secs(days * 86_400);
    let now = std::time::SystemTime::now();
    for e in rd.flatten() {
        if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
            if now.duration_since(m).is_ok_and(|d| d > max_age) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// Capture the foreground window while scrolling down and stitch frames vertically.
pub fn capture_scroll(steps: usize) -> Option<Pixels> {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let mut frames = Vec::new();
    for s in 0..steps.max(1) {
        let px = capture_active_window()?;
        frames.push(px);
        if s + 1 < steps {
            unsafe {
                let inputs = [
                    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_NEXT, ..Default::default() } } },
                    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_NEXT, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } },
                ];
                SendInput(&inputs, size_of::<INPUT>() as i32);
            }
            std::thread::sleep(std::time::Duration::from_millis(320));
        }
    }
    let w = frames.iter().map(|f| f.w).min().unwrap_or(0);
    let total_h: u32 = frames.iter().map(|f| f.h).sum();
    if w == 0 || total_h == 0 {
        return None;
    }
    let mut bgra = Vec::with_capacity((w * total_h * 4) as usize);
    for f in frames {
        for y in 0..f.h {
            let row = (y * f.w * 4) as usize;
            bgra.extend_from_slice(&f.bgra[row..row + (w * 4) as usize]);
        }
    }
    Some(Pixels { w, h: total_h, bgra })
}

/// Write an animated GIF89a from a sequence of frames (each `delay_cs` = centiseconds).
pub fn save_gif(path: &std::path::Path, frames: &[Pixels], delay_cs: u16) -> std::io::Result<()> {
    let Some(first) = frames.first() else { return Ok(()) };
    let (w, h) = (first.w.min(640) as u16, first.h.min(360) as u16);
    if w == 0 || h == 0 {
        return Ok(());
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&[0xF7, 0x00, 0x00]); // 256-color GCT
    for i in 0..256usize {
        if i < 216 {
            let r = ((i / 36) * 51) as u8;
            let g = (((i / 6) % 6) * 51) as u8;
            let b = ((i % 6) * 51) as u8;
            out.extend_from_slice(&[r, g, b]);
        } else {
            out.extend_from_slice(&[0, 0, 0]);
        }
    }
    // Netscape 2.0 loop extension.
    out.extend_from_slice(&[0x21, 0xFF, 0x0B]);
    out.extend_from_slice(b"NETSCAPE2.0");
    out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);

    for f in frames {
        let small = f.shrink(w as u32, h as u32);
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]);
        out.extend_from_slice(&delay_cs.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00]);
        out.push(0x2C);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.push(0x00);
        out.push(8); // LZW min code size = 8
        let mut lzw = Vec::new();
        let mut bits = 0u32;
        let mut nbits = 0u8;
        let push_code = |code: u16, bits: &mut u32, nbits: &mut u8, buf: &mut Vec<u8>| {
            *bits |= (code as u32) << *nbits;
            *nbits += 9;
            while *nbits >= 8 {
                buf.push((*bits & 0xFF) as u8);
                *bits >>= 8;
                *nbits -= 8;
            }
        };
        push_code(256, &mut bits, &mut nbits, &mut lzw);
        for (idx, q) in small.bgra.as_chunks::<4>().0.iter().enumerate() {
            let r = (q[2] as usize * 5 / 255).min(5);
            let g = (q[1] as usize * 5 / 255).min(5);
            let b = (q[0] as usize * 5 / 255).min(5);
            push_code((r * 36 + g * 6 + b) as u16, &mut bits, &mut nbits, &mut lzw);
            if idx % 120 == 119 {
                push_code(256, &mut bits, &mut nbits, &mut lzw);
            }
        }
        push_code(257, &mut bits, &mut nbits, &mut lzw);
        if nbits > 0 {
            lzw.push((bits & 0xFF) as u8);
        }
        for chunk in lzw.chunks(255) {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        out.push(0x00);
    }
    out.push(0x3B);
    std::fs::write(path, out)
}

/// Interactive borderless freeze-frame region selector with live `W×H` HUD and `8x` pixel loupe.
pub fn capture_region_native() -> Option<Pixels> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    let sx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let sy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let full = capture_all_monitors()?;
    let (fw, fh) = (full.w as i32, full.h as i32);

    struct SelState {
        full: Pixels,
        sx: i32,
        sy: i32,
        dragging: bool,
        p0: (i32, i32),
        p1: (i32, i32),
        cur: (i32, i32),
        result: Option<Pixels>,
    }

    unsafe extern "system" fn sel_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SelState;
        match msg {
            WM_NCCREATE => {
                let cs = &*(l.0 as *const CREATESTRUCTW);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
                LRESULT(1)
            }
            WM_KEYDOWN if w.0 as u16 == 0x1B => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONDOWN if !ptr.is_null() => {
                let st = &mut *ptr;
                let x = (l.0 & 0xFFFF) as i16 as i32;
                let y = ((l.0 >> 16) & 0xFFFF) as i16 as i32;
                st.dragging = true;
                st.p0 = (x, y);
                st.p1 = (x, y);
                st.cur = (x, y);
                SetCapture(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_MOUSEMOVE if !ptr.is_null() => {
                let st = &mut *ptr;
                let x = (l.0 & 0xFFFF) as i16 as i32;
                let y = ((l.0 >> 16) & 0xFFFF) as i16 as i32;
                st.cur = (x, y);
                if st.dragging {
                    st.p1 = (x, y);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP if !ptr.is_null() => {
                let st = &mut *ptr;
                let _ = ReleaseCapture();
                if st.dragging {
                    st.dragging = false;
                    let x0 = st.p0.0.min(st.p1.0).clamp(0, st.full.w as i32);
                    let y0 = st.p0.1.min(st.p1.1).clamp(0, st.full.h as i32);
                    let x1 = st.p0.0.max(st.p1.0).clamp(0, st.full.w as i32);
                    let y1 = st.p0.1.max(st.p1.1).clamp(0, st.full.h as i32);
                    let (cw, ch) = (x1 - x0, y1 - y0);
                    if cw >= 8 && ch >= 8 {
                        let mut bgra = Vec::with_capacity((cw * ch * 4) as usize);
                        for yy in y0..y1 {
                            let row = ((yy * st.full.w as i32 + x0) * 4) as usize;
                            bgra.extend_from_slice(&st.full.bgra[row..row + (cw * 4) as usize]);
                        }
                        st.result = Some(Pixels { w: cw as u32, h: ch as u32, bgra });
                    }
                }
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_PAINT if !ptr.is_null() => {
                let st = &*ptr;
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mem = CreateCompatibleDC(Some(hdc));
                let bmp = CreateCompatibleBitmap(hdc, st.full.w as i32, st.full.h as i32);
                let old = SelectObject(mem, bmp.into());
                let (x0, y0, x1, y1) = if st.dragging { (st.p0.0.min(st.p1.0), st.p0.1.min(st.p1.1), st.p0.0.max(st.p1.0), st.p0.1.max(st.p1.1)) } else { (0, 0, 0, 0) };
                // Dim outside selection into a scratch buffer.
                let mut buf = st.full.bgra.clone();
                for y in 0..st.full.h as i32 {
                    for x in 0..st.full.w as i32 {
                        let inside = st.dragging && x >= x0 && x < x1 && y >= y0 && y < y1;
                        if !inside {
                            let i = ((y * st.full.w as i32 + x) * 4) as usize;
                            for c in 0..3 {
                                buf[i + c] = (buf[i + c] as u16 * 55 / 100) as u8;
                            }
                        }
                    }
                }
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: st.full.w as i32,
                        biHeight: -(st.full.h as i32),
                        biPlanes: 1,
                        biBitCount: 32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                SetDIBitsToDevice(mem, 0, 0, st.full.w, st.full.h, 0, 0, 0, st.full.h, buf.as_ptr() as _, &bi, DIB_RGB_COLORS);
                // Selection outline.
                if st.dragging && x1 > x0 && y1 > y0 {
                    let pen = CreatePen(PS_SOLID, 2, COLORREF(0x00F7A27A));
                    let oldp = SelectObject(mem, pen.into());
                    let oldb = SelectObject(mem, GetStockObject(NULL_BRUSH));
                    let _ = Rectangle(mem, x0, y0, x1, y1);
                    SelectObject(mem, oldb);
                    SelectObject(mem, oldp);
                    let _ = DeleteObject(pen.into());
                }
                // 8x Pixel Loupe near cursor.
                let (cx, cy) = st.cur;
                let lx = if cx + 120 < st.full.w as i32 { cx + 20 } else { (cx - 116).max(4) };
                let ly = if cy + 120 < st.full.h as i32 { cy + 20 } else { (cy - 116).max(4) };
                StretchDIBits(
                    mem,
                    lx,
                    ly,
                    96,
                    96,
                    (cx - 6).clamp(0, st.full.w as i32 - 12),
                    (st.full.h as i32 - 1 - (cy + 6)).clamp(0, st.full.h as i32 - 12),
                    12,
                    12,
                    Some(st.full.bgra.as_ptr() as _),
                    &bi,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
                let lpen = CreatePen(PS_SOLID, 2, COLORREF(0x00FFFFFF));
                let oldp = SelectObject(mem, lpen.into());
                let oldb = SelectObject(mem, GetStockObject(NULL_BRUSH));
                let _ = Rectangle(mem, lx, ly, lx + 96, ly + 96);
                let _ = MoveToEx(mem, lx + 48, ly, None);
                let _ = LineTo(mem, lx + 48, ly + 96);
                let _ = MoveToEx(mem, lx, ly + 48, None);
                let _ = LineTo(mem, lx + 96, ly + 48);
                SelectObject(mem, oldb);
                SelectObject(mem, oldp);
                let _ = DeleteObject(lpen.into());

                // HUD with WxH & pixel hex.
                let px_i = ((cy.clamp(0, st.full.h as i32 - 1) * st.full.w as i32 + cx.clamp(0, st.full.w as i32 - 1)) * 4) as usize;
                let hex = format!("#{:02X}{:02X}{:02X}", st.full.bgra[px_i + 2], st.full.bgra[px_i + 1], st.full.bgra[px_i]);
                let label = if st.dragging { format!("{}×{}  {hex}", x1 - x0, y1 - y0) } else { format!("Drag to select · {hex}") };
                let _ = SetBkColor(mem, COLORREF(0x00181818));
                let _ = SetTextColor(mem, COLORREF(0x00FFFFFF));
                let wide: Vec<u16> = label.encode_utf16().collect();
                let _ = TextOutW(mem, lx, (ly + 100).min(st.full.h as i32 - 22), &wide);

                let _ = BitBlt(hdc, 0, 0, st.full.w as i32, st.full.h as i32, Some(mem), 0, 0, SRCCOPY);
                SelectObject(mem, old);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(mem);
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    unsafe {
        let cls = w!("PrismRegionSel");
        let wc = WNDCLASSW { lpfnWndProc: Some(sel_proc), lpszClassName: cls, hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(), ..Default::default() };
        RegisterClassW(&wc);
        let mut state = Box::new(SelState { full, sx, sy, dragging: false, p0: (0, 0), p1: (0, 0), cur: (fw / 2, fh / 2), result: None });
        let ptr: *mut SelState = &mut *state;
        let _ = state.sx;
        let _ = state.sy;
        let hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, cls, w!("Prism Select"), WS_POPUP | WS_VISIBLE, sx, sy, fw, fh, None, None, None, Some(ptr as _));
        if hwnd.is_err() {
            return None;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        state.result
    }
}

/// Pixelate normalized `[0..1]` rectangular regions in an image file.
pub fn redact_boxes(path: &std::path::Path, boxes: &[(f32, f32, f32, f32)]) -> Option<Pixels> {
    let bytes = std::fs::read(path).ok()?;
    let mut px = decode(&bytes, 0).ok()?;
    let (w, h) = (px.w as i32, px.h as i32);
    if w <= 0 || h <= 0 {
        return None;
    }
    let block = 10i32;
    for &(nx, ny, nw, nh) in boxes {
        let x0 = ((nx * w as f32).floor() as i32 - 4).clamp(0, w);
        let y0 = ((ny * h as f32).floor() as i32 - 2).clamp(0, h);
        let x1 = (((nx + nw) * w as f32).ceil() as i32 + 4).clamp(0, w);
        let y1 = (((ny + nh) * h as f32).ceil() as i32 + 2).clamp(0, h);
        let mut by = y0;
        while by < y1 {
            let ey = (by + block).min(y1);
            let mut bx = x0;
            while bx < x1 {
                let ex = (bx + block).min(x1);
                let mut sum = [0u32; 4];
                let mut cnt = 0u32;
                for yy in by..ey {
                    for xx in bx..ex {
                        let i = ((yy * w + xx) * 4) as usize;
                        for c in 0..4 {
                            sum[c] += px.bgra[i + c] as u32;
                        }
                        cnt += 1;
                    }
                }
                if cnt > 0 {
                    let avg = sum.map(|s| (s / cnt) as u8);
                    for yy in by..ey {
                        for xx in bx..ex {
                            let i = ((yy * w + xx) * 4) as usize;
                            px.bgra[i..i + 4].copy_from_slice(&avg);
                        }
                    }
                }
                bx = ex;
            }
            by = ey;
        }
    }
    Some(px)
}

/// Pixels of a GDI bitmap. Frees nothing.
pub fn from_hbitmap(b: HBITMAP) -> Option<Pixels> {
    unsafe {
        let mut m = BITMAP::default();
        if GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some(&mut m as *mut _ as _)) == 0 || m.bmWidth <= 0 || m.bmHeight == 0 {
            return None;
        }
        let (w, h) = (m.bmWidth, m.bmHeight.abs());
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut bgra = vec![0u8; w as usize * h as usize * 4];
        let dc = GetDC(None);
        let n = GetDIBits(dc, b, 0, h as u32, Some(bgra.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        (n != 0).then_some(Pixels { w: w as u32, h: h as u32, bgra })
    }
}
fn premultiply(p: &mut Pixels) {
    for q in p.bgra.as_chunks_mut::<4>().0 {
        let a = q[3] as u32;
        for c in &mut q[..3] {
            *c = (*c as u32 * a / 255) as u8;
        }
    }
}
pub fn from_hicon(icon: HICON) -> Option<Pixels> {
    unsafe {
        let mut i = ICONINFO::default();
        GetIconInfo(icon, &mut i).ok()?;
        let color = (!i.hbmColor.is_invalid()).then(|| from_hbitmap(i.hbmColor)).flatten();
        let mask = from_hbitmap(i.hbmMask);
        let _ = DeleteObject(i.hbmColor.into());
        let _ = DeleteObject(i.hbmMask.into());
        let mut p = color?;
        if p.bgra.as_chunks::<4>().0.iter().all(|q| q[3] == 0) {
            // An old icon without alpha: the mask says what is transparent.
            let m = mask?;
            for (q, m) in p.bgra.as_chunks_mut::<4>().0.iter_mut().zip(m.bgra.as_chunks::<4>().0) {
                q[3] = if m[0] == 0 { 255 } else { 0 };
            }
        }
        premultiply(&mut p);
        Some(p)
    }
}
/// Trim transparent margins, so icons from different sources end up the same size.
pub fn trim(p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    let on = |x: usize, y: usize| p.bgra[(y * w + x) * 4 + 3] > 12;
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if on(x, y) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 {
        return p;
    }
    // Keep it square and centred.
    let s = (x1 - x0).max(y1 - y0);
    if s * 100 >= w.max(h) * 92 {
        return p;
    }
    let (cx, cy) = (x0 + x1, y0 + y1);
    let mut out = vec![0u8; s * s * 4];
    for y in 0..s {
        for x in 0..s {
            let (sx, sy) = ((cx + 2 * x) as isize - s as isize, (cy + 2 * y) as isize - s as isize);
            let (sx, sy) = (sx / 2, sy / 2);
            if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                let i = (sy as usize * w + sx as usize) * 4;
                out[(y * s + x) * 4..][..4].copy_from_slice(&p.bgra[i..i + 4]);
            }
        }
    }
    Pixels { w: s as u32, h: s as u32, bgra: out }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trimming_keeps_the_drawing() {
        let mut p = Pixels { w: 32, h: 32, bgra: vec![0; 32 * 32 * 4] };
        for y in 12..20 {
            for x in 8..24 {
                p.bgra[(y * 32 + x) * 4 + 3] = 255;
            }
        }
        let t = trim(p);
        assert_eq!((t.w, t.h), (16, 16));
        assert_eq!(t.bgra.as_chunks::<4>().0.iter().filter(|q| q[3] == 255).count(), 8 * 16);
    }
    #[test]
    fn blur_keeps_brightness() {
        let mut p = Pixels { w: 40, h: 20, bgra: vec![100; 40 * 20 * 4] };
        p.blur(6);
        assert!(p.bgra.iter().all(|v| *v == 100));
        assert_eq!(p.shrink(4, 4).bgra, vec![100; 64]);
    }
}
