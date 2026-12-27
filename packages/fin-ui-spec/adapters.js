/* @ts-self-types="./adapters.d.ts" */
// The domain adapters of fin-ui's A2UI finance catalog (ADR-068 D5): for each Host-bound component, its closed
// snapshot validator, state derivation, evidence extractor and subject codes, and the finance inputs of the Host's
// number comparator. Which snapshot fields are evidence comes from the catalog's own declarations.

import { FINANCE_CATALOG } from './catalog.js';
import { FINANCE_COMPONENTS } from './contract.js';
import { validate, validateSnapshot } from './validate.js';
import { WEB_SOURCED_CATALOG } from './web-catalog.js';

export const FINANCE_CATALOG_ID = FINANCE_CATALOG.catalogId;
export const WEB_SOURCED_CATALOG_ID = WEB_SOURCED_CATALOG.catalogId;

/** The members of a web-sourced snapshot to the finance widget components whose snapshots they hold. */
const WEB_VIEWS = {
  kpiStrip: 'kpi_strip',
  metricTable: 'metric_table',
  statementChart: 'statement_chart',
  peerComparison: 'peer_comparison',
};

const UNIT_SCALE = { one: 1, thousand: 1e3, ten_thousand: 1e4, million: 1e6, hundred_million: 1e8, trillion: 1e12 };

/** The catalog component that draws a finance widget component: `metric_compare` is `MetricCompare`. */
export function catalogComponentOf(component) {
  return component.split('_').map(word => word[0].toUpperCase() + word.slice(1)).join('');
}

/** Catalog component names to the finance widget components whose snapshots they bind. */
export const CATALOG_COMPONENTS = Object.freeze(
  Object.fromEntries(FINANCE_COMPONENTS.map(component => [catalogComponentOf(component), component])),
);

const kindOf = (metrics, id) => metrics.find(metric => metric.id === id)?.kind;

/**
 * How the figure at `path` (unescaped tokens of a declared evidence pointer) is measured: a metric kind, `plain`,
 * `percent`, or `text` for data-tool text whose numbers the Host's tokenizer reads.
 */
const MEASURES = {
  metric_compare: (s, [, id]) => kindOf(s.metrics, id),
  statement_chart: () => 'amount',
  statement_sankey: () => 'amount',
  sector_map: (_s, path) => (path.at(-1) === 'changePercent' ? 'percent' : 'amount'),
  price_chart: () => 'plain',
  price_trend: () => 'plain',
  relative_trend: () => 'plain',
  financial_trend: () => 'plain',
  shareholding: (_s, path) => (path.at(-1).endsWith('Percent') ? 'percent' : 'plain'),
  peer_comparison: (s, [, id]) => kindOf(s.metrics, id),
  metric_table: (s, [, id]) => kindOf(s.metrics, id),
  event_timeline: () => 'text',
  change_list: (_s, path) => (path.at(-1) === 'changePercent' ? 'percent' : 'plain'),
  kpi_strip: (s, [, index, member]) => {
    const item = s.items[Number(index)];
    if (member !== 'change') return item.kind;
    // A pp change reads as a plain number: `+1.2pp` is not `+1.2%`.
    if (item.change.unit === 'percent') return 'percent';
    return item.change.unit === 'pp' ? 'plain' : item.kind;
  },
  valuation_sensitivity: (s, [first]) => (first === 'rows' || first === 'columns' ? s[first].kind : s.metric.kind),
  figure_chip: (s, [first]) => {
    if (first !== 'change') return s.kind;
    if (s.change.kind === 'percent') return 'percent';
    return s.change.kind === 'pp' ? 'plain' : s.kind;
  },
};

const STATES = {
  shareholding: s => emptyIf(s.holders),
  event_timeline: s => emptyIf(s.events),
  change_list: s => emptyIf(s.items),
  price_trend: s => (s.bars.some(b => b.open === null || b.high === null || b.low === null || b.volume === null) ? 'degraded' : 'ready'),
  relative_trend: s => (s.series.some(series => series.values.includes(null)) ? 'degraded' : 'ready'),
  financial_trend: s => (s.periods.some(p => p.revenue === null || p.parentNetIncome === null) ? 'degraded' : 'ready'),
};

const emptyIf = rows => (rows.length === 0 ? 'empty' : 'ready');

const SUBJECT_CODES = {
  peer_comparison: s => s.companies.map(company => company.code),
  metric_table: s => s.companies.map(company => company.code),
  change_list: s => s.items.map(entry => entry.code),
  relative_trend: () => [],
  figure_chip: s => (s.subject === undefined ? [] : [s.subject.code]),
  security_summary: s => [s.symbol],
  sector_map: () => [],
};

