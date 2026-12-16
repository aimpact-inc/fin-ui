import type { FinanceComponent, FinancePropsMap, FinanceSnapshotMap, Locale } from '@aimpact-inc/fin-ui-spec';

/** A catalog item as fin-ui draws it: its component, the Bot's display props and the Host-bound snapshot. */
export type FinanceItem = {
  [C in FinanceComponent]: { component: C; props: FinancePropsMap[C]; snapshot: FinanceSnapshotMap[C] };
}[FinanceComponent];

/** Which color a rise takes: `green_up` (the default) or `red_up` (the zh-Hans default). */
export type PriceConvention = 'green_up' | 'red_up';

/** Colors of the drawing; each one left out keeps the light gallery default. Any CSS color, `var(--…)` included. */
export interface ChartPalette {
  /** Fill behind the drawing; transparent when left out. */
  background?: string;
  /** Primary text. */
  foreground?: string;
  /** Secondary text, ticks and the zero line. */
  mutedForeground?: string;
  /** Grid lines and the rules between a list's rows. */
  border?: string;
  /** The `muted` token: a card's tiles, a bar's empty track and the boxed base case. */
  muted?: string;
  /** The five series colors `chart-1` to `chart-5`. */
  chart?: [string, string, string, string, string];
  /** The `price-up` token. */
  priceUp?: string;
  /** The `price-down` token. */
  priceDown?: string;
  /** The `heat-low` token: a heatmap's fill below its center. */
  heatLow?: string;
  /** The `heat-high` token: a heatmap's fill above its center. */
  heatHigh?: string;
}

/** How `renderChartSvg` draws. */
export interface ChartSvgOptions {
  /** The language of the figures and chrome. */
  locale: Locale;
  /** Width in CSS pixels, 240 to 4096 (712 by default); the height follows from the view. */
  width?: number;
  /** Which color a rise takes; the locale's by default. */
  convention?: PriceConvention;
  /** Colors; the light gallery theme by default. */
  palette?: ChartPalette;
  /** The CSS font family of all text. */
  fontFamily?: string;
  /** What screen readers say of the drawing; the component's localized name by default. */
  label?: string;
}

/** One Data table cell. */
export interface DataCell {
  text: string;
  numeric?: boolean;
  wide?: boolean;
  /** The unscaled number when the cell shows a single unqualified figure. */
  value?: number;
  /** A quieter second line: the date a metric table's row or cell is as of. */
  note?: string;
}

/** A Data table: its title, header and rows. */
export interface DataTableModel {
  title: string;
  header: DataCell[];
  rows: DataCell[][];
  /** The line naming where the data is from ("Source: HKEX filings"), when the snapshot names its source. */
  source?: string;
}

/** What `init` loads: the package's own module when left out. */
export type ModuleSource =
  | WebAssembly.Module
  | BufferSource
  | URL
  | string
  | Response
  | PromiseLike<Response>;

/** Loads and compiles the module. Call once, and wait for it, before drawing. */
export declare function init(source?: ModuleSource): Promise<void>;

/**
 * The item's view as one self-contained SVG document: literal colors, no classes or `id`s, every text escaped. Draws
 * the eight charts, the seven cards and the figure chip. Throws a `TypeError` for `metric_table` (its projection is its
 * `financeTables`), a width out of range or a snapshot the view cannot draw.
 */
export declare function renderChartSvg(item: FinanceItem, options: ChartSvgOptions): string;

/** The item's Data tables, as fin-ui's NSH export gives them. */
export declare function financeTables(item: FinanceItem, locale: Locale): DataTableModel[];
