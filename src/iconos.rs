//! Iconos de aplicaciones ya instaladas. No se ejecutan los binarios ni se descargan imágenes.
use std::path::{Path, PathBuf};

pub fn exe_del_manifiesto(raiz: &Path, archivo: &str) -> Option<PathBuf> {
    use std::path::Component;
    let r = Path::new(archivo);
    if !r.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    if !r.extension().and_then(|v| v.to_str()).is_some_and(|s| s.eq_ignore_ascii_case("exe")) {
        return None;
    }
    let base = raiz.canonicalize().ok()?;
    // Comprueba también enlaces/junctions, pero conserva la ruta Win32 normal
    // al entregarla al extractor de recursos.
    let p = raiz.join(r);
    let resultado = p.canonicalize().ok()?;
    (resultado.starts_with(&base) && p.is_file()).then_some(p)
}

#[cfg(windows)]
pub fn png_del_exe(path: &Path, cache: &Path) -> Option<PathBuf> {
    use std::ffi::c_void;
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    type Handle = *mut c_void;
    #[repr(C)]
    struct BitmapInfo {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bits: u16,
        compression: u32,
        image_size: u32,
        ppm_x: i32,
        ppm_y: i32,
        colors: u32,
        important: u32,
        first_color: u32,
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHDefExtractIconW(file: *const u16, index: i32, flags: u32, large: *mut Handle, small: *mut Handle, sizes: u32) -> i32;
        fn ExtractIconExW(file: *const u16, index: i32, large: *mut Handle, small: *mut Handle, count: u32) -> u32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn DeleteDC(dc: Handle) -> i32;
        fn CreateDIBSection(dc: Handle, info: *const BitmapInfo, usage: u32, data: *mut *mut c_void, section: Handle, offset: u32) -> Handle;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn DeleteObject(object: Handle) -> i32;
        fn GdiFlush() -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn DrawIconEx(dc: Handle, x: i32, y: i32, icon: Handle, w: i32, h: i32, step: u32, brush: Handle, flags: u32) -> i32;
        fn DestroyIcon(icon: Handle) -> i32;
    }

    const SIDE: i32 = 64;
    let mut hash = DefaultHasher::new();
    let meta = path.metadata().ok()?;
    path.hash(&mut hash);
    meta.len().hash(&mut hash);
    meta.modified().ok().hash(&mut hash);
    let out = cache.join(format!("winicon-v1-{:016x}.png", hash.finish()));
    if out.is_file() {
        return Some(out);
    }
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let rgba = unsafe {
        let mut icon = null_mut();
        if SHDefExtractIconW(name.as_ptr(), 0, 0, &mut icon, null_mut(), SIDE as u32) != 0 || icon.is_null() {
            if !icon.is_null() { DestroyIcon(icon); }
            icon = null_mut();
            if ExtractIconExW(name.as_ptr(), 0, &mut icon, null_mut(), 1) != 1 || icon.is_null() {
                if !icon.is_null() { DestroyIcon(icon); }
                return None;
            }
        }
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            DestroyIcon(icon);
            return None;
        }
        let info = BitmapInfo {
            size: 40, width: SIDE, height: -SIDE, planes: 1, bits: 32, compression: 0,
            image_size: 0, ppm_x: 0, ppm_y: 0, colors: 0, important: 0, first_color: 0,
        };
        let mut data = null_mut();
        let dib = CreateDIBSection(dc, &info, 0, &mut data, null_mut(), 0);
        let result = if !dib.is_null() && !data.is_null() {
            let previous = SelectObject(dc, dib);
            if previous.is_null() || previous as isize == -1 {
                None
            } else {
                // Componer sobre negro y blanco recupera transparencia incluso con máscaras antiguas.
                let pixels = std::slice::from_raw_parts_mut(data.cast::<u32>(), (SIDE * SIDE) as usize);
                pixels.fill(0);
                let black_ok = DrawIconEx(dc, 0, 0, icon, SIDE, SIDE, 0, null_mut(), 3) != 0;
                GdiFlush();
                let black = pixels.to_vec();
                pixels.fill(0x00ff_ffff);
                let white_ok = DrawIconEx(dc, 0, 0, icon, SIDE, SIDE, 0, null_mut(), 3) != 0;
                GdiFlush();
                let colors = (black_ok && white_ok).then(|| {
                    let mut rgba = Vec::with_capacity(pixels.len() * 4);
                    for (&b, &w) in black.iter().zip(pixels.iter()) {
                        let shift = |v: u32, s: u32| ((v >> s) & 255) as i32;
                        let delta: i32 = [16, 8, 0].into_iter()
                            .map(|s| (shift(w, s) - shift(b, s)).clamp(0, 255)).sum();
                        let alpha = 255 - (delta + 1) / 3;
                        for s in [16, 8, 0] {
                            let col = if alpha > 0 { (shift(b, s) * 255 / alpha).min(255) } else { 0 };
                            rgba.push(col as u8);
                        }
                        rgba.push(alpha as u8);
                    }
                    rgba
                });
                SelectObject(dc, previous);
                colors
            }
        } else {
            None
        };
        if !dib.is_null() { DeleteObject(dib); }
        DeleteDC(dc);
        DestroyIcon(icon);
        result?
    };
    if !rgba.chunks_exact(4).any(|p| p[3] > 0) { return None; }
    std::fs::create_dir_all(cache).ok()?;
    image::save_buffer(&out, &rgba, SIDE as u32, SIDE as u32, image::ColorType::Rgba8).ok()?;
    Some(out)
}

#[cfg(not(windows))]
pub fn png_del_exe(_path: &Path, _cache: &Path) -> Option<PathBuf> { None }

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn rechaza_rutas_fuera_del_juego() {
        let base = std::env::temp_dir();
        for r in ["..\\x.exe", "C:\\Windows\\notepad.exe", "\\x.exe", "x.cmd", ""] {
            assert!(exe_del_manifiesto(&base, r).is_none());
        }
    }

    #[test]
    fn icono_de_epic_real_si_se_proporciona_la_ruta() {
        let Some(exe) = std::env::var_os("NEXOS_PRUEBA_EPIC_EXE").map(PathBuf::from) else { return };
        let cache = std::env::temp_dir().join(format!("nexos-epic-test-{}", std::process::id()));
        let png = png_del_exe(&exe, &cache).expect("extraer el recurso real del juego");
        let arte = image::open(png).expect("PNG real de Epic").to_rgba8();
        assert_eq!(arte.dimensions(), (64, 64));
        assert!(arte.pixels().any(|p| p[3] > 0));
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn obtiene_un_icono_nativo_sin_ejecutarlo() {
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let cache = std::env::temp_dir().join(format!("nexos-winicon-test-{}", std::process::id()));
        let png = png_del_exe(&system.join("shell32.dll"), &cache).expect("icono estándar de Windows");
        let img = image::open(png).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (64, 64));
        assert!(img.pixels().any(|p| p[3] == 255));
        assert!(img.pixels().any(|p| p[3] == 0));
        let _ = std::fs::remove_dir_all(cache);
    }
}
