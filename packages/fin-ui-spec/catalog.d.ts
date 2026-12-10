/** A Host-bound component's `com_aimpact_genui` declaration. */
export interface HostBinding {
  readonly hostBound: true;
  readonly dataProp: 'snapshot';
  readonly evidence: readonly string[];
  readonly citable: boolean;
  readonly asOf: string;
}

/** fin-ui's A2UI v1.0 finance catalog (`catalog/catalog.json`), as published. */
export declare const FINANCE_CATALOG: {
  readonly catalogId: 'aimpact-inc/fin-ui/finance/v1';
  readonly protocolVersion: '1.0';
  readonly components: {
    readonly [name: string]: {
      readonly metadata: { readonly extensions: { readonly com_aimpact_genui: HostBinding } };
      readonly properties: { readonly [prop: string]: unknown };
      readonly required: readonly string[];
    };
  };
  readonly [member: string]: unknown;
};
