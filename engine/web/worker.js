// Runs inside a worker of the browser. It gets { id, module } once, then { id, question, font? }, and gives back { id, answer, files }.
// The module imports nothing, and this file calls nothing that could send anything: the only way out is postMessage to the page.
'use strict';
let engine;
const text = new TextDecoder(), bytes = new TextEncoder();
function write(data) {
  const at = Number(engine.room(data.length)); // first ask, then look at the memory: the call can make it larger
  new Uint8Array(engine.memory.buffer, at, data.length).set(data);
}
onmessage = async ({ data: { id, module, question, font } }) => {
  try {
    if (module) {
      engine = (await WebAssembly.instantiate(module, {})).exports;
      return postMessage({ id, answer: {} });
    }
    const t = performance.now();
    if (font) {
      write(new Uint8Array(font));
      engine.font_is_in();
    }
    write(bytes.encode(JSON.stringify(question)));
    const count = engine.ask(), files = [];
    for (let i = 0; i < count; i++) files.push(new Uint8Array(engine.memory.buffer, Number(engine.file(i)), engine.file_bytes(i)).slice().buffer);
    const answer = JSON.parse(text.decode(new Uint8Array(engine.memory.buffer, Number(engine.answer()), engine.answer_bytes())));
    postMessage({ id, answer, files, ms: performance.now() - t, memory: engine.memory.buffer.byteLength }, files);
  } catch (e) {
    // A stop in the middle: no memory left, or a mistake in the engine. The page has to start a new worker.
    const code = engine?.memory_is_full?.() ? 'memory' : e instanceof WebAssembly.RuntimeError ? 'engine_stopped' : 'browser';
    postMessage({ id, answer: { error: { code, what: String(e) } }, files: [], dead: true });
  }
};
