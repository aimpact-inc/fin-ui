---
schemaVersion: archcontext.adr/v1
title: "Rust-first finance components, optional nsh-design primitives, and native gen-ui-nsh catalog"
decidedAt: 2026-12-14
appliesTo:
  - fin-ui
  - fin-ui/catalog
  - fin-ui-spec
---

# ADR-0001: Rust-First Finance Components, Optional `nsh-design` Primitives, and Native `gen-ui-nsh` Catalog

Tracking issues: [aimpact-inc/fin-ui#87](https://github.com/aimpact-inc/fin-ui/issues/87) (`#88`, `#89`) · Upstream ecosystem tracks: [aimpact-inc/gen-ui#61](https://github.com/aimpact-inc/gen-ui/issues/61), [aimpact-inc/nsh-design#11](https://github.com/aimpact-inc/nsh-design/issues/11) · Consumers: [Ancienttwo/excelrs#148](https://github.com/Ancienttwo/excelrs/issues/148), [aimpact-inc/byok-sdk#3224](https://github.com/aimpact-inc/byok-sdk/issues/3224).

## Context

`fin-ui` already separates pure financial computation (`src/core`, zero NSH dependencies), Rust NSH finance components (`src/{base,charts,cards}` with `nsh-base = { version = "0.9", default-features = false, features = ["plot"] }`), and Rust-generated JS/TS wire contracts (`packages/fin-ui-spec`: `contract.js`, `contract.d.ts`, `schema.json` generated from `src/cards/spec`).

Two ecosystem gaps remain:
1. `src/base/` hand-maintains generic visual wrappers (`Card`, `Badge`, `Segmented`) that overlap with the Rust-first `nsh-design` visual foundation (`aimpact-inc/nsh-design#11`).
2. `aimpact-inc/fin-ui/finance/v1` catalog registration (`catalog/nsh/catalog.tsx`) is a TSX wrapper around the Rust components, preventing Zero-QuickJS Rust apps (`excelrs`) from mounting the finance catalog natively inside `gen-ui-nsh`.

## Decisions

### D1. Keep `fin-ui` Rust-First and Standalone-Installable

- `src/core` remains 100% pure Rust with zero `nsh_*`, `nsh-design`, or `gen-ui` dependencies.
- `packages/fin-ui-spec` continues generating `contract.js`, `contract.d.ts`, and `schema.json` from `src/cards/spec` as the single wire contract authority (`FIN_UI_BLESS=1 cargo test --test spec_package`).
- Standalone `fin-ui` charts and cards remain installable without requiring `gen-ui` or mandatory `nsh-design`.

### D2. Optionally Reuse `nsh-design` Rust Visual Primitives

- Duplicated generic visual wrappers in `src/base/` (`Card`, `Badge`, `Segmented`) reuse Rust-first `nsh-design` recipes through the optional `nsh-design` Cargo feature, preserving PR `#81`'s host-owned card styling (`cardClass` / style overrides) and standalone buildability.
- Domain-specific financial semantics remain exclusively in `fin-ui`: price direction conventions (`delta.rs`), missing-value states (`missing.rs`), `Data as of` (`as_of.rs`), cues (`cue.rs`), locales (`locale.rs`), `WeightBar` (`weight_bar.rs`), and `Table` (`table.rs`), whose columns and cells carry these semantics.

### D3. Register the Catalogs in Rust for Rust Apps and in TSX for TSX Apps

- `catalog/rust/` registers all `aimpact-inc/fin-ui/finance/v1` components (`catalog/catalog.json`) directly into `gen-ui-nsh`'s Rust `CatalogRegistry`, decoding bound snapshots with `fin-ui`'s Rust spec types while preserving host-bound data guarantees (model output never supplies financial figures).
- Dependency direction is strictly `fin-ui/catalog -> {fin-ui, gen-ui-nsh}`: `gen-ui-nsh` never depends on `fin-ui`, and standalone `fin-ui` never depends on `gen-ui`.
- `nsh-base` remains strictly `default-features = false, features = ["plot"]` so pure-Rust Web WASM consumers (`excelrs`) never pull editor/terminal crates via Cargo feature unification.
- `catalog/nsh/catalog.tsx` (exported as `fin-ui/catalog`) registers the same catalogs for TSX apps, and it stays. `nsh-gen-ui`'s `HybridCatalogRegistry` takes domain catalogs only as TSX leaf catalogs, so a TSX app cannot register `catalog/rust/`.
- Both registrations are thin: `catalog/catalog.json` and `catalog/web-catalog.json` own the wire contract, and `fin-ui`'s Rust components own the drawing. A component added to a catalog is added to both registrations in the same change. Each registration's render test fails when a component of `catalog.json` is not drawn.

## Restrictions Placed on Downstream Consumers

| Restriction | Invariant Protected | How a Downstream Does the Same Job Within It |
|---|---|---|
| `fin-ui/catalog` depends on `fin-ui` and `gen-ui-nsh`; standalone `fin-ui` does not depend on `gen-ui` | Keeps charts/cards usable in non-agent apps without pulling A2UI runtime and keeps `gen-ui` domain-neutral | Depend on `fin-ui` for direct component usage, or enable/depend on `fin-ui/catalog` when registering into `gen-ui-nsh` |
| `nsh-base` stays pinned to `default-features = false, features = ["plot"]` | Prevents Cargo feature unification from inflating `wasm32` bundles in `excelrs` and embedded players | Enable other `nsh-base` features at the application crate when needed |
| Host-bound finance catalog components reject model-typed numbers | Preserves audited data provenance across Rust and TSX consumers | Resolve snapshots in the Host (or `excelrs` `ActorStage`) and pass verified snapshots via `com_aimpact_genui` bindings |
| The one exception to the row above is `WebSourced`, in a catalog of its own (`aimpact-inc/fin-ui/finance-web/v1`): it takes figures a model typed, each with a quote from a public page that the Host read ([byok-sdk ADR-0095](https://github.com/aimpact-inc/byok-sdk/blob/main/docs/adr/ADR-0095-web-sourced-figures.md)). Its mark cannot be turned off, and the finance catalog does not list it | A reader can tell a figure from the web from a verified one, and the Host sends `UpgradeRequired` to an older renderer, which cannot draw it as verified | Register the web-sourced catalog beside the finance catalog and bind the snapshot the Host checked. For unmarked data, bind a verified snapshot to a finance catalog component |

## Retired Options

- **Rebuilding a separate JS/TS contract generator for `packages/fin-ui-spec`**: unnecessary because `contract.js`, `contract.d.ts`, and `schema.json` are already generated from `src/cards/spec`.
- **Deleting `catalog/nsh/catalog.tsx` once TSX consumers switch to `catalog/rust/`**: the original decision, retired because TSX apps have no way to make that switch. Deleting it would leave each TSX app to keep its own copy of the registration. Reconsider when `nsh-gen-ui` lets a TSX app register a native Rust catalog.
