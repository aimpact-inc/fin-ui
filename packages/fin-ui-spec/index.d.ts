export * from './contract.js';

import type { FinanceComponent, FinancePropsMap, FinanceSnapshotMap, FinanceTypeMap } from './contract.js';

/** One way a value breaks the contract. */
export interface Issue {
  /** Where, from the validated value: member names and array indices. */
  path: (string | number)[];
  /**
   * The JSON Schema keyword (`type`, `required`, `maxItems`, ...) or the cross-field rule (`duplicate`, `missing-key`,
   * `unknown-key`, `order`, `misaligned`, `period`, `currency`, `base`, `forbidden`, `pointer`, ...) it breaks.
   */
  keyword: string;
  /** What is wrong, in English. */
  message: string;
}

/** A validated value as it was given, or every issue found. */
export type Result<T> = { ok: true; value: T } | { ok: false; issues: Issue[] };

/** Validates `value` as the contract type `type`. Throws a `TypeError` for an unknown type name. */
export declare function validate<K extends keyof FinanceTypeMap>(type: K, value: unknown): Result<FinanceTypeMap[K]>;

/** Validates the snapshot of a finance widget component. Throws a `TypeError` for an unknown component. */
export declare function validateSnapshot<C extends FinanceComponent>(component: C, snapshot: unknown): Result<FinanceSnapshotMap[C]>;

/** Validates the display props of a finance widget component. Throws a `TypeError` for an unknown component. */
export declare function validateProps<C extends FinanceComponent>(component: C, props: unknown): Result<FinancePropsMap[C]>;
