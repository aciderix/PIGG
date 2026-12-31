// Exercise the HTML input boundary without downloading the texture pack.
// tests/browser.cjs --render exercises the same UI with the real Godot export.
const {chromium} = require('playwright');
const assert = require('node:assert/strict');
const url = process.env.ATELIER_URL || 'http://127.0.0.1:8000/';
(async () => {
    const browser = await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
    try {
        const p = await browser.newPage({viewport:{width:1284,height:606},hasTouch:true});
        const errors = [];
        p.on('pageerror', e => errors.push(e.message));
        await p.route('**/world.js', r => r.fulfill({contentType:'text/javascript',body:`
            document.body.removeAttribute('data-pack');
            window.Worker = class {
                terminate() {}
                postMessage(m) {
                    if(m.type === 'generate') {
                        landscape.rendered(381);
                        landscape.idle();
                    }
                }
            };
            window.Engine = class { startGame() { landscape.connected(); } };
        `}));
        await p.goto(url);
        await p.waitForFunction(()=>document.querySelector('#loading').hidden);
        // A live language change must preserve the world, selected fields, search and undo stack.
        await p.evaluate(() => {
            window.firstWorker = worker;
            if (document.documentElement.lang === 'fr') document.querySelector('#language').click();
        });
        assert.equal(await p.textContent('#generate'),'Generate landscape');
        assert.equal(await p.getAttribute('#canvas','aria-label'),'3D landscape view');
        await p.click('[data-tab="advanced"]');
        await p.fill('#search','beach');
        const matches = await p.locator('#groups input:visible').count();
        assert(matches >= 8);
        await p.fill('#p-small_beachScaleMin','0.92');
        await p.click('#language');
        assert.equal(await p.textContent('#generate'),'Générer le paysage');
        assert.equal(await p.locator('#groups input:visible').count(),matches);
        assert.equal(await p.inputValue('#p-small_beachScaleMin'),'0.92');
        assert.equal(await p.inputValue('#search'),'beach');
        assert(await p.evaluate(() => firstWorker === worker && variants.length === 1));
        assert.equal(new URL(p.url()).searchParams.get('lang'),'fr');
        await p.click('[data-tab="world"]');
        await p.click('#defaults');
        assert.equal(await p.inputValue('#search'),'');
        assert.notEqual(await p.inputValue('#p-small_beachScaleMin'),'0.92');
        const mask = () => p.evaluate(()=>landscape.buttons);
        const press = async key => {
            await p.keyboard.down(key);
            const held = await mask();
            await p.keyboard.up(key);
            return held;
        };
        await p.click('#canvas');
        assert.equal(await press('ArrowUp'),4);
        await p.keyboard.down('w');
        await p.keyboard.down('ArrowUp');
        await p.keyboard.up('w');
        assert.equal(await mask(),4);
        await p.focus('#seedX');
        assert.equal(await mask(),0);
        await p.keyboard.up('ArrowUp');
        assert.equal(await press('ArrowDown'),0);
        await p.click('#canvas');
        for (const event of ['blur','visibilitychange','pagehide']) {
            await p.keyboard.down('d');
            assert.equal(await mask(),2);
            await p.evaluate(e => (e==='visibilitychange'?document:window).dispatchEvent(new Event(e)),event);
            assert.equal(await mask(),0);
            await p.keyboard.up('d');
        }
        await p.mouse.move(700,300);
        await p.mouse.down();
        await p.mouse.move(713,311);
        await p.mouse.up();
        await p.mouse.move(745,399);
        assert.deepEqual(await p.evaluate(()=>navigation.look()), {type:'look',dx:13,dy:11});
        assert.equal(await p.evaluate(()=>navigation.look()),null);
        await p.click('[data-tab="advanced"]');
        await p.fill('#search','densite');
        assert.equal(await p.locator('#groups input:visible').count(),1);
        await p.fill('#p-islandDensity','0');
        await p.click('#generate');
        assert.equal(await p.evaluate(()=>document.activeElement.id),'p-islandDensity');
        await p.fill('#p-islandDensity','0.3');
        await p.click('[data-tab="world"]');
        await p.fill('#seedX','546');
        await p.click('#generate');
        await p.click('#undo');
        assert.notEqual(await p.inputValue('#seedX'),'546');
        await p.click('#redo');
        assert.equal(await p.inputValue('#seedX'),'546');
        await p.click('[data-tab="profiles"]');
        const config = await p.evaluate(()=>settings());
        const load = data => p.setInputFiles('#file',{name:'profile.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(data))});
        await load({...config,seed:[10,20],params:{...config.params,beachGrassBlend:'invalid'}});
        await p.waitForSelector('#notice.error');
        assert.deepEqual(await p.evaluate(()=>settings()),config);
        await p.click('#language');
        assert.match(await p.textContent('#notice'), /Missing or invalid parameter/);
        assert.equal(await p.locator('#groups input').count(),124);
        assert.equal(await p.locator('#groups label span[data-en][data-fr]').count(),124);
        await p.click('#language');
        await load({...config,seed:[10,20]});
        await p.waitForSelector('#seedX');
        assert.equal(await p.inputValue('#seedX'),'10');
        assert.deepEqual(errors,[]);
        for (const [width,height] of [[390,844],[320,568],[844,390]]) {
            await p.setViewportSize({width,height});
            await p.reload();
            await p.waitForSelector('#pad');
            assert.equal(await p.getAttribute('html','lang'),'fr');
            await p.tap('#language');
            assert.equal(await p.getAttribute('html','lang'),'en');
            assert.equal(await p.inputValue('#quality'),'eco');
            assert(await p.isHidden('#sheet'));
            assert.equal(await p.inputValue('#quality'),'eco');
            const pad = p.locator('[data-drive="4"]');
            const box = await pad.boundingBox();
            const session = await p.context().newCDPSession(p);
            await session.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:box.x+20,y:box.y+20}]});
            assert.equal(await mask(),4);
            await session.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
            assert.equal(await mask(),0);
            await session.detach();
            for(const name of ['world','advanced','light','profiles']) {
                await p.tap('[data-tab="'+name+'"]');
                assert(await p.isVisible('#'+name));
                assert(await p.isHidden('#pad'));
                assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),width);
                assert(await p.evaluate(()=>document.querySelector('#scroll').scrollWidth<=document.querySelector('#scroll').clientWidth));
            }
            await p.tap('#language');
            assert.equal(await p.textContent('#tabTitle'),'Profils');
            await p.tap('#close');
            assert(await p.isHidden('#sheet'));
        }
        assert.deepEqual(errors,[]);
        console.log('PASS | camera focus, keys, drag, touch cancel, profiles, history, validation, mobile layout');
    } finally {await browser.close();}
})().catch(error=>{console.error(error);process.exitCode=1;});
