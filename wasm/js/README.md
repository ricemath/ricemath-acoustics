# @ricemath/acoustics

Acoustics functions of [ricemath-acoustics](https://github.com/ricemath/ricemath-acoustics-rust) as a
WebAssembly module with a small JavaScript wrapper. All math runs in the module; the wrapper computes nothing.

## Install

```sh
npm install @ricemath/acoustics
```

Node 22 or later. The package holds the `.wasm` file; it has no dependencies.

## Example (Node)

```js
import { load, AcousticsError } from '@ricemath/acoustics';

const m = await load(); // no argument: loads acoustics.wasm packaged next to acoustics.js
console.log(m.version);
console.log(m.f64.dbFromPowerRatio(2.5));
try {
  console.log(m.f64.speedOfSoundAir(20));
} catch (e) {
  if (e instanceof AcousticsError) console.log(e.code, e.input, e.reason);
  else throw e;
}
```

`load(bytes)` with an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module` also works. In a
browser, `load()` fetches `acoustics.wasm` from the URL next to `acoustics.js`.

Full reference: [docs/wasm.md](https://github.com/ricemath/ricemath-acoustics-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
