// One script file for the page: the module as text, the worker, and startEngine. The page may then forbid every address (connect-src 'none').
//   node engine/web/bundle.mjs engine.wasm out.js      Use:  const engine = startEngine(FONTGRAFT_MODULE, FONTGRAFT_WORKER);
import { readFileSync, writeFileSync } from 'node:fs';
const [module, out] = process.argv.slice(2), text = (n) => readFileSync(new URL(n, import.meta.url), 'utf8');
if (WebAssembly.Module.imports(new WebAssembly.Module(readFileSync(module))).length) throw new Error('the module wants something from outside');
writeFileSync(out, `// Made by web/bundle.mjs. Do not change by hand.\nconst FONTGRAFT_MODULE = Uint8Array.from(atob("${readFileSync(module).toString('base64')}"), (c) => c.charCodeAt(0));\nconst FONTGRAFT_WORKER = ${JSON.stringify(text('worker.js')).replaceAll('</', '<\\/')};\n${text('engine.js')}`);
console.log(out, (readFileSync(out).length / 1e6).toFixed(2), 'MB');
