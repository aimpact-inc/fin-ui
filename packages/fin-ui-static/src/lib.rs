//! fin-ui's static projection for apps that do not run NSH: a WebAssembly module with a byte ABI.
//!
//! JS writes a request's UTF-8 JSON into memory it took with [`fin_ui_alloc`], calls a function with the pointers
//! and lengths, and reads the reply from [`fin_ui_reply_ptr`] / [`fin_ui_reply_len`]: the output when the call
//! returns 0, an error message when it returns 1. The JS loader in this package hides all of that.
//!
//! Requests decode exactly as fin-ui's NSH exports decode them (`{ component, props, snapshot }` and
//! `renderChartSvg`'s options), so one item draws the same in both.

use std::cell::RefCell;

use fin_ui::base::Locale;
use fin_ui::cards::data::DataTableModel;
use fin_ui::cards::spec::{FinanceProps, WebSourcedSnapshot};
use fin_ui::exports::{ChartSvgOptionsInput, FinanceExports, KLineSvgView, OwnedFinanceItem};
use fin_ui::{KLineDrawing, KLineSettings};
use nsh_core::element::{JsError, JsValue, Rows, from_json};
use serde_json::{Map, Value, json};

thread_local! {
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// `len` bytes for JS to write a request into; free them with [`fin_ui_free`].
#[unsafe(no_mangle)]
pub extern "C" fn fin_ui_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Frees `len` bytes [`fin_ui_alloc`] returned.
///
/// # Safety
///
/// `ptr` and `len` are a pair [`fin_ui_alloc`] returned, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes back an allocation of exactly this capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// Where the last call's reply starts.
#[unsafe(no_mangle)]
pub extern "C" fn fin_ui_reply_ptr() -> *const u8 {
    REPLY.with(|r| r.borrow().as_ptr())
}

/// How long the last call's reply is, in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn fin_ui_reply_len() -> usize {
    REPLY.with(|r| r.borrow().len())
}

/// The request at `(ptr, len)` as JSON.
///
/// # Safety
///
/// `(ptr, len)` is memory the caller wrote, live for the call.
unsafe fn request(ptr: *const u8, len: usize) -> Result<Value, String> {
    // SAFETY: guaranteed by the caller.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    serde_json::from_slice(bytes).map_err(|e| format!("invalid JSON: {e}"))
}

fn decode<T: JsValue>(value: &Value, what: &str) -> Result<T, String> {
    from_json(value).map_err(|e| format!("{what}: {e}"))
}

/// Stores the reply and returns the status JS reads.
fn reply(result: Result<String, String>) -> u32 {
    let (status, text) = match result {
        Ok(text) => (0, text),
        Err(message) => (1, message),
    };
    REPLY.with(|r| *r.borrow_mut() = text.into_bytes());
    status
}

/// `renderChartSvg(item, options)`: the item's view as one self-contained SVG.
pub fn render_chart_svg(item: &Value, options: &Value) -> Result<String, String> {
    let item: OwnedFinanceItem = decode(item, "item")?;
    let options: ChartSvgOptionsInput = decode(options, "options")?;
    FinanceExports::render_chart_svg(item, options).map_err(message)
}

/// `renderKLineSvg(data, settings, drawings, view, options)`: the K-line workbench's chart as one self-contained SVG,
/// as fin-ui's NSH export draws it. `null` settings, drawings or view take their defaults.
pub fn render_k_line_svg(
    data: &Value,
    settings: &Value,
    drawings: &Value,
    view: &Value,
    options: &Value,
) -> Result<String, String> {
    let or_default = |v: &Value| if v.is_null() { json!({}) } else { v.clone() };
    let data: Rows = decode(data, "data")?;
    let settings: KLineSettings = decode(&or_default(settings), "settings")?;
    let drawings: Vec<KLineDrawing> = if drawings.is_null() {
        Vec::new()
    } else {
        decode(drawings, "drawings")?
    };
    let view: KLineSvgView = decode(&or_default(view), "view")?;
    let options: ChartSvgOptionsInput = decode(options, "options")?;
    FinanceExports::render_k_line_svg(data, settings, drawings, view, options).map_err(message)
}

fn message(e: JsError) -> String {
    match e {
        JsError::Type(m) | JsError::Range(m) | JsError::Error(m) => m,
        other => format!("{other:?}"),
    }
}

/// `financeTables(item, locale)`: the item's Data tables, as fin-ui's NSH export gives them.
pub fn finance_tables(item: &Value, locale: &Value) -> Result<Value, String> {
    let item: OwnedFinanceItem = decode(item, "item")?;
    let locale: Locale = decode(locale, "locale")?;
    Ok(tables_json(&FinanceExports::finance_tables(item, locale)))
}

/// `renderWebSourcedSvg(snapshot, options)`: a web-sourced view with its mark as one self-contained SVG.
pub fn render_web_sourced_svg(snapshot: &Value, options: &Value) -> Result<String, String> {
    let snapshot: WebSourcedSnapshot = decode(snapshot, "snapshot")?;
    let options: ChartSvgOptionsInput = decode(options, "options")?;
    FinanceExports::render_web_sourced_svg(snapshot, options).map_err(message)
}

