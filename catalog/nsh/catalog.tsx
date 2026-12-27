// The NSH implementation of fin-ui's finance catalog (catalog/catalog.json) for gen-ui's renderer, exported as
// `fin-ui/catalog` by the root nsh.json. Each component draws its bound snapshot with fin-ui's own card: the title is
// model text, the subject, "Data as of" and the source line come from the snapshot.
import { Text, View, type JSX } from "nsh";
import {
  ChangeListCard, EventTimelineCard, FigureChip, FinancialTrendChart, KpiStrip, MetricCompareCard, MetricTableCard, PeerComparisonChart,
  PriceChart, PriceTrendChart, RelativeTrendChart, SecuritySummaryCard, ShareholdingCard, SourceLine, StatementChart, StatementSankeyChart,
  SectorMapChart, ValuationSensitivityCard, WebSourced,
  financeMissingValues, securityName, webSourcedTables, type FinanceItem, type Locale, type PeerComparisonSnapshot, type PriceConvention, type PriceIndicator,
  type PriceOverlay, type SecuritySummarySnapshot, type WebSourcedSnapshot,
} from "fin-ui";
import type { CatalogDefinition, TsxLeafCatalogImplementation, TsxLeafComponentContext, TsxLeafRenderer } from "nsh-gen-ui";
import { DataAsOf, MODEL_TEXT, MUTED_TEXT, type StandardStringsInput } from "nsh-gen-ui/standard";
import definition from "../catalog.json";
import webDefinition from "../web-catalog.json";

/** Read while a card draws, so an option given as a getter over a signal follows it. */
export interface FinanceCatalogOptions {
  /** gen-ui's strings from the app's i18n: "Data as of" and the block states. */
  readonly strings: StandardStringsInput;
  /** The language fin-ui writes figures and its own labels in. */
  readonly locale: Locale;
  /** Host-owned NSH classes for the card surface. Never read from the model or the wire catalog. */
  readonly cardClass?: string;
  /** Which color a rise takes; the locale's by default. */
  readonly convention?: PriceConvention;
  /** Origins whose event links and web page addresses may open; in the web-sourced catalog, `*` opens any page. */
  readonly allowedOrigins?: readonly string[];
  /** Opens a pressed event link or page address. The app checks the URL again. */
  readonly openLink?: (url: string) => void;
}

type Snapshot = Record<string, any>;
type Subject = { readonly code: string; readonly name: string };

const declaration = (name: string) =>
  (definition.components as Record<string, { metadata: { extensions: { com_aimpact_genui: { asOf: string } } } }>)[name]!
    .metadata.extensions.com_aimpact_genui;

/**
 * The block's snapshot, once fin-ui decoded it. A card only warns about a snapshot it cannot decode and draws itself
 * empty; this throws, so gen-ui's error boundary draws the host's fallback.
 */
function snapshotOf(name: string, ctx: TsxLeafComponentContext): Snapshot {
  const component = name.replace(/(?<=.)[A-Z]/g, "_$&").toLowerCase();
  const { snapshot, ...props } = ctx.props;
  financeMissingValues({ component, props, snapshot } as unknown as FinanceItem);
  return snapshot as Snapshot;
}

const text = (ctx: TsxLeafComponentContext, prop: string): string | undefined => {
  const value = ctx.props[prop];
  return typeof value === "string" ? value : undefined;
};

/** The display props the Bot chose, as fin-ui's props types take them. */
const displayProps = (ctx: TsxLeafComponentContext) => {
  const props = ctx.props;
  return {
    ...(typeof props.title === "string" ? { title: props.title } : {}),
    ...(typeof props.size === "string" ? { size: props.size as "sm" | "md" | "lg" } : {}),
    ...(typeof props.layout === "string" ? { layout: props.layout as "compact" | "full" } : {}),
  };
};

/**
 * The subject of a single-subject snapshot, a peer comparison's subject among its companies, or the security a
 * profile is of, named in the catalog's language.
 */
