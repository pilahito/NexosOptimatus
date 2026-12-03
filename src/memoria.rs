//! Liberar RAM: vacía la memoria "en espera" (caché que Windows guarda y a veces tarda en soltar)
//! y, opcionalmente, recorta la memoria de trabajo de los procesos.
//!
//! Código propio. Usa la llamada de Windows NtSetSystemInformation(SystemMemoryListInformation),
//! la misma que documentan Mem Reduct (henrypp, GPL-3.0) y WinMemoryCleaner (IgorMundstein, GPL-3.0).
//! Necesita permisos de administrador.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    /// Toda la memoria en espera (lo que hace ISLC).
    Espera,
    /// Recorta la memoria de trabajo de todos los procesos (más agresivo: las apps vuelven a cargar páginas).
    Procesos,
}

/// RAM libre y total en bytes.
#[cfg(windows)]
pub fn estado() -> (u64, u64) {
    #[repr(C)]
    struct MemoryStatusEx {
        longitud: u32,
        carga: u32,
        total_fisica: u64,
        libre_fisica: u64,
        total_pagina: u64,
        libre_pagina: u64,
        total_virtual: u64,
        libre_virtual: u64,
        libre_extendida: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(estado: *mut MemoryStatusEx) -> i32;
    }
    let mut m: MemoryStatusEx = unsafe { std::mem::zeroed() };
    m.longitud = std::mem::size_of::<MemoryStatusEx>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (0, 0);
    }
    (m.libre_fisica, m.total_fisica)
}

#[cfg(not(windows))]
pub fn estado() -> (u64, u64) {
    (0, 0)
}

#[cfg(windows)]
mod nativo {
    pub type Handle = *mut core::ffi::c_void;

    #[repr(C)]
    pub struct Luid {
        pub bajo: u32,
        pub alto: i32,
    }
    #[repr(C)]
    pub struct TokenPrivileges {
        pub cuenta: u32,
        pub luid: Luid,
        pub atributos: u32,
    }

    pub const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
    pub const TOKEN_QUERY: u32 = 0x0008;
    pub const SE_PRIVILEGE_ENABLED: u32 = 0x0002;
    pub const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;
    pub const MEMORY_EMPTY_WORKING_SETS: u32 = 2;
    pub const MEMORY_PURGE_STANDBY_LIST: u32 = 4;

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetCurrentProcess() -> Handle;
        pub fn CloseHandle(h: Handle) -> i32;
        pub fn GetLastError() -> u32;
    }
    #[link(name = "advapi32")]
    extern "system" {
        pub fn OpenProcessToken(proceso: Handle, acceso: u32, token: *mut Handle) -> i32;
        pub fn LookupPrivilegeValueW(sistema: *const u16, nombre: *const u16, luid: *mut Luid) -> i32;
        pub fn AdjustTokenPrivileges(
            token: Handle,
            desactivar_todos: i32,
            nuevo: *const TokenPrivileges,
            longitud: u32,
            anterior: *mut TokenPrivileges,
            devuelto: *mut u32,
        ) -> i32;
    }
    #[link(name = "ntdll")]
    extern "system" {
        pub fn NtSetSystemInformation(clase: u32, info: *mut core::ffi::c_void, longitud: u32) -> i32;
    }
}

/// Activa un privilegio en el proceso actual (los administradores lo tienen, pero desactivado).
#[cfg(windows)]
fn activar_privilegio(nombre: &str) -> Result<(), String> {
    use nativo::*;
    let ancho: Vec<u16> = nombre.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut token: Handle = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return Err(format!("no se pudo abrir el token (error {})", GetLastError()));
        }
        let mut luid = Luid { bajo: 0, alto: 0 };
        let ok = LookupPrivilegeValueW(std::ptr::null(), ancho.as_ptr(), &mut luid) != 0;
        let mut res = Err(format!("privilegio {nombre} desconocido"));
        if ok {
            let tp = TokenPrivileges { cuenta: 1, luid, atributos: SE_PRIVILEGE_ENABLED };
            AdjustTokenPrivileges(token, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
            // AdjustTokenPrivileges devuelve éxito aunque no asigne el privilegio: se mira GetLastError.
            res = match GetLastError() {
                0 => Ok(()),
                1300 => Err(format!("hace falta ejecutar NexosOptimatus como administrador ({nombre})")),
                e => Err(format!("no se pudo activar {nombre} (error {e})")),
            };
        }
        CloseHandle(token);
        res
    }
}

/// Ejecuta la limpieza. Devuelve los bytes de RAM libre ganados.
#[cfg(windows)]
pub fn liberar(modo: Modo) -> Result<u64, String> {
    use nativo::*;
    activar_privilegio("SeProfileSingleProcessPrivilege")?;
    if modo == Modo::Procesos {
        activar_privilegio("SeIncreaseQuotaPrivilege")?;
    }
    let antes = estado().0;
    let mut comando: u32 = match modo {
        Modo::Espera => MEMORY_PURGE_STANDBY_LIST,
        Modo::Procesos => MEMORY_EMPTY_WORKING_SETS,
    };
    let st = unsafe {
        NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &mut comando as *mut u32 as *mut core::ffi::c_void, 4)
    };
    if st != 0 {
        return Err(format!("Windows rechazó la operación (NTSTATUS 0x{:08X})", st as u32));
    }
    Ok(estado().0.saturating_sub(antes))
}

#[cfg(not(windows))]
pub fn liberar(_modo: Modo) -> Result<u64, String> {
    Err("solo disponible en Windows".into())
}

/// Para el modo automático durante una partida: ¿queda poca RAM libre?
pub fn poca_ram(libre: u64, total: u64, umbral: f32) -> bool {
    total > 0 && (libre as f64 / total as f64) < umbral as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umbral_de_ram() {
        assert!(poca_ram(1, 100, 0.15));
        assert!(!poca_ram(50, 100, 0.15));
        assert!(!poca_ram(0, 0, 0.15), "sin datos no se dispara");
    }
}
