// Type-checks the package's declarations: `deno check test/types.ts`.
import {
  FIN_UI_LIMITS,
  validateSnapshot,
  type FinanceProps,
  type FinanceSnapshotMap,
  type MetricCompareSnapshot,
} from '../index.js';
import { financeAdapters, type FinanceBlockStatus } from '../adapters.js';
import { FINANCE_CATALOG } from '../catalog.js';

const snapshot: MetricCompareSnapshot = {
  asOf: '2026-03-27',
  subject: { code: 'HBLH', name: 'Harbour Lighthouse Holdings' },
  currency: 'HKD',
  unit: 'million',
  reportKind: 'income_statement',
  current: { periodEnd: '2025-12-31', periodType: 'FY' },
  previous: null,
  metrics: [{ id: 'revenue', label: 'Revenue', kind: 'amount' }],
  values: { revenue: { current: 1, previous: null } },
};

const result = validateSnapshot('metric_compare', snapshot);
if (result.ok) {
  const value: FinanceSnapshotMap['metric_compare'] = result.value;
  void value;
} else {
  const keywords: string[] = result.issues.map(issue => issue.keyword);
  void keywords;
}

const points: 250 = FIN_UI_LIMITS.SERIES_POINTS;
void points;

// @ts-expect-error an optional member is absent, never null
const props: FinanceProps = { title: null };
void props;

// @ts-expect-error a required nullable member must be present
const missing: MetricCompareSnapshot = { ...snapshot, previous: undefined };
void missing;

const adapters = financeAdapters({ textEvidence: () => [] });
const status: FinanceBlockStatus = adapters.MetricCompare.deriveStatus(snapshot);
const codes: readonly string[] = adapters.MetricCompare.subjectCodes(snapshot);
const catalogId: 'aimpact-inc/fin-ui/finance/v1' = FINANCE_CATALOG.catalogId;
void status;
void codes;
void catalogId;