function subjectOf(name: string, snapshot: Snapshot, locale: Locale): Subject | undefined {
  if (name === "PeerComparison") {
    const peers = snapshot as PeerComparisonSnapshot;
    return peers.companies.find((company) => company.code === peers.subject);
  }
  if (name === "SecuritySummary") {
    const profile = snapshot as SecuritySummarySnapshot;
    return { code: profile.symbol, name: securityName(profile.names, locale) };
  }
  return snapshot.subject as Subject | undefined;
}

/** The card surface with the model's title, the subject and the block's own lines. */
function Frame(props: { ctx: TsxLeafComponentContext; options: FinanceCatalogOptions; subject: () => Subject | undefined; children?: JSX.Element }): JSX.Element {
  const { ctx, options, subject } = props;
  return (
    <View testID={ctx.testID} class={options.cardClass ?? "gap-2 rounded-xl border border-border bg-card p-4"}>
      <If when={text(ctx, "title") !== undefined}>
        <Text testID={`${ctx.testID}-title`} class={`text-sm font-semibold ${MODEL_TEXT}`}>{text(ctx, "title") ?? ""}</Text>
      </If>
      <If when={subject() !== undefined}>
        <Text testID={`${ctx.testID}-subject`} class={`text-xs ${MUTED_TEXT}`}>{`${subject()?.name ?? ""} · ${subject()?.code ?? ""}`}</Text>
      </If>
      {props.children}
    </View>
  );
}

function Block(props: { name: string; ctx: TsxLeafComponentContext; options: FinanceCatalogOptions; body: (s: Snapshot) => JSX.Element }): JSX.Element {
  const { ctx, name, options } = props;
  const snapshot = snapshotOf(name, ctx);
  // The subject is read while drawing: a security profile's name follows the catalog's language.
  return (
    <Frame ctx={ctx} options={options} subject={() => subjectOf(name, snapshot, options.locale)}>
      {props.body(snapshot)}
      <DataAsOf testID={`${ctx.testID}-as-of`} snapshot={snapshot} asOf={declaration(name).asOf} strings={options.strings} />
      <If when={typeof snapshot.source === "string"}>
        <View testID={`${ctx.testID}-source`}>
          <SourceLine source={snapshot.source as string} locale={options.locale} />
        </View>
      </If>
    </Frame>
  );
}

/**
 * A one-line view that writes its own date (the figure chip): no card frame, title, subject or "Data as of", only the
 * source line under it.
 */
function Frameless(props: { name: string; ctx: TsxLeafComponentContext; options: FinanceCatalogOptions; body: (s: Snapshot) => JSX.Element }): JSX.Element {
  const { ctx, name, options } = props;
  const snapshot = snapshotOf(name, ctx);
  return (
    <View testID={ctx.testID} class="items-start gap-1">
      {props.body(snapshot)}
      <If when={typeof snapshot.source === "string"}>
        <View testID={`${ctx.testID}-source`}>
          <SourceLine source={snapshot.source as string} locale={options.locale} />
        </View>
      </If>
    </View>
  );
}

const FRAMELESS: ReadonlySet<string> = new Set(["FigureChip"]);

type Body = (ctx: TsxLeafComponentContext, snapshot: Snapshot, options: FinanceCatalogOptions) => JSX.Element;