/** The unescaped tokens of each value an evidence pointer (`*` for every item or member) selects, with the value. */
function select(node, tokens, path = [], out = []) {
  if (tokens.length === 0) {
    out.push({ path, value: node });
    return out;
  }
  if (typeof node !== 'object' || node === null) return out;
  const [token, ...rest] = tokens;
  const keys = token === '*' ? Object.keys(node) : Object.hasOwn(node, token) ? [token] : [];
  for (const key of keys) select(node[key], rest, [...path, key], out);
  return out;
}

const tokensOf = pointer => pointer.slice(1).split('/').map(t => t.replace(/~1/g, '/').replace(/~0/g, '~'));

function declarationOf(name) {
  return FINANCE_CATALOG.components[name].metadata.extensions.com_aimpact_genui;
}

function verdict(result) {
  if (result.ok) return { ok: true };
  return { ok: false, error: result.issues.map(({ path, message }) => `/${path.join('/')}: ${message}`).join('; ') };
}

function adapter(component, textEvidence) {
  const name = catalogComponentOf(component);
  const pointers = declarationOf(name).evidence.map(tokensOf);
  const measure = MEASURES[component];
  return Object.freeze({
    component,
    validateSnapshot(raw) {
      return verdict(validateSnapshot(component, raw));
    },
    deriveStatus: snapshot => (STATES[component] ?? (() => 'ready'))(snapshot),
    extractEvidence(snapshot) {
      const evidence = [];
      for (const tokens of pointers) {
        for (const { path, value } of select(snapshot, tokens)) {
          const kind = measure(snapshot, path);
          if (kind === 'text') {
            if (typeof value === 'string') evidence.push(...textEvidence(value));
            continue;
          }
          if (typeof value !== 'number') continue;
          if (kind === 'percent') {
            evidence.push({ value, unit: 'percent' });
            continue;
          }
          evidence.push({ value, unit: 'plain' });
          // An amount in a scaled unit counts as written and at its full value.
          const scale = kind === 'amount' ? UNIT_SCALE[snapshot.unit ?? 'one'] : 1;
          if (scale !== 1) evidence.push({ value: value * scale, unit: 'plain' });
        }
      }
      return evidence;
    },
    subjectCodes: snapshot => (SUBJECT_CODES[component] ?? (s => [s.subject.code]))(snapshot),
  });
}

/**
 * The adapters of every Host-bound component of the finance catalog, by catalog component name. `textEvidence` reads
 * the numbers of a line of data-tool text (a timeline event's title and terms) with the Host comparator's tokenizer, so
 * the text and a narrative quoting it agree on every token.
 */
export function financeAdapters({ textEvidence }) {
  if (typeof textEvidence !== 'function') throw new TypeError('financeAdapters needs a textEvidence function');
  return Object.freeze(
    Object.fromEntries(Object.entries(CATALOG_COMPONENTS).map(([name, component]) => [name, adapter(component, textEvidence)])),
  );
}

/**
 * The adapter of `WebSourced`, the one component of the web-sourced catalog: the state, evidence numbers and subject
 * codes of the view the snapshot holds. A Host registers it for that catalog only, and lets its numbers support only
 * the text that cites the block and the block's own title. The validator checks the shape and that every figure, date
 * and currency names a quote; whether a quote is on its page is for the Host that read the page.
 */
export function webSourcedAdapter() {
  // None of the four views has data-tool text.
  const views = Object.fromEntries(Object.entries(WEB_VIEWS).map(([member, component]) => [member, adapter(component, () => [])]));
  const of = (snapshot, read) => {
    const member = Object.keys(views).find(name => snapshot[name] !== undefined);
    return views[member][read](snapshot[member]);
  };
  return Object.freeze({
    component: 'web_sourced',
    validateSnapshot: raw => verdict(validate('WebSourcedSnapshot', raw)),
    deriveStatus: snapshot => of(snapshot, 'deriveStatus'),
    extractEvidence: snapshot => of(snapshot, 'extractEvidence'),
    subjectCodes: snapshot => of(snapshot, 'subjectCodes'),
  });
}

/** The finance units the Host's number comparator reads beyond its generic ones. */
export const FINANCE_NUMBER_UNITS = Object.freeze([
  { token: 'bn', kind: 'scaled', scale: 1e9, letterBoundary: true },
  { token: 'mn', kind: 'scaled', scale: 1e6, letterBoundary: true },
  { token: '倍', kind: 'multiple' },
  { token: 'x', kind: 'multiple', letterBoundary: true },
  { token: 'X', kind: 'multiple', letterBoundary: true },
]);

const codeDigits = code => (code.match(/\d+/)?.[0] ?? '').replace(/^0+/, '');

/**
 * Exempts an unsigned integer written as the digits of a subject code (`700` for `0700.HK`). Pass only the codes
 * `subjectCodes` returns for bound snapshots: a code the model wrote never exempts a number.
 */
export function subjectCodeExemption(subjectCodes) {
  const codes = new Set(subjectCodes.map(codeDigits).filter(digits => digits.length > 0));
  return input => input.integer && !input.signed && input.unit === 'none' && codes.has(codeDigits(input.digits));
}
