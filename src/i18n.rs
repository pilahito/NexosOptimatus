//! Idiomas de la interfaz: español (base), inglés, chino simplificado, ruso y japonés.
//! `t("texto en español")` devuelve la traducción del idioma elegido; si falta, deja el español.
//! `tf("{} de {}", &[a, b])` hace lo mismo con huecos.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::OnceLock;

/// (código, nombre en su propio idioma)
pub const IDIOMAS: [(&str, &str); 5] = [("es", "Español"), ("en", "English"), ("zh", "中文（简体）"), ("ru", "Русский"), ("ja", "日本語")];

static IDIOMA: AtomicUsize = AtomicUsize::new(0);

pub fn elegir(i: usize) {
    IDIOMA.store(i.min(IDIOMAS.len() - 1), Relaxed);
}

pub fn actual() -> usize {
    IDIOMA.load(Relaxed)
}

/// ¿El idioma necesita una fuente con caracteres CJK?
pub fn necesita_cjk(i: usize) -> bool {
    IDIOMAS.get(i).is_some_and(|(c, _)| matches!(*c, "zh" | "ja"))
}

fn mapa() -> &'static HashMap<&'static str, [&'static str; 4]> {
    static M: OnceLock<HashMap<&'static str, [&'static str; 4]>> = OnceLock::new();
    M.get_or_init(|| TABLA.iter().map(|(es, en, zh, ru, ja)| (*es, [*en, *zh, *ru, *ja])).collect())
}

