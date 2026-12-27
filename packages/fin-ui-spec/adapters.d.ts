import type { FinanceComponent, FinanceSnapshotMap, WebSourcedSnapshot } from './contract.js';

/** `FINANCE_CATALOG.catalogId`. */
export declare const FINANCE_CATALOG_ID: 'aimpact-inc/fin-ui/finance/v1';

/** `WEB_SOURCED_CATALOG.catalogId`. */
export declare const WEB_SOURCED_CATALOG_ID: 'aimpact-inc/fin-ui/finance-web/v1';

/** A catalog component name: the PascalCase of its finance widget component (`MetricCompare`). */
export type CatalogComponent = keyof typeof CATALOG_COMPONENTS;

/** Catalog component names to the finance widget components whose snapshots they bind. */
export declare const CATALOG_COMPONENTS: {
  readonly MetricCompare: 'metric_compare';
  readonly StatementChart: 'statement_chart';
  readonly PriceChart: 'price_chart';
  readonly PriceTrend: 'price_trend';
  readonly RelativeTrend: 'relative_trend';
  readonly FinancialTrend: 'financial_trend';
  readonly Shareholding: 'shareholding';
  readonly PeerComparison: 'peer_comparison';
  readonly MetricTable: 'metric_table';
  readonly EventTimeline: 'event_timeline';
  readonly ChangeList: 'change_list';
  readonly KpiStrip: 'kpi_strip';
  readonly ValuationSensitivity: 'valuation_sensitivity';
  readonly FigureChip: 'figure_chip';
  readonly SecuritySummary: 'security_summary';
  readonly StatementSankey: 'statement_sankey';
  readonly SectorMap: 'sector_map';
};

/** The catalog component that draws a finance widget component. */
export declare function catalogComponentOf(component: FinanceComponent): CatalogComponent;

/** How an evidence number is written: a percentage (`12.3`), a fraction (`0.123`) or a plain magnitude. */
export interface EvidenceNumber {
  readonly value: number;
  readonly unit: 'plain' | 'percent' | 'ratio';
}

/** The state of a bound block, from its snapshot. */
export type FinanceBlockStatus = 'ready' | 'partial' | 'empty' | 'degraded';

/** One Host-bound component's adapter. Every function but `validateSnapshot` takes a snapshot that passed it. */
export interface FinanceComponentAdapter<C extends FinanceComponent = FinanceComponent> {
  readonly component: C;
  /** The closed snapshot validator: structure, bounds, formats and cross-field rules. */
  validateSnapshot(raw: unknown): { readonly ok: true } | { readonly ok: false; readonly error: string };
  deriveStatus(snapshot: FinanceSnapshotMap[C]): FinanceBlockStatus;
  /** Every number the block shows, at the catalog's declared evidence pointers. */
  extractEvidence(snapshot: FinanceSnapshotMap[C]): readonly EvidenceNumber[];
  /** The codes of the securities the snapshot is about, for the comparator's subject-code exemption. */
  subjectCodes(snapshot: FinanceSnapshotMap[C]): readonly string[];
}

export type FinanceAdapters = {
  readonly [N in CatalogComponent]: FinanceComponentAdapter<(typeof CATALOG_COMPONENTS)[N]>;
};

/** The adapters of every Host-bound finance component. `textEvidence` is the Host comparator's reading of data-tool text. */
export declare function financeAdapters(options: {
  readonly textEvidence: (text: string) => readonly EvidenceNumber[];
}): FinanceAdapters;

/** The adapter of `WebSourced`. Every function but `validateSnapshot` takes a snapshot that passed it. */
export interface WebSourcedAdapter {
  readonly component: 'web_sourced';
  /**
   * The closed snapshot validator: exactly one view, and page wording and a quote for every figure, date and currency.
   * It does not know the pages: the Host checks that each quote is on its page and computes each figure.
   */
  validateSnapshot(raw: unknown): { readonly ok: true } | { readonly ok: false; readonly error: string };
  deriveStatus(snapshot: WebSourcedSnapshot): FinanceBlockStatus;
  /** Every number the view shows. It may support only text that cites the block, and the block's own title. */
  extractEvidence(snapshot: WebSourcedSnapshot): readonly EvidenceNumber[];
  /** The codes of the securities the view is about. */
  subjectCodes(snapshot: WebSourcedSnapshot): readonly string[];
}

/** The adapter of the web-sourced catalog's one component. Register it for that catalog, never for the finance one. */
export declare function webSourcedAdapter(): WebSourcedAdapter;

/** A unit the Host's number comparator reads after a number. */
export interface FinanceNumberUnit {
  readonly token: string;
  readonly kind: 'scaled' | 'multiple';
  readonly scale?: number;
  readonly letterBoundary?: boolean;
}

/** The finance units the Host's number comparator reads beyond its generic ones. */
export declare const FINANCE_NUMBER_UNITS: readonly FinanceNumberUnit[];

/** What the comparator tells an exemption about one number token. */
export interface NumberExemptionInput {
  readonly digits: string;
  readonly signed: boolean;
  readonly integer: boolean;
  readonly unit: string;
}

/** Exempts an unsigned integer written as the digits of one of `subjectCodes`, which come from bound snapshots only. */
export declare function subjectCodeExemption(subjectCodes: readonly string[]): (input: NumberExemptionInput) => boolean;