const BODIES: Readonly<Record<string, Body>> = {
  MetricCompare: (ctx, s, o) => (
    <MetricCompareCard snapshot={s as any} props={{ ...displayProps(ctx), metrics: (ctx.props.metrics ?? []) as string[] }} locale={o.locale} convention={o.convention ?? null} />
  ),
  StatementChart: (_ctx, s, o) => <StatementChart snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  PriceChart: (_ctx, s, o) => <PriceChart snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  PriceTrend: (ctx, s, o) => (
    <PriceTrendChart
      snapshot={s as any}
      overlay={(text(ctx, "overlay") as PriceOverlay | undefined) ?? null}
      indicator={(text(ctx, "indicator") as PriceIndicator | undefined) ?? null}
      locale={o.locale}
      convention={o.convention ?? null}
    />
  ),
  RelativeTrend: (_ctx, s, o) => <RelativeTrendChart snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  FinancialTrend: (_ctx, s, o) => <FinancialTrendChart snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  Shareholding: (_ctx, s, o) => <ShareholdingCard snapshot={s as any} locale={o.locale} />,
  PeerComparison: (_ctx, s, o) => <PeerComparisonChart snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  MetricTable: (ctx, s, o) => <MetricTableCard snapshot={s as any} props={displayProps(ctx)} locale={o.locale} />,
  EventTimeline: (_ctx, s, o) => (
    <EventTimelineCard
      snapshot={s as any}
      locale={o.locale}
      allowedOrigins={[...(o.allowedOrigins ?? [])]}
      onOpenLink={(event) => o.openLink?.(event.url)}
    />
  ),
  ChangeList: (_ctx, s, o) => <ChangeListCard snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  KpiStrip: (_ctx, s, o) => <KpiStrip snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  ValuationSensitivity: (_ctx, s, o) => <ValuationSensitivityCard snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  FigureChip: (_ctx, s, o) => <FigureChip snapshot={s as any} locale={o.locale} convention={o.convention ?? null} />,
  SecuritySummary: (_ctx, s, o) => <SecuritySummaryCard snapshot={s as any} locale={o.locale} />,
  StatementSankey: (_ctx, s, o) => <StatementSankeyChart snapshot={s as any} locale={o.locale} />,
  SectorMap: (_ctx, s, o) => <SectorMapChart snapshot={s as any} locale={o.locale} />,
};

/** fin-ui's finance catalog for gen-ui's `HybridCatalogRegistry.registerLeafCatalog`. */
export function financeCatalog(options: FinanceCatalogOptions): TsxLeafCatalogImplementation {
  const components: Record<string, TsxLeafRenderer> = {};
  for (const name of Object.keys(definition.components)) {
    const body = BODIES[name]!;
    const Card = FRAMELESS.has(name) ? Frameless : Block;
    components[name] = (ctx) => <Card name={name} ctx={ctx} options={options} body={(s) => body(ctx, s, options)} />;
  }
  return { definition: definition as unknown as CatalogDefinition, components };
}

/**
 * A web-sourced view in the card frame. The mark, the sites and the dates are in the drawing; "Data as of" and "Source"
 * are lines of verified blocks, so the frame writes neither.
 */
function WebSourcedBlock(props: { ctx: TsxLeafComponentContext; options: FinanceCatalogOptions }): JSX.Element {
  const { ctx, options } = props;
  const snapshot = ctx.props.snapshot as WebSourcedSnapshot;
  // Throws for a snapshot the view would refuse and draw as nothing, so gen-ui draws the host's fallback.
  webSourcedTables(snapshot, {}, options.locale);
  const subject = (): Subject | undefined => {
    if (snapshot.peerComparison) return subjectOf("PeerComparison", snapshot.peerComparison, options.locale);
    return (snapshot.kpiStrip ?? snapshot.statementChart)?.subject;
  };
  return (
    <Frame ctx={ctx} options={options} subject={subject}>
      <WebSourced
        snapshot={snapshot}
        locale={options.locale}
        convention={options.convention ?? null}
        allowedOrigins={[...(options.allowedOrigins ?? [])]}
        onOpenLink={(event) => options.openLink?.(event.url)}
      />
    </Frame>
  );
}

/**
 * fin-ui's catalog of web-sourced views (`aimpact-inc/fin-ui/finance-web/v1`): figures that a model read on public web
 * pages, always marked as not verified. Register it beside `financeCatalog`; for a renderer that does not declare it
 * the Host sends `UpgradeRequired`.
 */
export function webSourcedCatalog(options: FinanceCatalogOptions): TsxLeafCatalogImplementation {
  return {
    definition: webDefinition as unknown as CatalogDefinition,
    components: { WebSourced: (ctx) => <WebSourcedBlock ctx={ctx} options={options} /> },
  };
}
