const { chromium } = require("playwright");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const url = "http://127.0.0.1:" + (process.env.PORT || 8000) + "/";
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || undefined,
    headless: !process.env.DISPLAY,
  });
  try {
    const p = await browser.newPage();
    await p.goto(url + "schema.json");
    const result = await p.evaluate(
      async (grid) => {
        const {
          instance: { exports: e },
        } = await WebAssembly.instantiateStreaming(fetch("td2.wasm"), {
          env: { now: () => performance.now() },
        });
        const data = await (await fetch("schema.json")).json();
        data.forEach((v, i) => e.set_param(i, Number(v.value)));
        if (!e.start(12345, 67890, 2, 2)) throw Error("No start");
        const start = new Float64Array(e.memory.buffer.slice(e.data(), e.data() + e.len()));
        for (const [file, id] of [
          ["options.bin", 0],
          ["species.bin", 8],
          ["megapack.bin", -1],
          ["kit.bin", 9],
        ]) {
          const bytes = new Uint8Array(await (await fetch(file)).arrayBuffer());
          const pointer = e.reserve_input(bytes.length);
          new Uint8Array(e.memory.buffer, pointer, bytes.length).set(bytes);
          if ((id === -1 ? e.mount() : e.settings(id)) !== 0) throw Error(file);
        }
        e.hydro(start[3], start[4]);
        const d = grid.map(([x, z, y]) => Math.abs(e.height(x, z) - y));
        return { points: d.length, exact: d.filter((x) => x === 0).length, max: Math.max(...d) };
      },
      JSON.parse(fs.readFileSync("tests/fixtures/grid.json")),
    );
    console.log(result);
    assert.equal(result.points, 5402);
    assert(result.max <= 0.001);
    fs.writeFileSync("build/chromium.json", JSON.stringify(result));
    if (process.argv.includes("--render")) {
      const errors = [];
      p.on("console", (message) => {
        if (message.type() === "error") errors.push(message.text());
      });
      p.on("pageerror", (error) => errors.push(String(error)));
      await p.setViewportSize({ width: 1040, height: 566 });
      await p.goto(url);
      await p.waitForFunction(() => document.querySelector("#loading").hidden, undefined, {
        timeout: 420000,
      });
      await p.waitForFunction(() => document.querySelector("#state").textContent.includes("381"));
      await p.screenshot({ path: "build/browser.png", timeout: 480000 });
      assert.deepEqual(errors, []);
    }
  } finally {
    await browser.close();
  }
})();
