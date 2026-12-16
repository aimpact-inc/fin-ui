// Builds the crate in this folder for wasm32 with the workspace's `wasm` profile and puts the module next to the loader.
import { execFileSync } from 'node:child_process';
import { copyFileSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
execFileSync(
  'cargo',
  ['build', '--locked', '--profile', 'wasm', '--target', 'wasm32-unknown-unknown', '-p', 'fin-ui-static'],
  { cwd: root, stdio: 'inherit' },
);
const built = new URL('../../target/wasm32-unknown-unknown/wasm/fin_ui_static.wasm', import.meta.url);
const out = new URL('./fin-ui-static.wasm', import.meta.url);
copyFileSync(built, out);
console.log(`fin-ui-static.wasm: ${statSync(out).size} bytes`);
