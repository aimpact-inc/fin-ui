// A validator for fin-ui's snapshot contract. It reads only `schema` (generated from the Rust spec): the JSON
// Schema subset that schema uses, then each object's `x-fin-ui-rules` once that object is structurally valid.

import { schema } from './contract.js';

const DEFS = schema.$defs;
const COMPONENTS = schema['x-fin-ui-components'];
const ORDER_WORDS = { strictlyAscending: 'strictly ascending', ascending: 'ascending', descending: 'descending' };
const patterns = new Map();

/** Validates `value` as the contract type `type` (a key of `schema.$defs`). */
export function validate(type, value) {
  if (!Object.hasOwn(DEFS, type)) throw new TypeError(`Unknown fin-ui contract type: ${String(type)}`);
  const issues = [];
  check(DEFS[type], value, [], issues);
  return issues.length === 0 ? { ok: true, value } : { ok: false, issues };
}

/** Validates the snapshot of a finance widget component. */
export function validateSnapshot(component, snapshot) {
  return validate(componentOf(component).snapshot, snapshot);
}

/** Validates the display props of a finance widget component. */
export function validateProps(component, props) {
  return validate(componentOf(component).props, props);
}

function componentOf(component) {
  if (!Object.hasOwn(COMPONENTS, component)) throw new TypeError(`Unknown finance component: ${String(component)}`);
  return COMPONENTS[component];
}

/** Not an array, and not a `Date`, `Map` or other class instance. */
function isPlainObject(value) {
  if (typeof value !== 'object' || value === null) return false;
  const prototype = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function issue(issues, path, keyword, message) {
  issues.push({ path, keyword, message });
}

function check(s, value, path, issues) {
  if (s.$ref !== undefined) {
    check(DEFS[s.$ref.slice('#/$defs/'.length)], value, path, issues);
    return;
  }
  if (s.anyOf !== undefined) {
    // The only union the schema has: a value or null.
    if (value !== null) check(s.anyOf[0], value, path, issues);
    return;
  }
  if (s.enum !== undefined) {
    if (!s.enum.includes(value)) issue(issues, path, 'enum', `Expected one of ${s.enum.map(v => JSON.stringify(v)).join(', ')}`);
    return;
  }
  const before = issues.length;
  switch (s.type) {
    case 'string': checkString(s, value, path, issues); break;
    case 'number':
    case 'integer': checkNumber(s, value, path, issues); break;
    case 'boolean':
      if (typeof value !== 'boolean') issue(issues, path, 'type', 'Expected a boolean');
      break;
    case 'array': checkArray(s, value, path, issues); break;
    case 'object': checkObject(s, value, path, issues); break;
    default: throw new Error(`fin-ui schema: unsupported type ${String(s.type)}`);
  }
  if (s['x-fin-ui-rules'] !== undefined && issues.length === before) {
    for (const rule of s['x-fin-ui-rules']) RULES[rule.rule](rule, value, path, issues);
  }
}

function checkString(s, value, path, issues) {
  if (typeof value !== 'string') {
    issue(issues, path, 'type', 'Expected a string');
    return;
  }
  const length = characters(value);
  if (s.minLength !== undefined && length < s.minLength) issue(issues, path, 'minLength', `Expected at least ${s.minLength} characters`);
  if (s.maxLength !== undefined && length > s.maxLength) issue(issues, path, 'maxLength', `Expected at most ${s.maxLength} characters`);
  if (s.format !== undefined) {
    if (!FORMATS[s.format](value)) issue(issues, path, 'format', `Expected ${FORMAT_NAMES[s.format]}`);
  } else if (s.pattern !== undefined && !patternOf(s.pattern).test(value)) {
    issue(issues, path, 'pattern', `Expected to match ${s.pattern}`);
  }
}

function checkNumber(s, value, path, issues) {
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    issue(issues, path, 'type', 'Expected a finite number');
    return;
  }
  if (s.type === 'integer' && !Number.isInteger(value)) issue(issues, path, 'type', 'Expected an integer');
  if (s.minimum !== undefined && value < s.minimum) issue(issues, path, 'minimum', `Expected at least ${s.minimum}`);
  if (s.maximum !== undefined && value > s.maximum) issue(issues, path, 'maximum', `Expected at most ${s.maximum}`);
  if (s.exclusiveMinimum !== undefined && value <= s.exclusiveMinimum) issue(issues, path, 'exclusiveMinimum', `Expected more than ${s.exclusiveMinimum}`);
}