/// `webSourcedTables(snapshot, props, locale)`: a web-sourced view's Data tables, its evidence and its pages.
pub fn web_sourced_tables(
    snapshot: &Value,
    props: &Value,
    locale: &Value,
) -> Result<Value, String> {
    let snapshot: WebSourcedSnapshot = decode(snapshot, "snapshot")?;
    let props: FinanceProps = decode(props, "props")?;
    let locale: Locale = decode(locale, "locale")?;
    let tables = FinanceExports::web_sourced_tables(snapshot, props, locale).map_err(message)?;
    Ok(tables_json(&tables))
}

fn tables_json(tables: &[DataTableModel]) -> Value {
    Value::Array(tables.iter().map(table_json).collect())
}

/// A Data table as JSON, with the members fin-ui's NSH export sets: `numeric`, `wide`, `value`, `note` and the table's
/// `source` only when present, so `cell.value === undefined` holds as it does there.
fn table_json(table: &DataTableModel) -> Value {
    let cell = |c: &fin_ui::cards::data::DataCell| {
        let mut o = Map::new();
        o.insert("text".into(), json!(c.text));
        if c.numeric {
            o.insert("numeric".into(), json!(true));
        }
        if c.wide {
            o.insert("wide".into(), json!(true));
        }
        if let Some(v) = c.value {
            o.insert("value".into(), json!(v));
        }
        if let Some(n) = &c.note {
            o.insert("note".into(), json!(n));
        }
        Value::Object(o)
    };
    let mut o = json!({
        "title": table.title,
        "header": table.header.iter().map(cell).collect::<Vec<_>>(),
        "rows": table.rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>()).collect::<Vec<_>>(),
    });
    if let Some(source) = &table.source {
        o["source"] = json!(source);
    }
    o
}

/// [`render_chart_svg`] over the byte ABI: the item's JSON at `(item, item_len)`, the options' at
/// `(options, options_len)`; replies with the SVG.
///
/// # Safety
///
/// Both pairs are memory the caller wrote, live for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_render_chart_svg(
    item: *const u8,
    item_len: usize,
    options: *const u8,
    options_len: usize,
) -> u32 {
    // SAFETY: guaranteed by the caller.
    let result =
        unsafe { request(item, item_len).and_then(|i| Ok((i, request(options, options_len)?))) }
            .and_then(|(i, o)| render_chart_svg(&i, &o));
    reply(result)
}

/// [`finance_tables`] over the byte ABI: the item's JSON and the locale's (a JSON string); replies with the tables'
/// JSON.
///
/// # Safety
///
/// Both pairs are memory the caller wrote, live for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_finance_tables(
    item: *const u8,
    item_len: usize,
    locale: *const u8,
    locale_len: usize,
) -> u32 {
    // SAFETY: guaranteed by the caller.
    let result =
        unsafe { request(item, item_len).and_then(|i| Ok((i, request(locale, locale_len)?))) }
            .and_then(|(i, l)| finance_tables(&i, &l))
            .map(|tables| tables.to_string());
    reply(result)
}

/// [`render_web_sourced_svg`] over the byte ABI: the snapshot's JSON and the options'; replies with the SVG.
///
/// # Safety
///
/// Both pairs are memory the caller wrote, live for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_render_web_sourced_svg(
    snapshot: *const u8,
    snapshot_len: usize,
    options: *const u8,
    options_len: usize,
) -> u32 {
    // SAFETY: guaranteed by the caller.
    let result = unsafe {
        request(snapshot, snapshot_len).and_then(|s| Ok((s, request(options, options_len)?)))
    }
    .and_then(|(s, o)| render_web_sourced_svg(&s, &o));
    reply(result)
}

/// [`web_sourced_tables`] over the byte ABI: the JSON of the snapshot, the props and the locale; replies with the
/// tables' JSON.
///
/// # Safety
///
/// Every pair is memory the caller wrote, live for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_web_sourced_tables(
    snapshot: *const u8,
    snapshot_len: usize,
    props: *const u8,
    props_len: usize,
    locale: *const u8,
    locale_len: usize,
) -> u32 {
    // SAFETY: guaranteed by the caller.
    let result = unsafe {
        (|| {
            Ok((
                request(snapshot, snapshot_len)?,
                request(props, props_len)?,
                request(locale, locale_len)?,
            ))
        })()
    }
    .and_then(|(s, p, l)| web_sourced_tables(&s, &p, &l))
    .map(|tables| tables.to_string());
    reply(result)
}

/// [`render_k_line_svg`] over the byte ABI: the JSON of the bars, the settings, the drawings, the view and the options,
/// each at its pointer and length; replies with the SVG.
///
/// # Safety
///
/// Every pair is memory the caller wrote, live for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fin_ui_render_k_line_svg(
    data: *const u8,
    data_len: usize,
    settings: *const u8,
    settings_len: usize,
    drawings: *const u8,
    drawings_len: usize,
    view: *const u8,
    view_len: usize,
    options: *const u8,
    options_len: usize,
) -> u32 {
    // SAFETY: guaranteed by the caller.
    let result = unsafe {
        (|| {
            Ok((
                request(data, data_len)?,
                request(settings, settings_len)?,
                request(drawings, drawings_len)?,
                request(view, view_len)?,
                request(options, options_len)?,
            ))
        })()
    }
    .and_then(|(d, s, dr, v, o)| render_k_line_svg(&d, &s, &dr, &v, &o));
    reply(result)
}
