const { chromium } = require("playwright");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const url = process.env.ATELIER_URL ?? "http://127.0.0.1:" + (process.env.PORT || 8000) + "/";
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || undefined,
    headless: !process.env.DISPLAY,
    args: process.env.MESA ? ["--use-gl=angle", "--use-angle=gl", "--ignore-gpu-blocklist",
      "--disable-gpu-sandbox", "--disable-dev-shm-usage"] : [],
  });
  try {
    const p = await browser.newPage();
    await p.goto(url + "schema.json");
    const result = await p.evaluate(
      async (grid) => {
        const {
          instance: { exports: e },
        } = await WebAssembly.instantiateStreaming(fetch("terraforge.wasm"), {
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
      await p.setViewportSize({ width: 1284, height: 596 });
      await p.goto(url);
      await p.evaluate(() => {
        if (document.documentElement.lang !== 'fr') document.getElementById('language').click();
      });
      const setTime = async (value) => p.evaluate((minute) => {
        const input = document.getElementById("hour");
        input.value = minute;
        input.dispatchEvent(new Event("input"));
      }, value);
      await setTime(570);
      await p.waitForFunction(() => document.querySelector("#loading").hidden, undefined, {
        timeout: 420000,
      });
      await p.waitForFunction(() => document.querySelector("#state").textContent.includes("381"));
      assert.equal(await p.locator("#groups input").count(), 124);
      assert.equal(await p.locator("#clock").textContent(), "09:30");
      for (const [minute, name] of [[570, "matin"], [1080, "soir"], [1320, "nuit"]]) {
        await setTime(minute);
        await p.waitForFunction(() => !pendingTime);
        await p.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
        await p.screenshot({ path: "build/" + name + ".png", timeout: 480000 });
        if (minute === 570) {
          await p.locator("#canvas").screenshot({
            path: "build/web-vue.png", style: "#bar,.help{visibility:hidden}", timeout: 180000,
          });
        }
      }
      await p.evaluate(() => {
        window.originalWorker = worker;
        document.getElementById('language').click();
      });
      assert.equal(await p.locator('#generate').textContent(), 'Generate landscape');
      assert(await p.evaluate(() => worker === window.originalWorker && document.getElementById('loading').hidden));
      await p.screenshot({path:'build/english.png', timeout:120000});
      await p.click('[data-tab="light"]', { timeout: 120000 });
      await p.click("#pause", { timeout: 120000 });
      await p.waitForFunction(() => document.getElementById("clock").value !== "22:00", undefined, {timeout: 120000});
      for(const mode of ["fluide","eco","godot"]){
        await p.selectOption("#quality",mode,{timeout:120000});
        await p.waitForFunction(()=>!pendingQuality, undefined, {timeout:120000});
        assert(await p.locator("#loading").isHidden());
      }
      const pin = async () => {
        await p.evaluate(() => {
          document.getElementById('setView').value = '';
          document.getElementById('pin').click();
        });
        await p.waitForFunction(() => document.getElementById('setView').value !== '', undefined, {timeout:120000});
        return p.inputValue('#setView');
      };
      const start = await pin();
      assert.match(start, /^paysage\.SetView\(.+18\.00000, 1\.50000\)$/);
      await p.mouse.move(650,260);
      await p.mouse.down();
      await p.mouse.move(690,280);
      await p.mouse.up();
      const turned = await pin();
      assert.notEqual(turned, start);
      await p.mouse.move(760,310);
      await p.keyboard.down('ArrowUp');
      await p.waitForFunction(() => landscape.buttons === 4);
      await p.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      await p.evaluate(() => window.dispatchEvent(new Event('blur')));
      assert.equal(await p.evaluate(() => landscape.buttons), 0);
      await p.keyboard.up('ArrowUp');
      const stopped = await pin();
      assert.notEqual(stopped, turned);
      await p.mouse.move(820,370);
      assert.equal(await pin(), stopped);
      await p.evaluate(() => document.getElementById('home').click());
      assert.equal(await pin(), start);
      console.log('PASS | camera position and angle after drag, loss of focus and return');
      assert.deepEqual(errors, []);
    }
  } finally {
    await browser.close();
  }
})();
