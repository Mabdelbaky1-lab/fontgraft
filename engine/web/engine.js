// The page's side of the engine.
//   const engine = startEngine(moduleBytes, workerText, kept);     // kept: the list "reserved" of page/fonts/fonts.json, or nothing
//   const font = await engine.open(file, licenceText);            // what is in it, and its number font.font
//   const { answer, files } = await engine.view(recipe, 'regular', text);   // files[0]: the font for the view; null when a newer question came
//   const { answer, files } = await engine.make(recipe, checked); // files[0]: the .zip
// After a stop in the middle a new worker starts and all fonts are read again; numbers stay the same.
function startEngine(moduleBytes, workerText, kept) {
  const module = WebAssembly.compile(moduleBytes);
  // A worker from a blob address is bound by the rules (Content-Security-Policy) of this page: it cannot send anything either.
  const address = URL.createObjectURL(new Blob([workerText], { type: 'text/javascript' }));
  const waiting = new Map(), fonts = [];
  let worker, count = 0, next = null, busy = false, ready;
  function send(message, move) {
    return new Promise((ok) => { const id = ++count; waiting.set(id, ok); worker.postMessage({ id, ...message }, move ?? []); });
  }
  async function start() {
    worker = new Worker(address);
    worker.onmessage = ({ data }) => { const ok = waiting.get(data.id); waiting.delete(data.id); if (data.dead) again(); ok?.(data); };
    await send({ module: await module });
    if (kept) await send({ question: { do: 'kept', list: kept } });
    for (const f of fonts) await send({ font: f.bytes, question: f.question });
  }
  function again() {
    worker.terminate();
    for (const ok of waiting.values()) ok({ answer: { error: { code: 'engine_stopped', what: '' } }, files: [] });
    waiting.clear();
    ready = start();
  }
  ready = start();
  const ask = async (question, font) => { await ready; return send({ question, font }); };
  return {
    ask,
    async open(file, licence = '', index = 0) {
      const bytes = await file.arrayBuffer(), question = { do: 'open', file: file.name ?? '', licence, index };
      const r = await ask(question, bytes);
      if (!r.answer.error) fonts.push({ bytes, question });
      return r.answer;
    },
    // Only the newest question counts: while one is running, later ones replace each other.
    async view(recipe, style = 'regular', only) {
      next?.(null);
      if (busy) { const go = await new Promise((ok) => (next = ok)); next = null; if (!go) return null; }
      busy = true;
      const r = await ask({ do: 'mix', style, only, recipe });
      busy = false;
      next?.(true);
      return r;
    },
    make: (recipe, checked = false) => ask({ do: 'make', recipe, checked }),
    rights: (recipe) => ask({ do: 'rights', recipe }),
    shapes: (font, chars, from = 0, most = 500) => ask({ do: 'shapes', font, chars, from, most }),
    stop: () => { worker.terminate(); URL.revokeObjectURL(address); },
  };
}