function checkArray(s, value, path, issues) {
  if (!Array.isArray(value)) {
    issue(issues, path, 'type', 'Expected an array');
    return;
  }
  if (s.minItems !== undefined && value.length < s.minItems) issue(issues, path, 'minItems', `Expected at least ${s.minItems} items`);
  if (s.maxItems !== undefined && value.length > s.maxItems) {
    // Items past the bound are not checked: an oversized array reports once.
    issue(issues, path, 'maxItems', `Expected at most ${s.maxItems} items`);
    return;
  }
  if (s.prefixItems !== undefined) {
    s.prefixItems.forEach((item, index) => {
      if (index < value.length) check(item, value[index], [...path, index], issues);
    });
    return;
  }
  value.forEach((item, index) => check(s.items, item, [...path, index], issues));
}

function checkObject(s, value, path, issues) {
  if (!isPlainObject(value)) {
    issue(issues, path, 'type', 'Expected a plain object');
    return;
  }
  const properties = s.properties ?? {};
  for (const key of s.required ?? []) {
    if (value[key] === undefined || !Object.hasOwn(value, key)) issue(issues, [...path, key], 'required', 'Required');
  }
  for (const key of Object.keys(value)) {
    const member = value[key];
    if (Object.hasOwn(properties, key)) {
      if (member !== undefined) check(properties[key], member, [...path, key], issues);
    } else if (s.additionalProperties === false) {
      issue(issues, [...path, key], 'additionalProperties', 'Unknown member');
    } else if (s.additionalProperties !== undefined) {
      const names = s.propertyNames;
      if (names !== undefined && (characters(key) < (names.minLength ?? 0) || characters(key) > names.maxLength)) {
        issue(issues, [...path, key], 'propertyNames', `Expected a key of ${names.minLength ?? 0} to ${names.maxLength} characters`);
      }
      check(s.additionalProperties, member, [...path, key], issues);
    }
  }
}

/** Unicode code points, as JSON Schema's length keywords and Rust's `chars()` count them; not UTF-16 units. */
function characters(text) {
  let count = 0;
  for (const _ of text) count += 1;
  return count;
}

function patternOf(source) {
  let pattern = patterns.get(source);
  if (pattern === undefined) {
    pattern = new RegExp(source, 'u');
    patterns.set(source, pattern);
  }
  return pattern;
}

function isDate(text) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  if (match === null) return false;
  const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
  return month >= 1 && month <= 12 && day >= 1 && day <= new Date(Date.UTC(year, month, 0)).getUTCDate();
}

function isDateTime(text) {
  const match = /^(\d{4}-\d{2}-\d{2})T(\d{2}):(\d{2}):(\d{2})Z$/.exec(text);
  return match !== null && isDate(match[1]) && Number(match[2]) < 24 && Number(match[3]) < 60 && Number(match[4]) < 60;
}

const FORMATS = {
  'date': isDate,
  'date-time': isDateTime,
  'date-or-date-time': text => isDate(text) || isDateTime(text),
};

const FORMAT_NAMES = {
  'date': 'an ISO date (YYYY-MM-DD)',
  'date-time': 'a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ)',
  'date-or-date-time': 'an ISO date or a UTC timestamp',
};

// Paths of the rules: `/`-separated member names from the rule's object, `*` for every item or record value, a number
// for a tuple position.

function segmentsOf(path) {
  return path === '' ? [] : path.split('/').map(segment => (/^\d+$/.test(segment) ? Number(segment) : segment));
}

/** Every value at `path` from `value`, with its full path; absent and null steps select nothing. */
function select(value, path, at) {
  let found = [{ value, path: at }];
  for (const segment of segmentsOf(path)) {
    const next = [];
    for (const { value: current, path: where } of found) {
      if (segment === '*') {
        if (Array.isArray(current)) current.forEach((item, index) => next.push({ value: item, path: [...where, index] }));
        else if (isPlainObject(current)) for (const key of Object.keys(current)) next.push({ value: current[key], path: [...where, key] });
      } else if (typeof segment === 'number') {
        if (Array.isArray(current) && segment < current.length) next.push({ value: current[segment], path: [...where, segment] });
      } else if (isPlainObject(current) && Object.hasOwn(current, segment) && current[segment] !== undefined) {
        next.push({ value: current[segment], path: [...where, segment] });
      }
    }
    found = next;
  }
  return found;
}

function one(value, path) {
  return select(value, path, [])[0]?.value;
}

function keyOf(item, key) {
  return key.map(member => String(one(item, member))).join('\u0000');
}