pub fn t(es: &'static str) -> &'static str {
    let i = actual();
    if i == 0 {
        return es;
    }
    mapa().get(es).map(|v| v[i - 1]).unwrap_or(es)
}

/// Traduce una plantilla y rellena cada «{}» con los argumentos, en orden.
pub fn tf(es: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut partes = t(es).split("{}");
    if let Some(p) = partes.next() {
        out.push_str(p);
    }
    for (i, p) in partes.enumerate() {
        if let Some(a) = args.get(i) {
            out.push_str(&a.to_string());
        }
        out.push_str(p);
    }
    out
}

/// (español, inglés, chino, ruso, japonés)
static TABLA: &[(&str, &str, &str, &str, &str)] = &[
    // --- Menú lateral ---
    ("GENERAL", "GENERAL", "常规", "ОБЩЕЕ", "全般"),
    ("SISTEMA", "SYSTEM", "系统", "СИСТЕМА", "システム"),
    ("UTILIDADES", "UTILITIES", "工具", "УТИЛИТЫ", "ユーティリティ"),
    ("APLICACIÓN", "APPLICATION", "应用", "ПРИЛОЖЕНИЕ", "アプリ"),
    ("Panel", "Dashboard", "仪表盘", "Панель", "ダッシュボード"),
    ("Modos", "Profiles", "模式", "Режимы", "プロファイル"),
    ("Información", "Information", "系统信息", "Информация", "システム情報"),
    ("Limpieza", "Cleanup", "清理", "Очистка", "クリーンアップ"),
    ("Compresión", "Compression", "压缩", "Сжатие", "圧縮"),
    ("Arranque", "Startup", "启动项", "Автозагрузка", "スタートアップ"),
    ("Debloat", "Debloat", "精简", "Удаление лишнего", "不要なアプリの削除"),
    ("Instalar apps", "Install apps", "安装应用", "Установка приложений", "アプリのインストール"),
    ("Lanzador de juegos", "Game launcher", "游戏启动器", "Запуск игр", "ゲームランチャー"),
    ("Herramientas", "Tools", "工具箱", "Инструменты", "ツール"),
    ("Configuración", "Settings", "设置", "Настройки", "設定"),
    ("Acerca de", "About", "关于", "О программе", "アプリについて"),
    ("Administrador", "Administrator", "管理员", "Администратор", "管理者"),
    ("Usuario estándar", "Standard user", "标准用户", "Обычный пользователь", "標準ユーザー"),
    ("Comprobando…", "Checking…", "检查中…", "Проверка…", "確認中…"),
    // --- Categorías ---
    ("Privacidad", "Privacy", "隐私", "Приватность", "プライバシー"),
    ("Rendimiento", "Performance", "性能", "Быстродействие", "パフォーマンス"),
    ("Gaming", "Gaming", "游戏", "Игры", "ゲーム"),
    ("Servicios", "Services", "服务", "Службы", "サービス"),
    ("Interfaz", "Interface", "界面", "Интерфейс", "インターフェース"),
    ("Red", "Network", "网络", "Сеть", "ネットワーク"),
    ("Permisos", "Permissions", "权限", "Разрешения", "権限"),
    ("Navegadores", "Browsers", "浏览器", "Браузеры", "ブラウザー"),
    // --- Cabecera ---
    ("Buscar ajuste…  Ctrl+K", "Search setting…  Ctrl+K", "搜索设置…  Ctrl+K", "Поиск настройки…  Ctrl+K", "設定を検索…  Ctrl+K"),
    ("Aplicar cambios", "Apply changes", "应用更改", "Применить", "変更を適用"),
    ("Descartar", "Discard", "放弃", "Отменить", "変更を破棄"),
    ("Reabrir como admin", "Reopen as admin", "以管理员身份重新打开", "Перезапуск от админа", "管理者として開き直す"),
    ("Admin", "Admin", "管理员", "Админ", "管理者"),
    ("Búsqueda", "Search", "搜索", "Поиск", "検索"),
    ("{} resultados", "{} results", "{} 个结果", "Результатов: {}", "{} 件の結果"),
    ("Estado del equipo en tiempo real", "Live system status", "实时系统状态", "Состояние системы в реальном времени", "システムの状態をリアルタイムで表示"),
    ("Cada modo incluye el anterior", "Each profile includes the previous one", "每个模式都包含上一个", "Каждый режим включает предыдущий", "各プロファイルには前のプロファイルの設定が含まれます"),
    ("Hardware y sistema, solo lectura", "Hardware and system, read only", "硬件与系统（只读）", "Оборудование и система, только чтение", "ハードウェアとシステム（読み取り専用）"),
    ("{} ajustes · todos reversibles", "{} settings · all reversible", "{} 项设置 · 全部可还原", "Настроек: {} · все обратимы", "{} 件の設定 · すべて元に戻せます"),
    ("Archivos temporales con más de 24 horas", "Temporary files older than 24 hours", "超过 24 小时的临时文件", "Временные файлы старше 24 часов", "作成から24時間以上経過した一時ファイル"),
    ("Juegos y programas ocupan menos sin dejar de funcionar", "Games and programs take less space and keep working", "游戏和程序占用更少空间且照常运行", "Игры и программы занимают меньше места и работают как прежде", "ゲームやアプリをそのまま使いながらディスク容量を節約"),
    ("Programas que se abren al iniciar Windows", "Programs that open when Windows starts", "随 Windows 启动的程序", "Программы, запускаемые вместе с Windows", "Windows の起動時に開くプログラム"),
    ("Apps preinstaladas y navegadores", "Preinstalled apps and browsers", "预装应用和浏览器", "Предустановленные приложения и браузеры", "プリインストールアプリとブラウザー"),
    ("239 programas · winget oficial de Microsoft", "239 programs · Microsoft's official winget", "239 个程序 · 微软官方 winget", "239 программ · официальный winget от Microsoft", "239 本のプログラム · Microsoft 公式の winget"),
    ("Steam, Epic Games y Prism Launcher", "Steam, Epic Games and Prism Launcher", "Steam、Epic Games 和 Prism Launcher", "Steam, Epic Games и Prism Launcher", "Steam、Epic Games、Prism Launcher"),
    ("Reparaciones de Windows y herramientas internas", "Windows repairs and built-in tools", "Windows 修复和内置工具", "Восстановление Windows и встроенные инструменты", "Windows の修復と標準ツール"),
    ("Idioma, tema, arranque y actualizaciones", "Language, theme, startup and updates", "语言、主题、启动和更新", "Язык, тема, автозапуск и обновления", "言語、テーマ、自動起動、更新"),
    // --- Dock inferior ---
    ("Actividad", "Activity", "活动", "Журнал", "アクティビティ"),
    ("Punto de restauración antes del primer cambio", "Restore point before the first change", "首次更改前创建还原点", "Точка восстановления перед первым изменением", "最初の変更の前に復元ポイントを作成"),
    ("Punto creado", "Point created", "已创建还原点", "Точка создана", "復元ポイントを作成しました"),
    ("Copiar", "Copy", "复制", "Копировать", "コピー"),
    ("Listo", "Ready", "就绪", "Готово", "準備完了"),
    ("Trabajando ({})", "Working ({})", "处理中 ({})", "Выполняется ({})", "処理中（{}）"),
    ("Aplicando {}/{}", "Applying {}/{}", "正在应用 {}/{}", "Применение {}/{}", "適用中 {}/{}"),
    ("{} pendientes", "{} pending", "{} 项待应用", "Ожидают: {}", "{} 件が保留中"),
    ("Sin actividad todavía.", "No activity yet.", "暂无活动。", "Пока ничего не произошло.", "アクティビティはまだありません。"),
    // --- Panel ---
    ("Disco C:", "Drive C:", "C 盘", "Диск C:", "C: ドライブ"),
    ("Liberar RAM", "Free RAM", "释放内存", "Освободить ОЗУ", "メモリを解放"),
    ("Monitor flotante", "Floating monitor", "悬浮监视器", "Плавающий монитор", "フローティングモニター"),
    ("Ocultar monitor", "Hide monitor", "隐藏监视器", "Скрыть монитор", "モニターを非表示"),
    ("Lanzador", "Launcher", "启动器", "Лаунчер", "ランチャー"),
    ("Blindar privacidad", "Harden privacy", "加固隐私", "Защитить приватность", "プライバシーを強化"),
    ("Informe HTML", "HTML report", "HTML 报告", "Отчёт HTML", "HTML レポート"),
    ("Uso del sistema", "System usage", "系统使用情况", "Загрузка системы", "システム使用率"),
    ("Últimos 3 minutos · se actualiza cada 2 s", "Last 3 minutes · updates every 2 s", "最近 3 分钟 · 每 2 秒刷新", "Последние 3 минуты · обновление каждые 2 с", "過去3分間 · 2秒ごとに更新"),
    ("Sistema", "System", "系统", "Система", "システム"),
    ("Optimización", "Optimization", "优化", "Оптимизация", "最適化"),
    ("Lo que más RAM usa", "Top RAM usage", "内存占用最多", "Больше всего ОЗУ", "メモリ使用量が多いアプリ"),
    ("de {} ajustes activos", "of {} settings active", "/ {} 项设置已启用", "из {} настроек включено", "/ {} 件の設定が有効"),
    ("Sin avisos pendientes", "No pending warnings", "没有待处理的提示", "Нет предупреждений", "保留中の警告はありません"),
    ("{} sugerencias", "{} suggestions", "{} 条建议", "Советов: {}", "{} 件の提案"),
    ("Recogiendo datos…", "Collecting data…", "正在收集数据…", "Сбор данных…", "データを収集中…"),
    ("Plan de energía", "Power plan", "电源计划", "Схема питания", "電源プラン"),
    ("Modo juego", "Game Mode", "游戏模式", "Игровой режим", "ゲーム モード"),
    ("Juegos detectados", "Detected games", "检测到的游戏", "Найденные игры", "検出されたゲーム"),
    // --- Modos ---
    ("Fábrica", "Factory", "出厂", "Заводской", "初期設定"),
    ("Blindaje de privacidad", "Privacy hardening", "隐私加固", "Защита приватности", "プライバシー強化"),
    ("Ajuste equilibrado", "Balanced tuning", "均衡调优", "Сбалансированная настройка", "バランス調整"),
    ("Baja latencia", "Low latency", "低延迟", "Низкая задержка", "低遅延"),
    ("Competitivo", "Competitive", "竞技", "Соревновательный", "対戦向け"),
    ("Valores de fábrica de Windows", "Windows factory values", "Windows 出厂设置", "Заводские значения Windows", "Windows の既定値"),
    ("Privacidad · sin riesgo", "Privacy · no risk", "隐私 · 无风险", "Приватность · без риска", "プライバシー · 低リスク"),
    ("L1 + ajuste suave", "L1 + light tuning", "L1 + 轻度调优", "L1 + мягкая настройка", "L1 ＋ 軽めの調整"),
    ("L2 + menos latencia de sistema", "L2 + lower system latency", "L2 + 更低系统延迟", "L2 + меньше системная задержка", "L2 ＋ システムの遅延を低減"),
    ("L3 + latencia mínima en juegos", "L3 + minimum gaming latency", "L3 + 游戏最低延迟", "L3 + минимальная задержка в играх", "L3 ＋ ゲームの遅延を最小化"),
    ("Deshace todo lo que haya cambiado NexosOptimatus y deja Windows como lo instaló Microsoft.",
        "Undoes everything NexosOptimatus changed and leaves Windows as Microsoft installed it.",
        "撤销 NexosOptimatus 所做的全部更改，恢复为微软安装时的状态。",
        "Отменяет все изменения NexosOptimatus и возвращает Windows в исходное состояние.",
        "NexosOptimatus による変更をすべて元に戻し、Windows を Microsoft の既定状態に戻します。"),
    ("Menos telemetría, sin anuncios, sugerencias ni apps promocionadas. No toca el rendimiento, la red ni los juegos.",
        "Less telemetry, no ads, suggestions or promoted apps. Does not touch performance, network or games.",
        "减少遥测，去除广告、建议和推广应用。不影响性能、网络和游戏。",
        "Меньше телеметрии, без рекламы, советов и продвигаемых приложений. Не трогает производительность, сеть и игры.",
        "テレメトリを減らし、広告、おすすめ、宣伝アプリを無効にします。性能、ネットワーク、ゲームの設定は変更しません。"),
    ("Todo lo de L1 más plan de alto rendimiento, Modo juego, sin grabación en segundo plano y sin hibernación.",
        "Everything in L1 plus High performance plan, Game Mode, no background recording and no hibernation.",
        "包含 L1 全部内容，另加高性能电源计划、游戏模式、关闭后台录制和休眠。",
        "Всё из L1, плюс схема «Высокая производительность», игровой режим, без фоновой записи и гибернации.",
        "L1 に加えて、高パフォーマンス電源プランとゲーム モードを有効にし、バックグラウンド録画と休止状態を無効にします。"),
    ("Todo lo de L2 más menos animaciones y transparencias, núcleos de CPU siempre despiertos, sin freno de energía para las apps y PCIe sin ahorro.",
        "Everything in L2 plus fewer animations and transparency, CPU cores always awake, no power throttling for apps and PCIe without power saving.",
        "包含 L2 全部内容，另加减少动画和透明效果、CPU 核心始终唤醒、应用不受电源节流、PCIe 不节能。",
        "Всё из L2, плюс меньше анимаций и прозрачности, ядра ЦП всегда активны, без ограничения питания приложений и PCIe без энергосбережения.",
        "L2 に加えて、アニメーションと透明効果を減らし、CPU コアを常に起動した状態にします。アプリの電力制限と PCIe の省電力も無効にします。"),
    ("Todo lo de L3 más planificación de GPU por hardware, prioridad para juegos, ratón sin aceleración, USB sin suspensión, juegos en ventana optimizados y red sin límite multimedia.",
        "Everything in L3 plus hardware GPU scheduling, game priority, no mouse acceleration, no USB suspend, optimized windowed games and no multimedia network limit.",
        "包含 L3 全部内容，另加硬件加速 GPU 计划、游戏优先级、关闭鼠标加速、USB 不挂起、窗口化游戏优化和取消多媒体网络限制。",
        "Всё из L3, плюс аппаратное планирование GPU, приоритет игр, без ускорения мыши, без приостановки USB, оптимизация оконных игр и без сетевого лимита мультимедиа.",
        "L3 に加えて、GPU のハードウェア スケジューリングとゲームの優先処理、ウィンドウ モードの最適化を有効にします。マウス加速、USB の選択的中断、マルチメディアのネットワーク制限は無効にします。"),
    ("si algo va raro o quieres empezar de cero.", "if something feels off or you want to start over.", "系统异常或想从头开始时。", "если что-то не так или хотите начать заново.", "動作に違和感がある場合や、最初からやり直したい場合に。"),
    ("cualquier PC, también uno de trabajo o de la familia.", "any PC, including a work or family one.", "任何电脑，包括工作或家用电脑。", "любой ПК, в том числе рабочий или семейный.", "仕事用や家族共用の PC を含む、あらゆる PC に。"),
    ("uso diario: estudiar, navegar, ver series y jugar de vez en cuando.", "daily use: studying, browsing, watching shows and casual gaming.", "日常使用：学习、上网、看剧和偶尔玩游戏。", "повседневное использование: учёба, интернет, сериалы и игры время от времени.", "学習、ウェブ閲覧、動画視聴、ときどきゲームをするなどの日常使いに。"),
    ("PC de sobremesa siempre enchufado. Consume algo más de luz.", "desktop PC always plugged in. Uses a bit more power.", "始终接电的台式机。耗电略高。", "настольный ПК, всегда подключённый к сети. Потребляет немного больше энергии.", "常に電源につないでいるデスクトップ PC に。消費電力はやや増えます。"),
    ("partidas competitivas donde cada milisegundo cuenta.", "competitive matches where every millisecond counts.", "每一毫秒都重要的竞技对局。", "соревновательные матчи, где важна каждая миллисекунда.", "わずかな遅延差も重要な対戦ゲームに。"),
    ("Actual", "Current", "当前", "Текущий", "使用中"),
    ("Recomendado", "Recommended", "推荐", "Рекомендуется", "おすすめ"),
    ("{} ajustes", "{} settings", "{} 项设置", "Настроек: {}", "{} 件の設定"),
    ("perfil {}", "profile {}", "模式 {}", "режим {}", "プロファイル {}"),
    ("Aplicar {}", "Apply {}", "应用 {}", "Применить {}", "{} を適用"),
    ("Volver a Fábrica (L0)", "Back to Factory (L0)", "恢复出厂 (L0)", "Вернуть заводские (L0)", "初期設定（L0）に戻す"),
    ("Para quién: {}", "Who it's for: {}", "适用于：{}", "Для кого: {}", "対象：{}"),
    ("ajustes ya puestos", "settings already applied", "项设置已应用", "настроек уже применено", "件は適用済み"),
    ("Qué cambia", "What changes", "更改内容", "Что меняется", "変更内容"),
    ("En color: lo que añade este modo respecto al anterior.", "In color: what this profile adds over the previous one.", "彩色标记：本模式相对上一模式新增的内容。", "Цветом: что этот режим добавляет к предыдущему.", "前のプロファイルから追加される項目は色付きで表示されます。"),
    ("Ten en cuenta", "Keep in mind", "注意事项", "Учтите", "注意事項"),
    ("Sin efectos secundarios conocidos.", "No known side effects.", "没有已知副作用。", "Известных побочных эффектов нет.", "既知の副作用はありません。"),
    ("Todo se puede deshacer: elige Fábrica (L0) o apaga cualquier ajuste suelto. Antes del primer cambio se crea el punto de restauración.",
        "Everything can be undone: choose Factory (L0) or switch off any single setting. A restore point is created before the first change.",
        "一切均可撤销：选择出厂 (L0) 或关闭任意单项设置。首次更改前会创建还原点。",
        "Всё можно отменить: выберите «Заводской» (L0) или выключите любую настройку. Перед первым изменением создаётся точка восстановления.",
        "初期設定（L0）を選ぶか、個々の設定を無効にすれば元に戻せます。最初の変更の前に復元ポイントが作成されます。"),
    // --- Categorías: pestañas ---
    ("Todos", "All", "全部", "Все", "すべて"),
    ("Activos", "Active", "已启用", "Включены", "有効"),
    ("Desactivados", "Disabled", "已禁用", "Отключены", "無効"),
    ("Sin aplicar", "Not applied", "未应用", "Не применены", "未適用"),
    ("Pendientes", "Pending", "待应用", "Ожидают", "保留中"),
    ("Buscar ajuste…", "Search setting…", "搜索设置…", "Поиск настройки…", "設定を検索…"),
    ("Nada en esta pestaña.", "Nothing in this tab.", "此标签页为空。", "На этой вкладке пусто.", "このタブには項目がありません。"),
    ("{} de {} activos", "{} of {} active", "{} / {} 已启用", "{} из {} включено", "{} / {} 件が有効"),
    ("{} de {} desactivados", "{} of {} disabled", "{} / {} 已禁用", "{} из {} отключено", "{} / {} 件が無効"),
    ("Reiniciar Explorador", "Restart Explorer", "重启资源管理器", "Перезапустить Проводник", "エクスプローラーを再起動"),
    // --- Configuración ---
    ("Idioma", "Language", "语言", "Язык", "言語"),
    ("Idioma de la interfaz. Los textos de cada ajuste se traducirán en próximas versiones.",
        "Interface language. The text of each setting will be translated in upcoming versions.",
        "界面语言。各项设置的说明文字将在后续版本中翻译。",
        "Язык интерфейса. Описания отдельных настроек будут переведены в следующих версиях.",
        "表示言語です。個別の設定については、今後のバージョンで説明文を翻訳する予定です。"),
    ("Tema", "Theme", "主题", "Тема", "テーマ"),
    ("Color de acento", "Accent color", "强调色", "Цвет акцента", "アクセントカラー"),
    ("Medianoche", "Midnight", "午夜", "Полночь", "ミッドナイト"),
    ("OLED negro", "OLED black", "OLED 纯黑", "OLED чёрная", "OLED ブラック"),
    ("Grafito", "Graphite", "石墨", "Графит", "グラファイト"),
    ("Bosque", "Forest", "森林", "Лес", "フォレスト"),
    ("Cerrar", "Close", "关闭", "Закрыть", "閉じる"),
    ("Minimizar", "Minimize", "最小化", "Свернуть", "最小化"),
    ("Maximizar", "Maximize", "最大化", "Развернуть", "最大化"),
    ("Restaurar", "Restore", "还原", "Восстановить", "元に戻す"),
    ("Azul", "Blue", "蓝色", "Синий", "青"),
    ("Violeta", "Violet", "紫色", "Фиолетовый", "紫"),
    ("Cian", "Cyan", "青色", "Голубой", "シアン"),
    ("Verde", "Green", "绿色", "Зелёный", "緑"),
    ("Rosa", "Pink", "粉色", "Розовый", "ピンク"),
    ("Naranja", "Orange", "橙色", "Оранжевый", "オレンジ"),
    ("Iniciar con Windows", "Start with Windows", "随 Windows 启动", "Запуск вместе с Windows", "Windows と同時に起動"),
    ("Se abre al iniciar sesión, ya como administrador y sin aviso de UAC (tarea programada).",
        "Opens when you sign in, already as administrator and without a UAC prompt (scheduled task).",
        "登录时自动打开，直接以管理员身份运行且无 UAC 提示（计划任务）。",
        "Открывается при входе в систему сразу с правами администратора и без запроса UAC (задача планировщика).",
        "サインイン時に、UAC の確認なしで管理者として起動します（タスク スケジューラを使用）。"),
    ("Abrir minimizada", "Start minimized", "启动时最小化", "Запускать свёрнутым", "最小化して起動"),
    ("Activado", "Enabled", "已启用", "Включено", "有効"),
    ("Desactivado", "Disabled", "已禁用", "Отключено", "無効"),
    ("Actualizaciones", "Updates", "更新", "Обновления", "更新"),
    ("Buscar actualizaciones al abrir la app", "Check for updates when the app opens", "打开应用时检查更新", "Проверять обновления при запуске", "アプリの起動時に更新を確認"),
    ("Buscar ahora", "Check now", "立即检查", "Проверить сейчас", "今すぐ確認"),
    ("Versión instalada: {}", "Installed version: {}", "当前版本：{}", "Установленная версия: {}", "インストール済みのバージョン：{}"),
    ("Estás al día ({}).", "You're up to date ({}).", "已是最新版本（{}）。", "Установлена последняя версия ({}).", "最新版（{}）を使用しています。"),
    ("Hay una versión nueva: {}", "A new version is available: {}", "有新版本：{}", "Доступна новая версия: {}", "新しいバージョンがあります：{}"),
    ("Descargar", "Download", "下载", "Скачать", "ダウンロード"),
    ("Aún no hay versiones publicadas en GitHub.", "No versions published on GitHub yet.", "GitHub 上尚未发布任何版本。", "На GitHub пока нет опубликованных версий.", "GitHub ではまだバージョンが公開されていません。"),
    ("No se pudo comprobar: {}", "Could not check: {}", "无法检查：{}", "Не удалось проверить: {}", "確認できませんでした：{}"),
    ("Apoya el proyecto", "Support the project", "支持本项目", "Поддержите проект", "プロジェクトを支援"),
    ("NexosOptimatus es gratis y de código abierto, sin muros de pago. Si te ayuda, puedes invitar a un café al autor.",
        "NexosOptimatus is free and open source, with no paywalls. If it helps you, you can buy the author a coffee.",
        "NexosOptimatus 免费开源，没有付费墙。如果对你有帮助，可以请作者喝杯咖啡。",
        "NexosOptimatus бесплатный и с открытым кодом, без платных функций. Если он вам помог, можете угостить автора кофе.",
        "NexosOptimatus は無料のオープンソース アプリで、有料機能はありません。役に立ったら、作者にコーヒーをおごることができます。"),
    ("Donar en Ko-fi", "Donate on Ko-fi", "在 Ko-fi 上捐赠", "Поддержать на Ko-fi", "Ko-fi で寄付"),
    ("Código fuente", "Source code", "源代码", "Исходный код", "ソースコード"),
    ("Seguridad", "Safety", "安全", "Безопасность", "安全性"),
    ("El repositorio de GitHub no está disponible para esta compilación.",
        "The GitHub repository is not available for this build.",
        "此版本无法访问 GitHub 仓库。",
        "Репозиторий GitHub недоступен для этой сборки.",
        "このビルドでは GitHub リポジトリを利用できません。"),
    ("Chino simplificado", "Simplified Chinese", "简体中文", "Китайский (упрощённый)", "簡体字中国語"),
    ("Japonés", "Japanese", "日语", "Японский", "日本語"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabla_completa_y_sin_repetidos() {
        let mut vistos = std::collections::HashSet::new();
        for (es, en, zh, ru, ja) in TABLA {
            assert!(vistos.insert(*es), "repetida: {es}");
            for x in [en, zh, ru, ja] {
                assert!(!x.trim().is_empty(), "falta traducción de {es}");
            }
            let huecos = es.matches("{}").count();
            for x in [en, zh, ru, ja] {
                assert_eq!(x.matches("{}").count(), huecos, "huecos distintos en «{x}»");
            }
        }
    }

    #[test]
    fn traduce_y_rellena() {
        elegir(1);
        assert_eq!(t("Limpieza"), "Cleanup");
        assert_eq!(tf("{} de {} activos", &[&3, &10]), "3 of 10 active");
        assert_eq!(t("texto sin traducir"), "texto sin traducir");
        elegir(3);
        assert_eq!(tf("{} resultados", &[&5]), "Результатов: 5");
        elegir(4);
        assert_eq!(t("Limpieza"), "クリーンアップ");
        assert_eq!(tf("{} de {} activos", &[&3, &10]), "3 / 10 件が有効");
        assert_eq!(t("texto sin traducir"), "texto sin traducir");
        assert!(necesita_cjk(4));
        elegir(0);
        assert_eq!(t("Limpieza"), "Limpieza");
    }
}
