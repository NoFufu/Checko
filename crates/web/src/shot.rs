//! Screenshots: shrink a picture to a small JPEG (so it fits in local storage and
//! sync) and read the text from it (OCR).
//!
//! The text recognition is Tesseract.js (German). It is loaded from a CDN the first
//! time it is needed (a few MB, then cached by the browser). The picture is read
//! inside the browser and never sent to a server of ours.

use checko_core::TextItem;
use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

const PDFJS_URL: &str = "https://cdn.jsdelivr.net/npm/pdfjs-dist@3.11.174/build/pdf.min.js";
const PDFJS_WORKER_URL: &str =
    "https://cdn.jsdelivr.net/npm/pdfjs-dist@3.11.174/build/pdf.worker.min.js";
const TESSERACT_URL: &str = "https://cdn.jsdelivr.net/npm/tesseract.js@5/dist/tesseract.min.js";
/// Wider pictures are scaled down to this width (text stays readable).
const MAX_WIDTH: f64 = 1500.0;
/// At most this many screenshots per entry (keeps the sync small).
pub const MAX_IMAGES: usize = 3;

fn err(e: JsValue) -> String {
    e.as_string()
        .or_else(|| {
            Reflect::get(&e, &"message".into())
                .ok()
                .and_then(|m| m.as_string())
        })
        .unwrap_or_else(|| "unbekannter Fehler".into())
}

/// Picture file → JPEG data URL, at most `MAX_WIDTH` wide.
pub async fn shrink(file: &web_sys::File) -> Result<String, String> {
    if !file.type_().starts_with("image/") {
        return Err("Das ist keine Bilddatei.".into());
    }
    let url = web_sys::Url::create_object_url_with_blob(file).map_err(err)?;
    let result = async {
        let img = HtmlImageElement::new().map_err(err)?;
        img.set_src(&url);
        JsFuture::from(img.decode()).await.map_err(err)?;
        let (w, h) = (img.natural_width() as f64, img.natural_height() as f64);
        if w < 1.0 || h < 1.0 {
            return Err("Das Bild ist leer.".to_string());
        }
        let scale = (MAX_WIDTH / w).min(1.0);
        let doc = web_sys::window()
            .and_then(|w| w.document())
            .ok_or("kein Dokument")?;
        let canvas: HtmlCanvasElement = doc
            .create_element("canvas")
            .map_err(err)?
            .dyn_into()
            .map_err(|_| "kein Canvas")?;
        canvas.set_width((w * scale).round() as u32);
        canvas.set_height((h * scale).round() as u32);
        let ctx: CanvasRenderingContext2d = canvas
            .get_context("2d")
            .map_err(err)?
            .ok_or("kein Zeichenbereich")?
            .dyn_into()
            .map_err(|_| "kein Zeichenbereich")?;
        // white behind transparent PNGs, otherwise they turn black as JPEG
        ctx.set_fill_style_str("#ffffff");
        ctx.fill_rect(0.0, 0.0, w * scale, h * scale);
        ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, w * scale, h * scale)
            .map_err(err)?;
        canvas
            .to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(0.8))
            .map_err(err)
    }
    .await;
    let _ = web_sys::Url::revoke_object_url(&url);
    result
}

async fn load_tesseract() -> Result<JsValue, String> {
    load_global(TESSERACT_URL, "Tesseract").await
}

