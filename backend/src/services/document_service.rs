use serde::Serialize;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct DocumentData {
    // Empresa
    pub empresa:           String,
    pub nit_empresa:       String,
    pub direccion:         String,
    pub telefono:          String,
    // Tercero
    pub tercero:           String,
    pub nit_tercero:       String,
    pub telefono_tercero:  String,
    pub direccion_tercero: String,
    // Documento
    pub consecutivo:       String,
    pub fecha:             String,
    pub concepto:          String,
    pub doc_type:          String,
    pub valor:             String,       // total final
    pub subtotal:          String,       // antes de retención
    pub retencion_pct:     String,       // "3.50"
    pub retencion_valor:   String,       // valor retenido
    pub valor_letras:      String,
    pub forma_pago:        String,
    pub tipo_pago:         String,       // "contado" | "crédito"
    pub fecha_vencimiento: String,       // fecha límite de pago (crédito)
    pub estado:            String,
    pub texto_legal:       String,
    pub notas:             String,
    pub template_body:     String,
    pub usuario:           String,
    // Ítems detallados
    pub items:             Vec<DocumentItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocumentItem {
    pub description: String,
    pub quantity:    f64,
    pub unit_price:  String,
    pub subtotal:    String,
}

// ── Render de plantilla con variables ────────────────────────

pub fn render_template(template: &str, data: &DocumentData) -> String {
    template
        .replace("{{consecutivo}}",        &data.consecutivo)
        .replace("{{fecha}}",              &data.fecha)
        .replace("{{empresa}}",            &data.empresa)
        .replace("{{nit_empresa}}",        &data.nit_empresa)
        .replace("{{direccion}}",          &data.direccion)
        .replace("{{telefono}}",           &data.telefono)
        .replace("{{tercero}}",            &data.tercero)
        .replace("{{nit_tercero}}",        &data.nit_tercero)
        .replace("{{telefono_tercero}}",   &data.telefono_tercero)
        .replace("{{direccion_tercero}}",  &data.direccion_tercero)
        .replace("{{concepto}}",           &data.concepto)
        .replace("{{valor}}",              &data.valor)
        .replace("{{subtotal}}",           &data.subtotal)
        .replace("{{retencion_pct}}",      &data.retencion_pct)
        .replace("{{retencion_valor}}",    &data.retencion_valor)
        .replace("{{valor_letras}}",       &data.valor_letras)
        .replace("{{forma_pago}}",         &data.forma_pago)
        .replace("{{tipo_pago}}",          &data.tipo_pago)
        .replace("{{fecha_vencimiento}}", &data.fecha_vencimiento)
        .replace("{{tipo_pago}}",          &data.tipo_pago)
        .replace("{{fecha_vencimiento}}",  &data.fecha_vencimiento)
        .replace("{{texto_legal}}",        &data.texto_legal)
        .replace("{{tipo}}",               &data.doc_type)
}

// ── PDF con estructura legal correcta Colombia ───────────────

pub fn generate_pdf_bytes(data: &DocumentData) -> Result<Vec<u8>, AppError> {
    use printpdf::*;

    let (doc, page1, layer1) = PdfDocument::new(
        format!("Cuenta de Cobro {}", data.consecutivo),
        Mm(216.0), Mm(279.0), "Capa 1",
    );
    let layer   = doc.get_page(page1).get_layer(layer1);
    let bold    = doc.add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{}", e)))?;
    let regular = doc.add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{}", e)))?;

    // Si hay plantilla configurada, usarla
    if !data.template_body.is_empty() {
        let body = render_template(&data.template_body, data);
        let mut y = 262.0f32;
        // Título
        layer.use_text(
            format!("CUENTA DE COBRO No. {}", data.consecutivo),
            15.0, Mm(20.0), Mm(y), &bold,
        );
        y -= 10.0;
        for line in body.lines() {
            if y < 25.0 { break; }
            let trimmed = line.trim();
            if trimmed.is_empty() { y -= 4.0; continue; }
            let is_header = trimmed.len() < 50
                && trimmed == trimmed.to_uppercase()
                && trimmed.chars().any(|c| c.is_alphabetic());
            for sub in wrap_text(trimmed, if is_header { 85 } else { 95 }) {
                if y < 25.0 { break; }
                if is_header {
                    layer.use_text(sub, 10.0, Mm(20.0), Mm(y), &bold);
                } else {
                    layer.use_text(sub, 9.0, Mm(20.0), Mm(y), &regular);
                }
                y -= 5.5;
            }
        }
        return doc.save_to_bytes()
            .map_err(|e| AppError::Internal(anyhow::anyhow!("PDF: {}", e)));
    }

    // ── Estructura por defecto ────────────────────────────────

    let mut y = 262.0f32;
    let lh    = 5.5f32;
    let lh_sm = 4.8f32;

    // Título + fecha
    layer.use_text(
        format!("CUENTA DE COBRO No. {}", data.consecutivo),
        14.0, Mm(20.0), Mm(y), &bold,
    );
    layer.use_text(&data.fecha, 10.0, Mm(130.0), Mm(y), &regular);
    y -= 8.0;

    // Datos de la empresa
    for line in wrap_text(&data.empresa, 70) {
        layer.use_text(line, 10.5, Mm(20.0), Mm(y), &bold);
        y -= lh;
    }
    layer.use_text(format!("NIT: {}", data.nit_empresa), 9.5, Mm(20.0), Mm(y), &regular);
    y -= lh_sm;
    if !data.direccion.is_empty() {
        layer.use_text(&data.direccion, 9.0, Mm(20.0), Mm(y), &regular);
        y -= lh_sm;
    }
    if !data.telefono.is_empty() {
        layer.use_text(format!("Tel: {}", data.telefono), 9.0, Mm(20.0), Mm(y), &regular);
        y -= lh_sm;
    }
    y -= 3.0;

    // Debe a: tercero
    layer.use_text("Debe a:", 10.5, Mm(20.0), Mm(y), &bold);
    y -= lh;
    layer.use_text(&data.tercero.to_uppercase(), 11.0, Mm(20.0), Mm(y), &bold);
    y -= lh;
    layer.use_text(&data.nit_tercero, 9.5, Mm(20.0), Mm(y), &regular);
    y -= lh_sm;
    y -= 3.0;

    // La suma de
    layer.use_text("La suma de:", 10.0, Mm(20.0), Mm(y), &bold);
    y -= lh;
    let monto_texto = format!("{} ($ {})", data.valor_letras.to_uppercase(), data.valor);
    for line in wrap_text(&monto_texto, 90) {
        layer.use_text(line, 10.0, Mm(20.0), Mm(y), &bold);
        y -= lh;
    }
    y -= 3.0;

    // Por concepto de
    layer.use_text("Por concepto de:", 10.0, Mm(20.0), Mm(y), &bold);
    y -= lh;

    // ── Tabla de ítems ──────────────────────────────────────
    if !data.items.is_empty() {
        // Cabecera tabla
        layer.use_text("Descripción", 8.5, Mm(20.0), Mm(y), &bold);
        layer.use_text("Cant.", 8.5, Mm(120.0), Mm(y), &bold);
        layer.use_text("Valor unit.", 8.5, Mm(140.0), Mm(y), &bold);
        layer.use_text("Subtotal", 8.5, Mm(165.0), Mm(y), &bold);
        y -= 1.0;
        layer.use_text("─────────────────────────────────────────────────────────────────────────────────────────────────", 7.0, Mm(20.0), Mm(y), &regular);
        y -= 4.5;

        for item in &data.items {
            if y < 80.0 { break; }
            for (idx, line) in wrap_text(&item.description, 55).iter().enumerate() {
                layer.use_text(line.clone(), 8.5, Mm(20.0), Mm(y - idx as f32 * 4.5), &regular);
            }
            if item.quantity != 1.0 {
                layer.use_text(format!("{:.0}", item.quantity), 8.5, Mm(120.0), Mm(y), &regular);
            }
            layer.use_text(&item.unit_price, 8.5, Mm(140.0), Mm(y), &regular);
            layer.use_text(&item.subtotal,   8.5, Mm(165.0), Mm(y), &regular);
            let desc_lines = wrap_text(&item.description, 55).len();
            y -= (desc_lines as f32 * 4.5).max(5.0);
        }

        // Línea divisoria
        layer.use_text("─────────────────────────────────────────────────────────────────────────────────────────────────", 7.0, Mm(20.0), Mm(y), &regular);
        y -= 5.0;

        // Subtotal
        layer.use_text("Sub total", 9.0, Mm(140.0), Mm(y), &bold);
        layer.use_text(format!("$ {}", data.subtotal), 9.0, Mm(165.0), Mm(y), &regular);
        y -= lh;

        // Retención
        if data.retencion_pct != "0" && data.retencion_pct != "0.00" {
            layer.use_text(
                format!("Retención en la fuente ({}%)", data.retencion_pct),
                9.0, Mm(120.0), Mm(y), &regular,
            );
            layer.use_text(format!("$ {}", data.retencion_valor), 9.0, Mm(165.0), Mm(y), &regular);
            y -= lh;
        }

        // Total
        layer.use_text("─────────────────────────────────────────────────────────────────────────────────────────────────", 7.0, Mm(20.0), Mm(y), &regular);
        y -= 4.0;
        layer.use_text("TOTAL", 10.0, Mm(140.0), Mm(y), &bold);
        layer.use_text(format!("$ {}", data.valor), 10.0, Mm(165.0), Mm(y), &bold);
        y -= 6.0;
    } else {
        // Sin ítems — mostrar concepto libre
        for line in wrap_text(&data.concepto, 90) {
            if y < 80.0 { break; }
            layer.use_text(line, 9.5, Mm(20.0), Mm(y), &regular);
            y -= lh_sm;
        }
        y -= 3.0;
        layer.use_text("Valor:", 9.5, Mm(20.0), Mm(y), &bold);
        layer.use_text(format!("$ {}", data.valor), 9.5, Mm(70.0), Mm(y), &regular);
        y -= lh;
    }

    // Forma de pago
    y -= 2.0;
    layer.use_text("Forma de pago:", 9.5, Mm(20.0), Mm(y), &bold);
    layer.use_text(&data.forma_pago, 9.5, Mm(70.0), Mm(y), &regular);
    y -= 6.0;

    // Texto legal
    if !data.texto_legal.is_empty() {
        for line in wrap_text(&data.texto_legal, 92).iter().take(5) {
            if y < 70.0 { break; }
            layer.use_text(line.clone(), 7.5, Mm(20.0), Mm(y), &regular);
            y -= 4.5;
        }
        y -= 2.0;
    }

    // Firma del TERCERO
    let firma_y = y.min(65.0);
    layer.use_text("Atentamente,", 9.5, Mm(20.0), Mm(firma_y), &regular);
    layer.use_text("___________________________", 9.5, Mm(20.0), Mm(firma_y - 8.0), &regular);
    layer.use_text(&data.tercero.to_uppercase(), 9.5, Mm(20.0), Mm(firma_y - 14.0), &bold);
    layer.use_text(&data.nit_tercero, 8.5, Mm(20.0), Mm(firma_y - 19.0), &regular);
    if !data.telefono_tercero.is_empty() {
        layer.use_text(format!("Celular: {}", data.telefono_tercero), 8.5, Mm(20.0), Mm(firma_y - 24.0), &regular);
    }
    if !data.direccion_tercero.is_empty() {
        layer.use_text(format!("Dirección: {}", data.direccion_tercero), 8.5, Mm(20.0), Mm(firma_y - 29.0), &regular);
    }

    doc.save_to_bytes().map_err(|e| AppError::Internal(anyhow::anyhow!("PDF: {}", e)))
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        let mut current = String::new();
        for word in words {
            if current.len() + word.len() + 1 > max_chars && !current.is_empty() {
                lines.push(current.trim().to_string());
                current = String::new();
            }
            if !current.is_empty() { current.push(' '); }
            current.push_str(word);
        }
        if !current.is_empty() { lines.push(current.trim().to_string()); }
    }
    if lines.is_empty() { lines.push(text.to_string()); }
    lines
}

