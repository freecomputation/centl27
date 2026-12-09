// SPDX-License-Identifier: AGPL-3.0-only
let kernel;
async function loadKernel() {
  const bytes = self.embeddedWasm
    ? Uint8Array.from(atob(self.embeddedWasm), c => c.charCodeAt(0))
    : await fetch(new URL('kernel.wasm', self.location.href)).then(response => {
        if (!response.ok) throw Error('The kernel download failed.');
        return response.arrayBuffer();
      });
  const { instance } = await WebAssembly.instantiate(bytes);
  if (instance.exports.centl_abi_version() !== 1) throw Error('The kernel and workbench versions differ.');
  return instance.exports;
}
self.onmessage = async ({data}) => {
  try {
    kernel ??= loadKernel();
    const api = await kernel;
    const input = new TextEncoder().encode(data);
    if (input.length > 8192) throw Error('Notebook exceeds 8192 UTF-8 bytes.');
    new Uint8Array(api.memory.buffer, api.centl_input(), input.length).set(input);
    const start = api.centl_evaluate(input.length);
    const output = new Uint8Array(api.memory.buffer, start, api.centl_output_len());
    self.postMessage(JSON.parse(new TextDecoder().decode(output)));
  } catch (error) {
    kernel = undefined;
    self.postMessage({ok:false, message:error.message});
  }
};
