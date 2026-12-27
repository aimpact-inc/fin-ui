// fin-ui's static projection without NSH: the WebAssembly module of this package and its loader. See README.md.

let compiled;
let instance;

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** Loads `source` (the package's own module when left out) and compiles it. Call once before drawing. */
export async function init(source) {
  compiled = await compile(source ?? new URL('./fin-ui-static.wasm', import.meta.url));
  instance = undefined;
}

async function compile(source) {
  if (source instanceof WebAssembly.Module) return source;
  if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) return WebAssembly.compile(source);
  if (typeof source === 'string' || source instanceof URL) {
    const url = new URL(source, import.meta.url);
    if (url.protocol === 'file:') {
      const { readFile } = await import('node:fs/promises');
      return WebAssembly.compile(await readFile(url));
    }
    source = fetch(url);
  }
  const response = await source;
  if (!response.ok) throw new Error(`fin-ui-static: cannot load the module (HTTP ${response.status})`);
  // compileStreaming needs the application/wasm type; a server that sends another falls back to the bytes.
  if (WebAssembly.compileStreaming && response.headers.get('content-type')?.startsWith('application/wasm')) {
    return WebAssembly.compileStreaming(response);
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

function exportsOf() {
  if (compiled === undefined) throw new Error('fin-ui-static: call init() before drawing');
  // A trap (a panic in fin-ui) leaves the instance unusable: the next call starts a fresh one from the module.
  instance ??= new WebAssembly.Instance(compiled, {});
  return instance.exports;
}

/** Calls `name` with each argument's JSON and returns the reply, throwing a TypeError with fin-ui's message. */
function call(name, ...args) {
  const ex = exportsOf();
  const requests = args.map((arg) => {
    const bytes = encoder.encode(JSON.stringify(arg));
    const ptr = ex.fin_ui_alloc(bytes.length);
    new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
    return [ptr, bytes.length];
  });
  let status;
  try {
    status = ex[name](...requests.flat());
  } catch (error) {
    instance = undefined;
    throw new Error(`fin-ui-static: ${name} failed inside fin-ui; validate the item with @aimpact-inc/fin-ui-spec first`, {
      cause: error,
    });
  }
  // The reply is copied out before the frees: memory can grow and move.
  const reply = decoder.decode(new Uint8Array(ex.memory.buffer, ex.fin_ui_reply_ptr(), ex.fin_ui_reply_len()).slice());
  for (const [ptr, len] of requests) ex.fin_ui_free(ptr, len);
  if (status !== 0) throw new TypeError(reply);
  return reply;
}

/** The item's view as one self-contained SVG: the charts, the cards and the figure chip. Throws for `metric_table`. */
export function renderChartSvg(item, options) {
  return call('fin_ui_render_chart_svg', item, options);
}

/** The item's Data tables: every component has them, and they are `metric_table`'s projection. */
export function financeTables(item, locale) {
  return JSON.parse(call('fin_ui_finance_tables', item, locale));
}

/** A web-sourced view as one self-contained SVG that carries its mark and pages. Throws for a metric table. */
export function renderWebSourcedSvg(snapshot, options) {
  return call('fin_ui_render_web_sourced_svg', snapshot, options);
}

/** A web-sourced view's Data tables: the view's own, then each figure's page wording, then the numbered pages. */
export function webSourcedTables(snapshot, props, locale) {
  return JSON.parse(call('fin_ui_web_sourced_tables', snapshot, props, locale));
}

/**
 * The K-line workbench's chart as one self-contained SVG: the bars, their indicators and the drawings, as an app's
 * Screenshot pictures them. `settings`, `drawings` and `view` may be left out.
 */
export function renderKLineSvg(data, settings, drawings, view, options) {
  return call('fin_ui_render_k_line_svg', data, settings ?? null, drawings ?? null, view ?? null, options);
}
