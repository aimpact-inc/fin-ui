import type { HostBinding } from './catalog.js';

/**
 * fin-ui's A2UI v1.0 catalog of web-sourced views (`catalog/web-catalog.json`), as published. It is a catalog of its
 * own, so that the Host sends `UpgradeRequired` to a renderer that does not declare it, and no renderer draws the
 * figures as verified ones. It declares no `asOf`: a report's "Data as of" counts verified blocks only.
 */
export declare const WEB_SOURCED_CATALOG: {
  readonly catalogId: 'aimpact-inc/fin-ui/finance-web/v1';
  readonly protocolVersion: '1.0';
  readonly components: {
    readonly WebSourced: {
      readonly metadata: { readonly extensions: { readonly com_aimpact_genui: Omit<HostBinding, 'asOf'> } };
      readonly properties: { readonly [prop: string]: unknown };
      readonly required: readonly string[];
    };
  };
  readonly [member: string]: unknown;
};
