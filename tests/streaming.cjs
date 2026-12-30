const {chromium} = require("playwright");
const assert = require("node:assert/strict");
(async()=>{
    const browser=await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
    try {
        const p=await browser.newPage();
        await p.goto((process.env.ATELIER_URL || "http://127.0.0.1:8000/")+"schema.json");
        const result=await p.evaluate(async()=>{
            const schema=await (await fetch("schema.json")).json();
            const worker=new Worker("worker.js");
            return new Promise((resolve,reject)=>{
                const start=performance.now(), visible=new Set();
                let view, ready=0, moved=0, sent=0, plants=0, initial=0, refreshed=0;
                const finish=()=>{
                    if(!moved || !refreshed)return;
                    worker.terminate();
                    resolve({initial,plants,moved,refreshed,visible:visible.size});
                };
                setTimeout(()=>reject(Error("Timed out waiting for the background island")),150000);
                worker.onerror=e=>reject(Error(e.message));
                worker.onmessage=({data:m})=>{
                    if(m.type==="error" || m.type==="warning")return reject(Error(m.message));
                    if(m.type==="tile")visible.add(m.id);
                    if(m.type==="remove")visible.delete(m.id);
                    if(m.type==="view")view=m;
                    if(m.type==="plants")plants++;
                    if(m.type==="complete"){
                        if(!ready){
                            worker.postMessage({type:'resume'});
                            ready=performance.now()-start;
                            initial=plants;
                            plants=0;
                            setTimeout(()=>{
                                sent=performance.now();
                                worker.postMessage({type:"move",position:[view.x+25,view.y,view.z]});
                            },700);
                        }else {moved=performance.now()-sent; finish();}
                    }
                    if(m.type==="refreshed"){refreshed=performance.now()-start-ready;finish();}
                };
                worker.postMessage({type:"generate",seed:[12345,67890],scale:2,relief:2,values:schema.map(p=>p.value)});
            });
        });
        console.log(result);
        assert(result.plants < result.initial && result.visible>0);
    }finally{await browser.close();}
})().catch(err=>{console.error(err); process.exitCode=1;});
