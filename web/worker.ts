export {};

// A fresh instance per comparison keeps user text out of the samples instance.
self.onmessage = ({ data: { module, before, after } }) => {
  try {
    const wasm = new WebAssembly.Instance(module).exports as {
      memory: WebAssembly.Memory;
      input_ptr(): number;
      run_comparison(first: number, second: number): number;
      output_len(): number;
    };
    const encode = new TextEncoder();
    const a = encode.encode(before),
      b = encode.encode(after);
    if (a.length > 8192 || b.length > 8192) {
      postMessage({ error: "limit" });
      return;
    }
    const ptr = wasm.input_ptr();
    const input = new Uint8Array(wasm.memory.buffer, ptr, a.length + b.length);
    input.set(a);
    input.set(b, a.length);
    const output = wasm.run_comparison(a.length, b.length);
    const bytes = new Uint8Array(wasm.memory.buffer, output, wasm.output_len());
    postMessage(JSON.parse(new TextDecoder().decode(bytes)));
  } catch {
    postMessage({ error: "invalid" });
  }
};
