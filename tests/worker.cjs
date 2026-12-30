// Exercise the packaged Worker with precisely the files a static host serves.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const web = path.resolve(__dirname, "../dist/web");
const read = (file) => fs.readFileSync(path.join(web, file));
global.fetch = async (file) => ({
  arrayBuffer: () => Uint8Array.from(read(file)).buffer,
  json: () => JSON.parse(read(file)),
});
const visible = new Set();
const counts = {};
const totals = [];
let last;
global.postMessage = (m) => {
  counts[m.type] = (counts[m.type] || 0) + 1;
  if (m.type === "error") throw Error(m.message);
  if (m.type === "tile") {
    assert(m.data.byteLength > 8);
    visible.add(m.id);
  }
  if (m.type === "remove") visible.delete(m.id);
  if (m.type === "ready") {
    assert.equal(visible.size, m.count);
    last = m.count;
  }
  if (m.type === "complete") {
    totals.push(last);
    console.log(last, "visible terrain tiles", counts);
  }
};
require(path.join(web, "worker.js"));
(async () => {
  const schema = JSON.parse(read("schema.json"));
  const values = schema.map((item) => item.value);
  await onmessage({ data: { type: "generate", seed: [12345, 67890], relief: 2, scale: 2, values } });
  const near = counts.nature || 0;
  await onmessage({ data: { type: "move", position: [19181, 4.76617, -24953] } });
  assert.deepEqual(totals, [381, 361]);
  assert(counts.water && counts.plants && counts.nature > near);
  assert.equal(counts.depths, 2);
})().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