/// Loads a script from a CDN once and returns its global object (e.g. `Tesseract`).
async fn load_global(url: &str, name: &str) -> Result<JsValue, String> {
    let win = web_sys::window().ok_or("kein Fenster")?;
    if let Ok(t) = Reflect::get(&win, &name.into()) {
        if !t.is_undefined() {
            return Ok(t);
        }
    }
    let doc = win.document().ok_or("kein Dokument")?;
    let script = doc.create_element("script").map_err(err)?;
    script.set_attribute("src", url).map_err(err)?;
    let promise = Promise::new(&mut |resolve, reject| {
        let ok = Closure::once_into_js(move || {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let fail = Closure::once_into_js(move || {
            let _ = reject.call0(&JsValue::NULL);
        });
        let _ = script.add_event_listener_with_callback("load", ok.unchecked_ref());
        let _ = script.add_event_listener_with_callback("error", fail.unchecked_ref());
        if let Some(head) = doc.head() {
            let _ = head.append_child(&script);
        }
    });
    JsFuture::from(promise)
        .await
        .map_err(|_| "Die Lese-Hilfe konnte nicht geladen werden. Bist du online?".to_string())?;
    Reflect::get(&win, &name.into()).map_err(err)
}

fn get(obj: &JsValue, key: &str) -> Result<JsValue, String> {
    Reflect::get(obj, &key.into()).map_err(err)
}

fn call(obj: &JsValue, method: &str, arg: &JsValue) -> Result<JsValue, String> {
    let f: Function = get(obj, method)?
        .dyn_into()
        .map_err(|_| format!("{method} fehlt"))?;
    f.call1(obj, arg).map_err(err)
}

/// Text of a PDF with the position of every piece (the plan is a table).
pub async fn read_pdf(file: &web_sys::File) -> Result<Vec<TextItem>, String> {
    let pdfjs = load_global(PDFJS_URL, "pdfjsLib").await?;
    let worker_opts = get(&pdfjs, "GlobalWorkerOptions")?;
    Reflect::set(&worker_opts, &"workerSrc".into(), &PDFJS_WORKER_URL.into()).map_err(err)?;
    let buf = JsFuture::from(file.array_buffer()).await.map_err(err)?;
    let opts = js_sys::Object::new();
    Reflect::set(&opts, &"data".into(), &js_sys::Uint8Array::new(&buf)).map_err(err)?;
    let task = call(&pdfjs, "getDocument", &opts)?;
    let doc = JsFuture::from(Promise::from(get(&task, "promise")?))
        .await
        .map_err(|_| "Die PDF-Datei konnte nicht geöffnet werden.".to_string())?;
    let pages = get(&doc, "numPages")?.as_f64().unwrap_or(0.0) as usize;
    let mut out = Vec::new();
    for n in 1..=pages {
        let page = JsFuture::from(Promise::from(call(&doc, "getPage", &(n as f64).into())?))
            .await
            .map_err(err)?;
        let content = JsFuture::from(Promise::from(call(
            &page,
            "getTextContent",
            &JsValue::UNDEFINED,
        )?))
        .await
        .map_err(err)?;
        let items = js_sys::Array::from(&get(&content, "items")?);
        for it in items.iter() {
            let Some(text) = get(&it, "str")?.as_string() else {
                continue;
            };
            if text.trim().is_empty() {
                continue;
            }
            let tr = js_sys::Array::from(&get(&it, "transform")?);
            out.push(TextItem {
                page: n,
                x: tr.get(4).as_f64().unwrap_or(0.0),
                // PDF y grows upwards, the reader wants it downwards
                y: -tr.get(5).as_f64().unwrap_or(0.0),
                w: get(&it, "width")?.as_f64().unwrap_or(0.0),
                text,
            });
        }
    }
    Ok(out)
}

/// Reads the German text from a picture (data URL). `progress` gets 0.0 … 1.0
/// together with a short status text.
pub async fn read_text(
    data_url: &str,
    progress: impl Fn(f64, &str) + 'static,
) -> Result<String, String> {
    progress(0.0, "Texterkennung wird geladen …");
    let tess = load_tesseract().await?;
    let logger = Closure::<dyn Fn(JsValue)>::new(move |m: JsValue| {
        let status = Reflect::get(&m, &"status".into())
            .ok()
            .and_then(|s| s.as_string())
            .unwrap_or_default();
        let p = Reflect::get(&m, &"progress".into())
            .ok()
            .and_then(|p| p.as_f64())
            .unwrap_or(0.0);
        let label = match status.as_str() {
            "recognizing text" => "Text wird gelesen …",
            _ => "Sprachdaten werden geladen …",
        };
        progress(p, label);
    });
    let opts = js_sys::Object::new();
    let _ = Reflect::set(&opts, &"logger".into(), logger.as_ref());
    let recognize: Function = Reflect::get(&tess, &"recognize".into())
        .map_err(err)?
        .dyn_into()
        .map_err(|_| "Texterkennung nicht verfügbar".to_string())?;
    let promise: Promise = recognize
        .call3(&tess, &data_url.into(), &"deu".into(), &opts)
        .map_err(err)?
        .dyn_into()
        .map_err(|_| "Texterkennung nicht verfügbar".to_string())?;
    let res = JsFuture::from(promise).await.map_err(err)?;
    drop(logger);
    let data = Reflect::get(&res, &"data".into()).map_err(err)?;
    Reflect::get(&data, &"text".into())
        .map_err(err)?
        .as_string()
        .ok_or_else(|| "Kein Text erkannt.".to_string())
}
