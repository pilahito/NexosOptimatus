//! Informe HTML con barras de uso de RAM por proceso.

use crate::diagnostico::Diagnostico;

pub fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn generar(d: &Diagnostico, titulo: &str) -> String {
    let max = d.procesos.iter().map(|p| p.mb).max().unwrap_or(1).max(1);
    let filas: String = d
        .procesos
        .iter()
        .map(|p| {
            let w = (p.mb * 100 / max).min(100);
            format!(
                "<tr><td>{}</td><td class='n'>{} MB</td><td class='b'><div style='width:{w}%'></div></td></tr>\n",
                escapar(&p.nombre),
                p.mb
            )
        })
        .collect();
    let lista = |v: &[String]| -> String {
        if v.is_empty() {
            "<li>Nada detectado</li>".into()
        } else {
            v.iter().map(|x| format!("<li>{}</li>", escapar(x))).collect()
        }
    };
    let pct = d.ram_uso_pct();
    format!(
        r#"<!DOCTYPE html><html lang="es"><head><meta charset="utf-8"><title>{t}</title>
<style>
body{{font-family:Segoe UI,Arial,sans-serif;margin:24px;background:#0f1115;color:#e6e6e6}}
h1{{color:#7cc4ff}} h2{{color:#9fb3c8;font-size:1.05em;margin-top:24px}}
.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px}}
.card{{background:#191c22;border-radius:10px;padding:12px 16px}}
.k{{color:#8a94a6;font-size:.85em}} .v{{font-size:1.1em;margin-top:4px}}
table{{width:100%;border-collapse:collapse}} td{{padding:4px 8px;border-bottom:1px solid #262a33}}
.n{{text-align:right;white-space:nowrap}} .b{{width:55%}}
.b div{{height:12px;border-radius:3px;background:#4a9eff}}
.ram{{height:14px;background:#262a33;border-radius:7px;overflow:hidden}}
.ram div{{height:100%;width:{pct}%;background:{color}}}
</style></head><body>
<h1>{t}</h1>
<div class="grid">
<div class="card"><div class="k">Sistema</div><div class="v">{so}</div></div>
<div class="card"><div class="k">Administrador</div><div class="v">{admin}</div></div>
<div class="card"><div class="k">CPU</div><div class="v">{cpu}</div></div>
<div class="card"><div class="k">GPU</div><div class="v">{gpu}</div></div>
<div class="card"><div class="k">RAM ({pct} % en uso)</div><div class="v">{libre:.1} GB libres de {total:.1} GB</div><div class="ram"><div></div></div></div>
<div class="card"><div class="k">Plan de energía</div><div class="v">{plan}</div></div>
<div class="card"><div class="k">Modo juego</div><div class="v">{mj}</div></div>
</div>
<h2>Procesos que más RAM usan</h2><table>{filas}</table>
<h2>Discos</h2><ul>{discos}</ul>
<h2>Juegos detectados</h2><ul>{juegos}</ul>
</body></html>"#,
        t = escapar(titulo),
        so = escapar(&d.so),
        admin = if d.admin { "Sí" } else { "No" },
        cpu = escapar(&d.cpu),
        gpu = escapar(&d.gpu),
        libre = d.ram_libre_gb,
        total = d.ram_total_gb,
        color = if pct >= 85 { "#ff6b6b" } else if pct >= 70 { "#ffb84d" } else { "#4ade80" },
        plan = escapar(&d.plan_energia),
        mj = escapar(&d.modo_juego),
        discos = lista(&d.discos),
        juegos = lista(&d.juegos),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostico::Proceso;

    #[test]
    fn escapa_y_dibuja_barras() {
        let d = Diagnostico {
            ram_total_gb: 32.0,
            ram_libre_gb: 4.0,
            procesos: vec![
                Proceso { nombre: "<script>".into(), mb: 1000 },
                Proceso { nombre: "b".into(), mb: 500 },
            ],
            ..Default::default()
        };
        let h = generar(&d, "Prueba");
        assert!(h.contains("&lt;script&gt;"));
        assert!(!h.contains("<script>"));
        assert!(h.contains("width:100%"));
        assert!(h.contains("width:50%"));
        assert!(h.contains("#ff6b6b")); // 88 % -> rojo
    }
}