// ── XML ──────────────────────────────────────────────────────

pub fn generate_xml(data: &DocumentData) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<cuenta_de_cobro>
  <consecutivo>{c}</consecutivo>
  <fecha>{f}</fecha>
  <tipo>{dt}</tipo>
  <estado>{est}</estado>
  <empresa>
    <nombre>{emp}</nombre>
    <nit>{nit}</nit>
    <direccion>{dir}</direccion>
    <telefono>{tel}</telefono>
  </empresa>
  <tercero>
    <nombre>{t}</nombre>
    <identificacion>{tid}</identificacion>
    <telefono>{ttel}</telefono>
    <direccion>{tdir}</direccion>
  </tercero>
  <detalle>
    <concepto><![CDATA[{con}]]></concepto>
    <valor><numerico>{val}</numerico><letras><![CDATA[{vl}]]></letras><moneda>COP</moneda></valor>
    <forma_pago>{fp}</forma_pago>
  </detalle>
  <notas><![CDATA[{notas}]]></notas>
  <texto_legal><![CDATA[{tl}]]></texto_legal>
</cuenta_de_cobro>"#,
        c    = data.consecutivo, f = data.fecha, dt = data.doc_type, est = data.estado,
        emp  = escape_xml(&data.empresa),        nit  = escape_xml(&data.nit_empresa),
        dir  = escape_xml(&data.direccion),      tel  = escape_xml(&data.telefono),
        t    = escape_xml(&data.tercero),        tid  = escape_xml(&data.nit_tercero),
        ttel = escape_xml(&data.telefono_tercero), tdir = escape_xml(&data.direccion_tercero),
        con  = data.concepto, val = data.valor,  vl   = data.valor_letras,
        fp   = escape_xml(&data.forma_pago),     notas = data.notas, tl = data.texto_legal,
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;")
}

// ── CSV ──────────────────────────────────────────────────────

pub fn generate_csv(accounts: &[DocumentData]) -> Result<String, AppError> {
    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "consecutivo","fecha","empresa","nit_empresa",
        "tercero","identificacion_tercero",
        "tipo_cuenta","concepto",
        "valor","valor_letras","forma_pago","estado","notas",
    ]).map_err(|e| AppError::Internal(anyhow::anyhow!("CSV: {}", e)))?;

    for a in accounts {
        wtr.write_record([
            &a.consecutivo, &a.fecha, &a.empresa, &a.nit_empresa,
            &a.tercero, &a.nit_tercero,
            &a.doc_type, &a.concepto,
            &a.valor, &a.valor_letras, &a.forma_pago, &a.estado, &a.notas,
        ]).map_err(|e| AppError::Internal(anyhow::anyhow!("CSV row: {}", e)))?;
    }
    let data = wtr.into_inner()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("CSV flush: {}", e)))?;
    String::from_utf8(data)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("CSV UTF-8: {}", e)))
}