const RULES = {
  unique({ items, key }, value, at, issues) {
    for (const { value: list, path } of select(value, items, at)) {
      const seen = new Set();
      list.forEach((item, index) => {
        const id = key.length === 0 ? String(item) : keyOf(item, key);
        if (seen.has(id)) issue(issues, [...path, index, ...(key.length === 1 ? segmentsOf(key[0]) : [])], 'duplicate', 'Must be unique');
        seen.add(id);
      });
    }
  },

  distinct({ members, key }, value, at, issues) {
    const seen = new Set();
    for (const member of members) {
      const item = value[member];
      if (item === null || item === undefined) continue;
      const id = keyOf(item, key);
      if (seen.has(id)) issue(issues, [...at, ...segmentsOf(member)], 'duplicate', 'Must be unique');
      seen.add(id);
    }
  },

  exactKeys({ record, ids }, value, at, issues) {
    const keys = new Set(select(value, ids, []).map(found => found.value));
    for (const { value: map, path } of select(value, record, at)) {
      for (const key of keys) if (!Object.hasOwn(map, key)) issue(issues, [...path, key], 'missing-key', 'Missing key');
      for (const key of Object.keys(map)) if (!keys.has(key)) issue(issues, [...path, key], 'unknown-key', 'Unknown key');
    }
  },

  ordered({ items, key, order }, value, at, issues) {
    const suffix = segmentsOf(key);
    for (const { value: list, path } of select(value, items, at)) {
      list.forEach((item, index) => {
        if (index === 0) return;
        const [previous, current] = [one(list[index - 1], key), one(item, key)];
        const ok = order === 'descending' ? current <= previous : order === 'ascending' ? current >= previous : current > previous;
        if (!ok) issue(issues, [...path, index, ...suffix], 'order', `Dates must be ${ORDER_WORDS[order]}`);
      });
    }
  },

  aligned({ items, with: other, each }, value, at, issues) {
    const length = one(value, other).length;
    for (const { value: list, path } of select(value, items, at)) {
      if (list.length !== length) {
        issue(issues, path, 'misaligned', `Expected ${length} values, one for each ${each}, received ${list.length}`);
      }
    }
  },

  positiveFirst({ items }, value, at, issues) {
    for (const { value: list, path } of select(value, items, at)) {
      if (!((list[0] ?? 0) > 0)) issue(issues, [...path, 0], 'base', 'The first value must be a positive number');
    }
  },

  notSingle({ items }, value, at, issues) {
    for (const { value: list, path } of select(value, items, at)) {
      if (list.length === 1) issue(issues, path, 'minItems', 'Expected no items or at least two');
    }
  },

  nullWithout({ when, then }, value, at, issues) {
    if (value[when] !== null) return;
    for (const { value: figure, path } of select(value, then, at)) {
      if (figure !== null) issue(issues, path, 'period', `Must be null while ${when} is null`);
    }
  },

  memberOf({ value: member, of }, value, at, issues) {
    const allowed = select(value, of, []).map(found => found.value);
    for (const { value: text, path } of select(value, member, at)) {
      if (!allowed.includes(text)) issue(issues, path, 'enum', `Must be one of the values at ${of}`);
    }
  },

  indexOf({ index, items }, value, at, issues) {
    const length = one(value, items).length;
    for (const { value: position, path } of select(value, index, at)) {
      if (position >= length) issue(issues, path, 'maximum', `Must index ${items}`);
    }
  },

  scale({ kinds }, value, at, issues) {
    const found = select(value, kinds, []).map(kind => kind.value);
    if (found.includes('amount') && value.unit === undefined) issue(issues, [...at, 'unit'], 'required', 'Amount figures need a unit');
    if (found.some(kind => kind === 'amount' || kind === 'per_share') && value.currency === undefined) {
      issue(issues, [...at, 'currency'], 'required', 'Amount and per-share figures need a currency');
    }
  },

  companyScale({ singleCurrency }, value, at, issues) {
    const kinds = value.metrics.map(metric => metric.kind);
    const hasAmount = kinds.includes('amount');
    if (hasAmount && value.unit === undefined) issue(issues, [...at, 'unit'], 'required', 'Amount metrics need a unit');
    if (!hasAmount && !kinds.includes('per_share')) return;
    let shared;
    value.companies.forEach(({ currency }, index) => {
      const path = [...at, 'companies', index, 'currency'];
      if (currency === undefined) {
        issue(issues, path, 'required', 'Amount and per-share metrics need a currency');
      } else if (singleCurrency) {
        shared ??= currency;
        if (currency !== shared) issue(issues, path, 'currency', 'Every company must report in one currency');
      }
    });
  },

  requires({ when, is, then, must }, value, at, issues) {
    if (one(value, when) === is && one(value, then) !== must) {
      issue(issues, [...at, ...segmentsOf(when)], 'enum', `${when} ${JSON.stringify(is)} needs ${then} ${JSON.stringify(must)}`);
    }
  },

  onlyWhen({ fields, when, is }, value, at, issues) {
    if (is.includes(one(value, when))) return;
    for (const field of fields) {
      if (value[field] !== undefined) issue(issues, [...at, field], 'forbidden', `Allowed only when ${when} is ${is.join(' or ')}`);
    }
  },

  nullPointers({ record }, value, at, issues) {
    const map = value[record];
    if (map === undefined) return;
    for (const pointer of Object.keys(map)) {
      if (!pointsToNull(value, pointer)) issue(issues, [...at, record, pointer], 'pointer', 'Must point to a null figure');
    }
  },

  oneOf({ members }, value, at, issues) {
    const present = members.filter(member => value[member] !== undefined);
    if (present.length === 1) return;
    const names = members.join(', ');
    if (present.length === 0) issue(issues, at, 'one-of', `Expected one of ${names}`);
    for (const member of present.slice(1)) issue(issues, [...at, member], 'one-of', `Expected only one of ${names}`);
  },

  absent({ paths }, value, at, issues) {
    for (const path of paths) {
      for (const found of select(value, path, at)) issue(issues, found.path, 'forbidden', 'Not allowed here');
    }
  },

  pointerKeys({ record, paths }, value, at, issues) {
    const expected = new Set(
      paths.flatMap(path => select(value, path, [])).filter(found => found.value !== null).map(found => pointerOf(found.path)),
    );
    if (expected.size === 0) issue(issues, [...at, record], 'missing-key', 'Expected at least one entry');
    for (const key of expected) if (!Object.hasOwn(value[record], key)) issue(issues, [...at, record, key], 'missing-key', 'Missing key');
    for (const key of Object.keys(value[record])) if (!expected.has(key)) issue(issues, [...at, record, key], 'unknown-key', 'Unknown key');
  },

  flow({ links, tolerance }, value, at, issues) {
    for (const { value: list, path } of select(value, links, at)) {
      const [inflow, outflow, next] = [new Map(), new Map(), new Map()];
      list.forEach(({ source, target, value: amount }, index) => {
        if (source === target) {
          issue(issues, [...path, index, 'target'], 'self-link', 'Must not flow into its own source');
          return;
        }
        inflow.set(target, (inflow.get(target) ?? 0) + amount);
        outflow.set(source, (outflow.get(source) ?? 0) + amount);
        next.set(source, [...(next.get(source) ?? []), target]);
      });
      if (hasCycle(next)) issue(issues, path, 'cycle', 'Links must not form a cycle');
      for (const [node, out] of outflow) {
        // A node nothing flows into is where the flow starts.
        if (!inflow.has(node)) continue;
        const into = inflow.get(node);
        if (out - into > tolerance * into) issue(issues, path, 'outflow', `${node} must not send out more than flows into it`);
      }
    }
  },
};

