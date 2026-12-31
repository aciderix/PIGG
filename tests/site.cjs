// Run against the Pages export (a subdirectory is fine).
const {chromium} = require('playwright');
const assert = require('node:assert/strict');
const url = process.env.PAGES_URL || 'http://127.0.0.1:8000/';
(async () => {
    const browser = await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
    try {
        const page = await browser.newPage({locale:'fr-FR'});
        const errors = [];
        page.on('pageerror', e => errors.push(e.message));
        await page.goto(url);
        assert.equal(await page.getAttribute('html','lang'),'fr');
        await page.focus('#split');
        await page.keyboard.press('ArrowRight');
        await page.click('#language');
        assert.equal(await page.inputValue('#split'),'51');
        assert.equal(await page.getAttribute('html','lang'),'en');
        assert.equal(await page.textContent('h1'),'Archipelago editor');
        assert.match(await page.getAttribute('.actions a:last-child','href'), /README.en.md#installation$/);
        assert.match(await page.getAttribute('.modes a:first-child','href'), /mode=eco&lang=en/);
        await page.goto(url);
        assert.equal(await page.getAttribute('html','lang'),'en');
        for (const width of [1280,1024,760,390,320]) {
            await page.setViewportSize({width,height:800});
            for(const lang of ['fr','en']) {
                await page.click('#language');
                assert.equal(await page.getAttribute('html','lang'),lang);
                assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
                assert.equal(new URL(await page.getAttribute('.button','href')).searchParams.get('lang'),lang);
                if (process.env.CAPTURE) await page.screenshot({path:'build/site-'+width+'-'+lang+'.png'});
            }
        }
        assert.deepEqual(errors,[]);
        console.log('PASS | Pages, language persistence, editor links, comparison and responsive layout');
    } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
