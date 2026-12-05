//! Interfaz gráfica de NexosOptimatus.
//! Todo lo que toca el sistema se ejecuta en hilos aparte para que la ventana no se congele.

use crate::catalogo::{self, Ajuste, Categoria, Preset, AJUSTES};
use crate::tema::{self, icono, *};
use crate::{arranque, compresion, debloat, diagnostico, hardware, informe, juegos, limpieza, memoria, monitor, motor, perfiles, restauracion, sistema};
use eframe::egui::{self, Color32, Frame, Stroke};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Cargando,
    Activo,
    Inactivo,
    Parcial,
    Trabajando,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Seccion {
    Panel,
    Presets,
    Info,
    Cat(Categoria),
    Limpieza,
    Compresion,
    Arranque,
    Apps,
    Instalar,
    Juegos,
    Herramientas,
    Configuracion,
    Acerca,
}

pub(crate) enum Msg {
    Admin(bool),
    Desfase(i64),
    Estado(&'static str, Estado),
    Servicios(HashMap<String, String>),
    Log(String),
    Diag(Box<diagnostico::Diagnostico>),
    DiagnosticoRendimiento(Box<Result<crate::diagnostico_rendimiento::Informe, String>>),
    Hardware(Vec<hardware::Seccion>),
    Zonas(Vec<limpieza::Zona>),
    Arranque(Vec<arranque::Entrada>),
    Apps(HashSet<String>),
    Juegos(Vec<juegos::Juego>),
    HerramientaFin(&'static str),
    PartidaFin(String),
    CompAnalisis(PathBuf, compresion::Analisis),
    CompProgreso(PathBuf, u64),
    CompFin(PathBuf),
    /// Lote de la cola: (hechos, total).
    LoteAvance(usize, usize),
    LoteFin,
    /// Versión de winget (None = no instalado) e IDs instalados.
    Winget(Option<String>, HashSet<String>),
    /// App que se está instalando ahora.
    WingetActual(Option<&'static str>),
    Actualizacion(crate::sistema_app::Actualizacion),
    Autoarranque(bool),
    Fin,
}

pub(crate) enum Confirmar {
    Preset(Preset),
    RevertirTodo,
    QuitarApp(usize),
    Comprimir(PathBuf, String),
    InstalarApps,
    DesinstalarApp(&'static str),
    ActualizarApps,
    ActualizarApp(&'static str),
    Limpiar,
}

#[derive(Clone)]
pub(crate) struct Canal {
    tx: Sender<Msg>,
    ctx: egui::Context,
}

impl Canal {
    pub(crate) fn enviar(&self, m: Msg) {
        let _ = self.tx.send(m);
        self.ctx.request_repaint();
    }
    pub(crate) fn log(&self, s: impl Into<String>) {
        self.enviar(Msg::Log(s.into()));
    }
    pub(crate) fn ctx_clon(&self) -> egui::Context {
        self.ctx.clone()
    }
}

pub struct App {
    pub(crate) canal: Canal,
    pub(crate) rx: Receiver<Msg>,
    pub(crate) rx_monitor: Receiver<monitor::Muestra>,
    pub(crate) monitor_hijo: Option<std::process::Child>,
    pub(crate) sec: Seccion,
    pub(crate) pestana_info: usize,
    pub(crate) pestana_limpieza: usize,
    pub(crate) en_curso: HashSet<&'static str>,
    pub(crate) admin: Option<bool>,
    pub(crate) desfase: i64,
    pub(crate) estados: HashMap<&'static str, Estado>,
    pub(crate) servicios: HashMap<String, String>,
    pub(crate) log: Vec<String>,
    pub(crate) historial: VecDeque<monitor::Muestra>,
    pub(crate) diag: Option<diagnostico::Diagnostico>,
    pub(crate) diagnostico_rendimiento: Option<Result<crate::diagnostico_rendimiento::Informe, String>>,
    pub(crate) midiendo_rendimiento: bool,
    pub(crate) hw: Option<Vec<hardware::Seccion>>,
    pub(crate) zonas: Vec<limpieza::Zona>,
    pub(crate) midiendo: bool,
    pub(crate) arranque: Option<Vec<arranque::Entrada>>,
    pub(crate) apps: Option<HashSet<String>>,
    pub(crate) juegos: Option<Vec<juegos::Juego>>,
    pub(crate) ocupado: usize,
    pub(crate) confirmar: Option<Confirmar>,
    pub(crate) filtro: String,
    pub(crate) crear_punto: bool,
    pub(crate) perfiles: HashMap<String, perfiles::Perfil>,
    pub(crate) juego_sel: Option<String>,
    pub(crate) filtro_juegos: String,
    pub(crate) en_partida: HashSet<String>,
    pub(crate) mini_monitor: bool,
    /// Medición de FPS en curso (PresentMon) y su canal.
    pub(crate) fps: Option<crate::fps::Medicion>,
    pub(crate) fps_rx: Option<Receiver<crate::fps::Evento>>,
    /// Pruebas de FPS guardadas del juego seleccionado: (juego, lista).
    pub(crate) fps_pruebas: Option<(String, Vec<crate::fps::Prueba>)>,
    pub(crate) comp_alg: compresion::Algoritmo,
    pub(crate) comp_carpetas: Vec<PathBuf>,
    pub(crate) comp_info: HashMap<PathBuf, compresion::Analisis>,
    /// Carpeta en proceso → (operación, líneas que lleva compact).
    pub(crate) comp_trabajo: HashMap<PathBuf, (&'static str, u64)>,
    pub(crate) comp_analizando: HashSet<PathBuf>,
    pub(crate) comp_ruta: String,
    /// Cambios pendientes de "Aplicar cambios".
    pub(crate) cola: motor::Cola,
    /// Progreso del lote en curso: (hechos, total).
    pub(crate) lote: Option<(usize, usize)>,
    /// Texto del buscador global de la cabecera.
    pub(crate) busqueda: String,
    /// Consola del dock desplegada.
    pub(crate) dock_abierto: bool,
    pub(crate) dock_alto: f32,
    /// Debloat: 0 = apps de Windows, 1.. = navegadores.
    pub(crate) pestana_debloat: usize,
    /// Filtro de estado en las categorías: 0 todos, 1 activos, 2 sin aplicar, 3 pendientes.
    pub(crate) filtro_estado: usize,
    /// Modo elegido en la página de modos (Ninguno = Estándar).
    pub(crate) modo_sel: Preset,
    /// winget: None = comprobando; Some(None) = no está; Some(Some(versión)).
    pub(crate) winget: Option<Option<String>>,
    pub(crate) apps_instaladas: Option<HashSet<String>>,
    pub(crate) apps_sel: HashSet<&'static str>,
    pub(crate) apps_cat: usize,
    pub(crate) apps_filtro: String,
    pub(crate) app_actual: Option<&'static str>,
    pub(crate) config: crate::config::Config,
    /// La ventana está sin el marco de Windows (tema NexWin).
    pub(crate) sin_marco: bool,
    /// Resultado de la última comprobación de versiones (None = sin comprobar).
    pub(crate) actualizacion: Option<crate::sistema_app::Actualizacion>,
    pub(crate) comprobando_version: bool,
    /// Arranque con Windows: None = comprobando.
    pub(crate) autoarranque: Option<bool>,
    pub(crate) arranque_minimizado: bool,
    /// Se abrió con --minimizado (arranque con Windows).
    pub(crate) minimizar_al_abrir: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(h) = &mut self.monitor_hijo {
            let _ = h.kill();
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        tema::instalar(&cc.egui_ctx, false);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let (tx, rx) = channel();
        let canal = Canal { tx, ctx: cc.egui_ctx.clone() };
        let (tx_m, rx_monitor) = channel();
        let ctx_m = cc.egui_ctx.clone();
        let monitor_hijo = monitor::iniciar(tx_m, move || ctx_m.request_repaint());

        let mut app = App {
            canal,
            rx,
            rx_monitor,
            monitor_hijo,
            sec: Seccion::Panel,
            pestana_info: 0,
            pestana_limpieza: 0,
            en_curso: HashSet::new(),
            admin: None,
            desfase: 0,
            estados: AJUSTES.iter().map(|a| (a.id, Estado::Cargando)).collect(),
            servicios: HashMap::new(),
            log: Vec::new(),
            historial: VecDeque::new(),
            diag: None,
            diagnostico_rendimiento: None,
            midiendo_rendimiento: false,
            hw: None,
            zonas: limpieza::zonas(),
            midiendo: false,
            arranque: None,
            apps: None,
            juegos: None,
            ocupado: 0,
            confirmar: None,
            filtro: String::new(),
            crear_punto: true,
            perfiles: perfiles::cargar(),
            juego_sel: None,
            filtro_juegos: String::new(),
            en_partida: HashSet::new(),
            mini_monitor: false,
            fps: None,
            fps_rx: None,
            fps_pruebas: None,
            comp_alg: compresion::Algoritmo::Xpress8k,
            comp_carpetas: compresion::cargar_carpetas(),
            comp_info: HashMap::new(),
            comp_trabajo: HashMap::new(),
            comp_analizando: HashSet::new(),
            comp_ruta: String::new(),
            cola: motor::Cola::default(),
            lote: None,
            busqueda: String::new(),
            dock_abierto: true,
            dock_alto: 220.0,
            pestana_debloat: 0,
            filtro_estado: 0,
            modo_sel: Preset::Equilibrado,
            winget: None,
            apps_instaladas: None,
            apps_sel: HashSet::new(),
            apps_cat: 0,
            apps_filtro: String::new(),
            app_actual: None,
            config: crate::config::Config::default(),
            sin_marco: false,
            actualizacion: None,
            comprobando_version: false,
            autoarranque: None,
            arranque_minimizado: true,
            minimizar_al_abrir: std::env::args().any(|a| a == "--minimizado"),
        };
        app.config = crate::config::cargar();
        // main.rs ya abrió la ventana sin marco si el tema guardado es NexWin.
        app.sin_marco = app.config.tema == tema::TEMA_NEXWIN;
        app.aplicar_config(&cc.egui_ctx);
        if app.config.buscar_actualizaciones {
            app.buscar_actualizacion();
        }
        app.tarea(|c| c.enviar(Msg::Autoarranque(crate::sistema_app::arranque_activo())));
        if let Ok(s) = std::env::var("NEXOS_SECCION").or_else(|_| std::env::var("TITAN_SECCION")) {
            app.sec = seccion_por_nombre(&s);
        }
        app.tarea(|c| {
            c.enviar(Msg::Desfase(sistema::desfase_horario()));
            let admin = sistema::es_admin();
            c.enviar(Msg::Admin(admin));
            c.log(if admin {
                "Iniciado como administrador."
            } else {
                "Iniciado SIN permisos de administrador: los ajustes del equipo (HKLM y servicios) fallarán."
            });
        });
        app.tarea(|c| cargar_estados(c, AJUSTES.iter().collect()));
        app.tarea(|c| c.enviar(Msg::Diag(Box::new(diagnostico::recoger(sistema::es_admin())))));
        app.tarea(|c| c.enviar(Msg::Hardware(hardware::recoger())));
        app.medir_zonas();
        app.cargar_arranque();
        app.cargar_apps();
        app.cargar_juegos();
        app.cargar_winget();
        app
    }

    pub(crate) fn tarea(&mut self, f: impl FnOnce(&Canal) + Send + 'static) {
        self.ocupado += 1;
        let c = self.canal.clone();
        std::thread::spawn(move || {
            f(&c);
            c.enviar(Msg::Fin);
        });
    }

    pub(crate) fn procesar(&mut self) {
        self.procesar_fps();
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Admin(a) => self.admin = Some(a),
                Msg::Desfase(d) => self.desfase = d,
                Msg::Estado(id, e) => {
                    self.estados.insert(id, e);
                }
                Msg::Servicios(s) => self.servicios.extend(s),
                Msg::Log(s) => {
                    self.log.push(format!("[{}]  {s}", sistema::hora(self.desfase)));
                    if self.log.len() > 500 {
                        self.log.drain(..100);
                    }
                }
                Msg::Diag(d) => self.diag = Some(*d),
                Msg::DiagnosticoRendimiento(r) => {
                    self.diagnostico_rendimiento = Some(*r);
                    self.midiendo_rendimiento = false;
                }
                Msg::Hardware(h) => self.hw = Some(h),
                Msg::Zonas(z) => {
                    self.zonas = z;
                    self.midiendo = false;
                }
                Msg::Arranque(a) => self.arranque = Some(a),
                Msg::Apps(a) => self.apps = Some(a),
                Msg::Juegos(j) => self.juegos = Some(j),
                Msg::HerramientaFin(id) => {
                    self.en_curso.remove(id);
                }
                Msg::PartidaFin(n) => {
                    self.en_partida.remove(&n);
                }
                Msg::CompAnalisis(r, a) => {
                    self.comp_analizando.remove(&r);
                    self.comp_info.insert(r, a);
                }
                Msg::CompProgreso(r, n) => {
                    if let Some(t) = self.comp_trabajo.get_mut(&r) {
                        t.1 = n;
                    }
                }
                Msg::LoteAvance(h, t) => self.lote = Some((h, t)),
                Msg::LoteFin => self.lote = None,
                Msg::Winget(v, ids) => {
                    self.winget = Some(v);
                    self.apps_instaladas = Some(ids);
                }
                Msg::WingetActual(a) => self.app_actual = a,
                Msg::Actualizacion(a) => {
                    self.comprobando_version = false;
                    if let crate::sistema_app::Actualizacion::Nueva { version, .. } = &a {
                        self.canal.log(format!("Hay una versión nueva de NexosOptimatus: {version}. Ve a Configuración para descargarla."));
                    }
                    self.actualizacion = Some(a);
                }
                Msg::Autoarranque(v) => self.autoarranque = Some(v),
                Msg::CompFin(r) => {
                    self.comp_trabajo.remove(&r);
                }
                Msg::Fin => self.ocupado = self.ocupado.saturating_sub(1),
            }
        }
        while let Ok(m) = self.rx_monitor.try_recv() {
            self.historial.push_back(m);
            if self.historial.len() > 90 {
                self.historial.pop_front();
            }
        }
    }

    // ---------- Acciones ----------

    /// Pone en la cola activar o revertir un ajuste. No toca el sistema hasta "Aplicar cambios".
    pub(crate) fn cambiar_ajuste(&mut self, a: &'static Ajuste, activar: bool) {
        let ya_es_asi = match self.estados.get(a.id) {
            Some(Estado::Activo) => activar,
            Some(Estado::Inactivo) => !activar,
            _ => false,
        };
        self.cola.poner(a.id, motor::Pendiente::Ajuste(activar), ya_es_asi);
    }

    /// Pone en la cola el tipo de inicio de un servicio (None = predeterminado de Windows).
    pub(crate) fn cambiar_servicio(&mut self, a: &'static Ajuste, valor: Option<&'static str>) {
        let actual = self.inicio_servicio(a);
        let ya_es_asi = matches!((valor, actual.as_deref()), (Some(v), Some(act)) if v.eq_ignore_ascii_case(act));
        self.cola.poner(a.id, motor::Pendiente::Servicio(valor), ya_es_asi);
    }

    /// Tipo de inicio actual del servicio de un ajuste, si está instalado.
    pub(crate) fn inicio_servicio(&self, a: &Ajuste) -> Option<String> {
        a.cambios.first().and_then(|c| c.clave_servicio()).and_then(|n| self.servicios.get(&n.to_lowercase())).cloned()
    }

    /// Cómo debe verse un interruptor: lo pendiente manda sobre el estado real.
    pub(crate) fn interruptor_visible(&self, a: &Ajuste) -> (bool, bool) {
        let on = matches!(self.estados.get(a.id), Some(Estado::Activo | Estado::Parcial));
        match self.cola.get(a.id) {
            Some(motor::Pendiente::Ajuste(v)) => (v, true),
            _ => (on, false),
        }
    }

    /// Reúne lo que necesitan las sugerencias de 1 clic.
    pub(crate) fn datos_sugerencias(&self) -> diagnostico::Datos {
        let m = self.historial.back();
        let estado = |id: &str| match self.estados.get(id) {
            Some(Estado::Activo) => Some(true),
            Some(Estado::Inactivo) => Some(false),
            _ => None,
        };
        diagnostico::Datos {
            admin: self.admin,
            // Sin el valor en el registro Windows 11 deja el Modo juego activado: solo cuenta un 0 explícito.
            modo_juego: self.diag.as_ref().map(|d| d.modo_juego.trim() != "0"),
            plan_alto: estado("plan-alto"),
            ram_pct: m.map(|m| m.ram_pct()),
            disco_libre_pct: m.map(|m| 100.0 - m.disco_pct()).filter(|_| m.is_some_and(|m| m.disco_libre_gb > 0.0)),
            privacidad_pendiente: AJUSTES
                .iter()
                .filter(|a| a.cat == Categoria::Privacidad && en_preset(a, Preset::Seguro) && self.estados.get(a.id) == Some(&Estado::Inactivo))
                .count(),
        }
    }

    pub(crate) fn ejecutar_sugerencia(&mut self, accion: diagnostico::AccionSugerida) {
        use diagnostico::AccionSugerida as A;
        match accion {
            A::Ajuste(id) => {
                if let Some(a) = catalogo::buscar(id) {
                    self.cambiar_ajuste(a, true);
                    self.aplicar_cola();
                }
            }
            A::PresetSeguro => self.confirmar = Some(Confirmar::Preset(Preset::Seguro)),
            A::Limpieza => self.sec = Seccion::Limpieza,
            A::LiberarRam => self.tarea(|c| match memoria::liberar(memoria::Modo::Espera) {
                Ok(g) => c.log(format!("RAM liberada: +{}.", limpieza::tamano(g))),
                Err(e) => c.log(format!("ERROR al liberar RAM: {e}")),
            }),
            A::Admin => {
                if sistema::reabrir_como_admin() {
                    self.canal.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    /// Aplica en un hilo todo lo que hay en la cola. El punto de restauración se crea antes del primer cambio.
    pub(crate) fn aplicar_cola(&mut self) {
        let lote = self.cola.tomar();
        if lote.is_empty() {
            return;
        }
        for (id, _) in &lote {
            self.estados.insert(id, Estado::Trabajando);
        }
        let total = lote.len();
        self.lote = Some((0, total));
        self.tarea(move |c| {
            c.log(format!("Aplicando {total} cambios…"));
            let ajustes: Vec<&'static Ajuste> = lote.iter().filter_map(|(id, _)| catalogo::buscar(id)).collect();
            if let Err(e) = asegurar_punto(c) {
                c.log(format!("ERROR: {e} -> no se aplica ningún cambio."));
                cargar_estados(c, ajustes);
                c.enviar(Msg::LoteFin);
                return;
            }
            let mut servicios = Vec::new();
            for (i, (id, p)) in lote.iter().enumerate() {
                if let Some(a) = catalogo::buscar(id) {
                    match p {
                        motor::Pendiente::Ajuste(on) => aplicar_ajuste(c, a, *on),
                        motor::Pendiente::Servicio(None) => {
                            aplicar_ajuste(c, a, false);
                            servicios.push(a);
                        }
                        motor::Pendiente::Servicio(Some(v)) => {
                            fijar_servicio(c, a, v);
                            servicios.push(a);
                        }
                    }
                }
                c.enviar(Msg::LoteAvance(i + 1, total));
            }
            if !servicios.is_empty() {
                c.enviar(Msg::Servicios(motor::leer_servicios(&nombres_servicio(&servicios))));
            }
            c.log(format!("Listo: {total} cambios aplicados. Se pueden deshacer desde Presets → Revertir todo."));
            c.enviar(Msg::LoteFin);
        });
    }

    pub(crate) fn aplicar_preset(&mut self, p: Preset) {
        let lista: Vec<&'static Ajuste> = AJUSTES.iter().filter(|a| en_preset(a, p)).collect();
        let pendientes: Vec<&'static Ajuste> =
            lista.into_iter().filter(|a| self.estados.get(a.id) != Some(&Estado::Activo)).collect();
        if pendientes.is_empty() {
            self.canal.log(format!("Preset {}: no hay ajustes pendientes.", nombre_preset(p)));
            return;
        }
        for a in &pendientes {
            self.estados.insert(a.id, Estado::Trabajando);
        }
        self.tarea(move |c| {
            let nombre = nombre_preset(p);
            let resultado = aplicar_preset_protegido(
                &pendientes,
                || {
                    if !sistema::es_admin() {
                        return Err("Pulsa «Reabrir como admin», confirma Windows y revisa el preset de nuevo.".into());
                    }
                    asegurar_punto(c)?;
                    c.log(format!("Aplicando preset {nombre}…"));
                    Ok(())
                },
                |a| aplicar_ajuste_autorizado(c, a, true),
            );
            match resultado {
                Ok((correctos, 0)) => c.log(format!("Preset {nombre}: {correctos} ajustes aplicados.")),
                Ok((correctos, errores)) => c.log(format!("ERROR: preset {nombre}: {correctos} correctos, {errores} con error. Revisa el registro.")),
                Err(e) => {
                    cargar_estados(c, pendientes);
                    c.log(format!("ERROR: preset {nombre} cancelado. No se aplicó ningún ajuste. {e}"));
                }
            }
        });
    }

    pub(crate) fn revertir_todo(&mut self) {
        let mut ids: Vec<String> = motor::leer_diario().into_keys().map(|(id, _)| id).collect();
        ids.sort();
        ids.dedup();
        let lista: Vec<&'static Ajuste> = ids.iter().filter_map(|id| catalogo::buscar(id)).collect();
        for a in &lista {
            self.estados.insert(a.id, Estado::Trabajando);
        }
        self.tarea(move |c| {
            if lista.is_empty() {
                c.log("No hay cambios registrados que revertir.");
                return;
            }
            for a in &lista {
                aplicar_ajuste(c, a, false);
            }
            c.enviar(Msg::Servicios(motor::leer_servicios(&nombres_servicio(&lista))));
            c.log("Reversión completa.");
        });
    }

    pub(crate) fn medir_zonas(&mut self) {
        self.midiendo = true;
        let mut zonas = self.zonas.clone();
        self.tarea(move |c| {
            for z in &mut zonas {
                if let Some(r) = &z.ruta {
                    if matches!(z.tipo, limpieza::Tipo::Carpeta | limpieza::Tipo::Prefijo(_) | limpieza::Tipo::Archivo) {
                        let (b, n) = limpieza::medir(r, z.tipo, limpieza::EDAD_MINIMA);
                        z.bytes = Some(b);
                        z.archivos = n;
                    }
                }
            }
            c.enviar(Msg::Zonas(zonas));
        });
    }

    pub(crate) fn limpiar(&mut self) {
        let zonas: Vec<limpieza::Zona> = self.zonas.iter().filter(|z| z.marcada).cloned().collect();
        self.tarea(move |c| {
            for z in &zonas {
                c.log(limpieza::ejecutar_zona(z));
            }
        });
        self.medir_zonas();
    }

    pub(crate) fn cargar_arranque(&mut self) {
        self.arranque = None;
        self.tarea(|c| c.enviar(Msg::Arranque(arranque::listar())));
    }

    pub(crate) fn cargar_apps(&mut self) {
        self.apps = None;
        self.tarea(|c| c.enviar(Msg::Apps(debloat::instalados())));
    }

    pub(crate) fn cargar_juegos(&mut self) {
        self.juegos = None;
        self.tarea(|c| c.enviar(Msg::Juegos(juegos::detectar())));
    }

    pub(crate) fn quitar_app(&mut self, i: usize) {
        self.tarea(move |c| {
            let app = &debloat::APPS[i];
            match debloat::quitar(app) {
                Ok(()) => c.log(format!("Quitada: {}.", app.titulo)),
                Err(e) => c.log(format!("ERROR al quitar {}: {e}", app.titulo)),
            }
            c.enviar(Msg::Apps(debloat::instalados()));
        });
    }

    pub(crate) fn exportar_informe(&mut self) {
        self.tarea(|c| {
            c.log("Generando informe…");
            let d = diagnostico::recoger(sistema::es_admin());
            let html = informe::generar(&d, &format!("Informe de {}", crate::NOMBRE));
            let ruta = motor::ruta_diario().with_file_name(format!("informe-{}.html", segundos()));
            match std::fs::write(&ruta, html) {
                Ok(()) => {
                    c.log(format!("Informe guardado en {}", ruta.display()));
                    let _ = sistema::ejecutar("explorer", &[&ruta.to_string_lossy()]);
                }
                Err(e) => c.log(format!("ERROR al guardar el informe: {e}")),
            }
            c.enviar(Msg::Diag(Box::new(d)));
        });
    }

    pub(crate) fn reiniciar_explorador(&mut self) {
        self.tarea(|c| {
            let s = sistema::powershell(
                "Stop-Process -Name explorer -Force; Start-Sleep -Seconds 2; \
                 if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer }",
            );
            c.log(if s.ok { "Explorador reiniciado." } else { "ERROR: no se pudo reiniciar el Explorador." });
        });
    }
}

// ---------- Trabajo en segundo plano ----------

pub(crate) fn seccion_por_nombre(s: &str) -> Seccion {
    match s.to_lowercase().as_str() {
        "presets" => Seccion::Presets,
        "info" => Seccion::Info,
        "privacidad" => Seccion::Cat(Categoria::Privacidad),
        "rendimiento" => Seccion::Cat(Categoria::Rendimiento),
        "gaming" => Seccion::Cat(Categoria::Gaming),
        "servicios" => Seccion::Cat(Categoria::Servicios),
        "interfaz" => Seccion::Cat(Categoria::Interfaz),
        "red" => Seccion::Cat(Categoria::Red),
        "permisos" => Seccion::Cat(Categoria::Permisos),
        "herramientas" => Seccion::Herramientas,
        "limpieza" => Seccion::Limpieza,
        "compresion" => Seccion::Compresion,
        "arranque" => Seccion::Arranque,
        "apps" => Seccion::Apps,
        "instalar" => Seccion::Instalar,
        "juegos" => Seccion::Juegos,
        "acerca" => Seccion::Acerca,
        "configuracion" => Seccion::Configuracion,
        _ => Seccion::Panel,
    }
}

pub(crate) fn en_preset(a: &Ajuste, p: Preset) -> bool {
    a.preset != Preset::Ninguno && a.preset <= p
}

pub(crate) fn nombres_servicio(lista: &[&'static Ajuste]) -> Vec<&'static str> {
    lista.iter().flat_map(|a| a.cambios.iter().filter_map(|c| c.clave_servicio())).collect()
}

pub(crate) fn calcular_estado(a: &Ajuste, svc: &HashMap<String, String>) -> Estado {
    let n = a
        .cambios
        .iter()
        .filter(|c| motor::leer(c, svc).is_some_and(|v| v.eq_ignore_ascii_case(&c.objetivo())))
        .count();
    if n == a.cambios.len() {
        Estado::Activo
    } else if n == 0 {
        Estado::Inactivo
    } else {
        Estado::Parcial
    }
}

pub(crate) fn cargar_estados(c: &Canal, lista: Vec<&'static Ajuste>) {
    let svc = motor::leer_servicios(&nombres_servicio(&lista));
    c.enviar(Msg::Servicios(svc.clone()));
    for a in lista {
        c.enviar(Msg::Estado(a.id, calcular_estado(a, &svc)));
    }
}

pub(crate) fn fijar_servicio(c: &Canal, a: &'static Ajuste, valor: &str) {
    if let Err(e) = asegurar_punto(c) {
        c.log(format!("{e} -> no se cambia \"{}\".", a.titulo));
        return;
    }
    let Some(cb) = a.cambios.first() else { return };
    let svc = motor::leer_servicios(&nombres_servicio(&[a]));
    let previo = motor::leer(cb, &svc);
    let r = motor::anotar(a.id, 0, previo.as_deref()).and_then(|_| motor::escribir(cb, Some(valor)));
    match r {
        Ok(()) => c.log(format!("{}: {}.", a.titulo, nombre_inicio(valor))),
        Err(e) => c.log(format!("ERROR en \"{}\": {e}", a.titulo)),
    }
    cargar_estados(c, vec![a]);
}

pub(crate) fn asegurar_punto(c: &Canal) -> Result<(), String> {
    match restauracion::asegurar() {
        Ok(Some(m)) => {
            c.log(m);
            Ok(())
        }
        Ok(None) => Ok(()),
        Err(e) => Err(e),
    }
}

pub(crate) fn aplicar_ajuste(c: &Canal, a: &'static Ajuste, activar: bool) {
    if let Err(e) = asegurar_punto(c) {
        c.log(format!("{e} -> no se cambia \"{}\".", a.titulo));
        cargar_estados(c, vec![a]);
        return;
    }
    aplicar_ajuste_autorizado(c, a, activar);
}

/// Ejecuta los cambios de un ajuste después de validar la protección.
fn aplicar_ajuste_autorizado(c: &Canal, a: &'static Ajuste, activar: bool) -> bool {
    let svc = motor::leer_servicios(&nombres_servicio(&[a]));
    let mut errores = Vec::new();
    if activar {
        for (i, cb) in a.cambios.iter().enumerate() {
            let previo = motor::leer(cb, &svc);
            if let Err(e) = motor::anotar(a.id, i, previo.as_deref()) {
                errores.push(format!("diario: {e}"));
                continue;
            }
            if let Err(e) = motor::escribir(cb, Some(&cb.objetivo())) {
                errores.push(e);
            }
        }
    } else {
        let diario = motor::leer_diario();
        for (i, cb) in a.cambios.iter().enumerate() {
            let destino = match diario.get(&(a.id.to_string(), i)) {
                Some(previo) => previo.clone(),
                None => cb.por_defecto(),
            };
            if let Err(e) = motor::escribir(cb, destino.as_deref()) {
                errores.push(e);
            }
        }
        if errores.is_empty() {
            motor::olvidar(a.id);
        }
    }
    if errores.is_empty() {
        c.log(format!("{} {}", if activar { "Aplicado:" } else { "Revertido:" }, a.titulo));
    } else {
        c.log(format!("ERROR en \"{}\": {}", a.titulo, errores.join(" | ")));
    }
    cargar_estados(c, vec![a]);
    errores.is_empty()
}

/// Preflight una sola vez. Si falla, no llama a la función que modifica el equipo.
fn aplicar_preset_protegido<T>(
    ajustes: &[T],
    verificar: impl FnOnce() -> Result<(), String>,
    mut aplicar: impl FnMut(&T) -> bool,
) -> Result<(usize, usize), String> {
    if ajustes.is_empty() {
        return Ok((0, 0));
    }
    verificar()?;
    let correctos = ajustes.iter().filter(|a| aplicar(a)).count();
    Ok((correctos, ajustes.len() - correctos))
}

#[cfg(test)]
mod pruebas_preset_protegido {
    use super::aplicar_preset_protegido;
    use std::cell::Cell;

    #[test]
    fn permiso_o_restauracion_denegados_no_aplican_nada() {
        let intentos = Cell::new(0);
        let ejecuciones = Cell::new(0);
        let resultado = aplicar_preset_protegido(&[1, 2, 3], || {
            intentos.set(intentos.get() + 1);
            Err("permiso denegado".into())
        }, |_| {
            ejecuciones.set(ejecuciones.get() + 1);
            true
        });
        assert!(resultado.is_err());
        assert_eq!(intentos.get(), 1);
        assert_eq!(ejecuciones.get(), 0);
    }

    #[test]
    fn los_fallos_individuales_no_cuentan_como_aplicados() {
        let intentos = Cell::new(0);
        let resultado = aplicar_preset_protegido(&[true, false, true], || {
            intentos.set(intentos.get() + 1);
            Ok(())
        }, |exito| *exito);
        assert_eq!(resultado.unwrap(), (2, 1));
        assert_eq!(intentos.get(), 1);
    }
}

pub(crate) fn nombre_preset(p: Preset) -> &'static str {
    match p {
        Preset::Seguro => "L1 · Blindaje de privacidad",
        Preset::Equilibrado => "L2 · Ajuste equilibrado",
        Preset::Rendimiento => "L3 · Baja latencia",
        Preset::Gaming => "L4 · Competitivo",
        Preset::Ninguno => "L0 · Fábrica",
    }
}

pub(crate) fn nombre_inicio(v: &str) -> &'static str {
    match v.to_lowercase().as_str() {
        "automatic" => "Automático",
        "manual" => "Manual",
        "disabled" => "Desactivado",
        "boot" | "system" => "Sistema",
        _ => "Desconocido",
    }
}

pub(crate) fn segundos() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub(crate) fn estilo_categoria(c: Categoria) -> (&'static str, Color32) {
    match c {
        Categoria::Privacidad => (icono::SHIELD_CHECK, VERDE),
        Categoria::Rendimiento => (icono::ROCKET_LAUNCH, c_acento()),
        Categoria::Gaming => (icono::GAME_CONTROLLER, VIOLETA),
        Categoria::Servicios => (icono::GEAR_SIX, CIAN),
        Categoria::Interfaz => (icono::LAYOUT, ROSA),
        Categoria::Red => (icono::GLOBE, AMBAR),
        Categoria::Permisos => (icono::LOCK_KEY, ROJO),
        Categoria::Navegadores => (icono::GLOBE, CIAN),
    }
}

pub(crate) fn color_pct(p: f32) -> Color32 {
    if p >= 85.0 { ROJO } else if p >= 70.0 { AMBAR } else { VERDE }
}

// ---------- Dibujo ----------

impl eframe::App for App {
    // La ventana principal pinta su fondo; el monitor flotante define su propia opacidad.
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { [0.0; 4] }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.procesar();
        tema::sincronizar_windows(ui.ctx());
        if self.minimizar_al_abrir {
            self.minimizar_al_abrir = false;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        restauracion::ACTIVADO.store(self.crear_punto, Ordering::Relaxed);
        if self.crear_punto != self.config.punto_restauracion {
            self.config.punto_restauracion = self.crear_punto;
            crate::config::guardar(&self.config);
        }
        self.recibir_arrastradas(ui.ctx());
        self.sincronizar_marco(ui.ctx());

        if tema::es_nexwin() {
            egui::Panel::top("barra_titulo")
                .exact_size(crate::ui::ALTO_BARRA)
                .resizable(false)
                .frame(Frame::new().fill(c_lateral()).inner_margin(egui::Margin { left: 10, right: 6, top: 4, bottom: 4 }).stroke(Stroke::new(1.0, c_borde())))
                .show(ui, |ui| self.barra_titulo(ui));
        }

        egui::Panel::left("lateral")
            .exact_size(232.0)
            .resizable(false)
            .frame(Frame::new().fill(c_lateral()).inner_margin(egui::Margin { left: 14, right: 14, top: 18, bottom: 14 }))
            .show(ui, |ui| self.lateral(ui));

        egui::Panel::bottom("registro")
            .exact_size(self.alto_dock(ui.available_height()))
            .resizable(false)
            .frame(Frame::new().fill(c_lateral()).inner_margin(egui::Margin::symmetric(18, 10)))
            .show(ui, |ui| self.registro(ui));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(c_fondo()).inner_margin(egui::Margin { left: 26, right: 26, top: 22, bottom: 8 }))
            .show(ui, |ui| {
                self.cabecera(ui);
                ui.add_space(14.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if !self.busqueda.trim().is_empty() {
                        self.resultados_busqueda(ui);
                        return;
                    }
                    match self.sec {
                        Seccion::Panel => self.panel(ui),
                        Seccion::Presets => self.presets(ui),
                        Seccion::Info => self.info(ui),
                        Seccion::Cat(c) => self.categoria(ui, c),
                        Seccion::Limpieza => self.limpieza(ui),
                        Seccion::Compresion => self.seccion_compresion(ui),
                        Seccion::Arranque => self.seccion_arranque(ui),
                        Seccion::Apps => self.seccion_apps(ui),
                        Seccion::Instalar => self.seccion_instalar(ui),
                        Seccion::Juegos => self.seccion_juegos(ui),
                        Seccion::Herramientas => self.seccion_herramientas(ui),
                        Seccion::Acerca => self.acerca(ui),
                        Seccion::Configuracion => self.configuracion(ui),
                    }
                    ui.add_space(12.0);
                });
            });

        let ctx = ui.ctx().clone();
        self.dialogo(&ctx);
        if self.mini_monitor {
            self.ventana_mini(&ctx);
        }
        if self.sin_marco {
            crate::ui::bordes_redimensionables(&ctx);
        }
    }
}