/** Whether the edges `next` (node to the nodes it flows into) close a cycle: Kahn's sort leaves a node unvisited. */
function hasCycle(next) {
  const indegree = new Map();
  for (const [node, targets] of next) {
    indegree.set(node, indegree.get(node) ?? 0);
    for (const target of targets) indegree.set(target, (indegree.get(target) ?? 0) + 1);
  }
  const ready = [...indegree].filter(([, degree]) => degree === 0).map(([node]) => node);
  let visited = 0;
  while (ready.length > 0) {
    visited += 1;
    for (const target of next.get(ready.pop()) ?? []) {
      indegree.set(target, indegree.get(target) - 1);
      if (indegree.get(target) === 0) ready.push(target);
    }
  }
  return visited < indegree.size;
}

/** The RFC 6901 pointer of `path`. */
function pointerOf(path) {
  return path.map(token => `/${String(token).replaceAll('~', '~0').replaceAll('/', '~1')}`).join('');
}

/** Whether the RFC 6901 `pointer` from `value` reaches a null. */
function pointsToNull(value, pointer) {
  if (!pointer.startsWith('/')) return false;
  let current = value;
  for (const raw of pointer.slice(1).split('/')) {
    const token = raw.replaceAll('~1', '/').replaceAll('~0', '~');
    if (Array.isArray(current)) {
      if (!/^(0|[1-9]\d*)$/.test(token) || Number(token) >= current.length) return false;
      current = current[Number(token)];
    } else if (isPlainObject(current) && Object.hasOwn(current, token)) {
      current = current[token];
    } else {
      return false;
    }
  }
  return current === null;
}
