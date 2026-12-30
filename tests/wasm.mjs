import fs from "node:fs";
const path = new URL("../dist/web/terraforge.wasm", import.meta.url);
const {
  instance: { exports: e },
} = await WebAssembly.instantiate(fs.readFileSync(path), { env: { now: () => performance.now() } });
const take = () => e.memory.buffer.slice(e.data(), e.data() + e.len());
console.time("relief");
if (!e.start(12345, 67890, 2, 2)) throw Error("No start cell");
const view = new Float64Array(take());
console.log(view);
console.timeEnd("relief");
for (const [file, id] of [
  ["options.bin", 0],
  ["species.bin", 8],
]) {
  const bytes = fs.readFileSync(new URL(file, path));
  const pointer = e.reserve_input(bytes.length);
  new Uint8Array(e.memory.buffer, pointer, bytes.length).set(bytes);
  if (e.settings(id) !== 0) throw Error("Incompatible v162 settings");
}
console.time("hydro");
e.hydro(view[3], view[4]);
console.timeEnd("hydro");
console.log("Elevation", e.height(4269, -34749), e.height(19181, -24953));
e.terrain(4256, -34784, 64);
console.log("Mesh", e.len(), new Float32Array(take(), 0, 2));
if (process.argv[2]) {
  const data = JSON.parse(fs.readFileSync(process.argv[2]));
  const errors = data.map(([x, z, y]) => Math.abs(e.height(x, z) - y));
  const max = Math.max(...errors);
  console.log(
    "Points",
    errors.length,
    "Exact",
    errors.filter((d) => d === 0).length,
    "Max error",
    max,
    "Mean error",
    errors.reduce((a, b) => a + b) / errors.length,
  );
  const result = {
    points: errors.length,
    exact: errors.filter((d) => d === 0).length,
    max,
    mean: errors.reduce((a, b) => a + b) / errors.length,
  };
  fs.writeFileSync(new URL("../build/accuracy.json", import.meta.url), JSON.stringify(result));
  if (errors.length !== 5402 || !(max <= 0.001)) process.exitCode = 1;
}
