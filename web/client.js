const byId = id => document.getElementById(id);
let schema, worker, busy = true, count = 0;
// Render input first. Distant water can wait for spare upload time.
const queue = [], waterUploads = [];
let firstFrame = true, pendingTime = null, pendingQuality = null;
const form = byId("form"), canvas=byId('canvas');
const field = name => byId("p-"+name);
const groups = ["Archipel","Répartition des îles","Petites îles","Îles moyennes","Grandes îles","Îles géantes","Aspect","Bruit fractal","Bruit des montagnes","Affichage"];
const labels = {
  gridSize:"Taille de grille",oceanRatio:"Océan",sandbankRatio:"Bancs de sable",islandSeparation:"Séparation",islandDensity:"Densité",
  smallIslandRatio:"Petites îles",mediumIslandRatio:"Îles moyennes",largeIslandRatio:"Grandes îles",megaIslandRatio:"Îles géantes",
  radius:"Rayon",stepHeight:"Hauteur des paliers",beachScale:"Largeur de plage",heightGain:"Gain de hauteur",bandContrast:"Contraste",
  shoreBlend:"Transition du rivage",noiseAmp:"Amplitude du bruit",mountainAmp:"Hauteur des sommets",mountainCount:"Nombre de sommets",
  mountainSigma:"Largeur des sommets",mountainDeform:"Déformation",vegetationHeight:"Altitude de végétation"
};
function fail(error){
    byId('loading').hidden=false;
    byId('step').textContent="Génération interrompue";
    byId('detail').textContent=String(error);
    byId('loading').querySelector('.spinner').hidden=true;
    console.error(error);
}
function controls(){
    const sections = new Map();
    for(const {group,name,type,value} of schema){
        if(!sections.has(group)){
            const section=document.createElement('details'), title=document.createElement('summary');
            title.textContent=groups[sections.size]||group;
            section.append(title); section.open=!sections.size;
            sections.set(group,section);byId('groups').append(section);
        }
        const label=document.createElement('label'), el=document.createElement('input');
        const key=name.split('_').pop().replace(/Min$|Max$/,'');
        label.textContent=(labels[key]||key.replace(/([A-Z])/g,' $1'))+(/Min$/.test(name)?" min":/Max$/.test(name)?" max":"");
        label.title=name; el.id="p-"+name;
        if(type==='bool'){el.type='checkbox';el.defaultChecked=value;}
        else {
            el.type='number';el.defaultValue=value;el.step=type==='int'?1:'any';el.required=true;
            el.min=0;el.max=10000;
            if(/Ratio$/.test(name))el.max=1;
            if(/Octaves$/.test(name)){el.min=1; el.max=16;}
            if(name==='gridSize'){el.min=2;el.max=1000;}
            if(name==='islandDensity'){el.min=.05;el.max=1;}
            if(name==='islandSeparation'){el.min=1;el.max=10;}
            if(/radius|Sigma|Scale|stepHeight/.test(name))el.min=0.0001;
        }
        label.append(el);sections.get(group).append(label);
    }
}
function settings(){
    const params = {};
    for(const {name,type} of schema) params[name]=type==='bool'?field(name).checked:field(name).valueAsNumber;
    return {version:162,seed:[byId('seedX').valueAsNumber,byId('seedZ').valueAsNumber],
        relief:byId('relief').selectedIndex,scale:byId('scale').selectedIndex,params};
}
function generate(){
    if(!form.reportValidity())return;
    const cfg=settings();
    for(const name in cfg.params){
        if(name.endsWith("Min") && cfg.params[name]>cfg.params[name.slice(0,-3)+"Max"]){
            field(name).closest('details').open=true; field(name).focus();
            return fail("Minimum supérieur au maximum pour "+name);
        }
    }
    worker?.terminate(); queue.length=0; waterUploads.length=0;
    firstFrame=true; busy=true; count=0;
    byId('loading').hidden=false;byId('loading').querySelector('.spinner').hidden=false;
    byId('detail').textContent="Calcul local dans ce navigateur";
    queue.push({type:'clear'});
    pendingQuality={type:'quality',mode:quality.selectedIndex};
    changeTime();
    worker = new Worker("worker.js");
    worker.onerror=e=>fail(e.message);
    worker.onmessage=({data:m})=>{
        if(m.type==='error')return fail(m.message);
        if(m.type==='warning'){console.warn(m.message);return;}
        if(!firstFrame && (m.type==='water'||m.type==='refreshed')){
            waterUploads.push(m);return;
        }
        if(m.type==='status'){byId('step').textContent=m.message;return;}
        if(m.type==="ready")byId("step").textContent="Eau et végétation";
        if(m.type==='tile')byId('detail').textContent=(++count)+" tuiles générées";
        queue.push(m);
    };
    worker.postMessage({type:'generate',economy:quality.value==='eco',...cfg,values:schema.map(p=>cfg.params[p.name]),blend:cfg.params.beachGrassBlend});
}
const hour=byId('hour'), pause=byId('pause');
let paused=false;
function displayTime(minute){
    hour.value=minute;
    byId('clock').value=[Math.floor(minute/60), minute%60].map(n=>String(n).padStart(2,'0')).join(':');
}
function changeTime(){
    const minute=hour.valueAsNumber;
    displayTime(minute);
    pause.textContent=paused?'Reprendre':'Pause';
    pause.setAttribute('aria-pressed',String(paused));
    pendingTime={type:'time',minute,paused};
}
hour.oninput=()=>{paused=true;changeTime();};
pause.onclick=()=>{paused=!paused;changeTime();};
const quality=byId('quality');
const mode=new URLSearchParams(location.search).get('mode');
if(['godot','fluide','eco'].includes(mode))quality.value=mode;
quality.onchange=()=>{
    pendingQuality={type:'quality',mode:quality.selectedIndex};
    worker?.postMessage({type:'power',economy:quality.value==='eco'});
};
window.landscape={
    buttons:0,
    frameRate(fps){byId('fps').textContent=fps+' i/s';},
    showTime(minute){if(!pendingTime)displayTime(minute);},
    connected(){byId('generate').disabled=false;generate();},
    next(){
        if(pendingTime){const m=pendingTime;pendingTime=null;return m;}
        if(pendingQuality){const m=pendingQuality;pendingQuality=null;return m;}
        const message=queue.shift()||waterUploads.shift();
        if(message?.type==='refreshed'){
            worker.postMessage({type:'resume'});
            return null;
        }
        return message||null;
    },
    rendered(n){
        byId('loading').hidden=true;
        byId('state').textContent="Rust / WASM  ·  "+n+" tuiles";
    },
    idle(){
        busy=false;
        if(firstFrame){firstFrame=false;worker.postMessage({type:'resume'});}
    },
    move(x,y,z){if(busy)return false;busy=true;worker.postMessage({type:'move',position:[x,y,z]});return true;}
};
byId('reset').onclick=()=>{form.reset();paused=false;changeTime();};
form.onsubmit=e=>{e.preventDefault();generate();};
byId('save').onclick=()=>{
    const a=document.createElement('a');
    a.href=URL.createObjectURL(new Blob([JSON.stringify(settings(),null,2)],{type:'application/json'}));
    a.download='terraforge-v162.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
};
byId('open').onclick=()=>byId('file').click();
byId('file').onchange=async e=>{
    try {
        const c=JSON.parse(await e.target.files[0].text());
        if(c.version!==162 || !Array.isArray(c.seed) || !c.params)throw Error('Profil v162 attendu');
        [byId('seedX').value,byId('seedZ').value]=c.seed;
        byId('relief').selectedIndex=c.relief; byId('scale').selectedIndex=c.scale;
        for(const {name,type} of schema)field(name)[type==='bool'?'checked':'value']=c.params[name];
        form.reportValidity();
    }catch(error){fail(error);}
};
const scene=canvas.closest('main');
if(!scene.requestFullscreen)byId('full').hidden=true;
byId('full').onclick=async()=>{
    if(document.fullscreenElement)await document.exitFullscreen();
    else await scene.requestFullscreen();
};
document.addEventListener('fullscreenchange',()=>byId('full').textContent=document.fullscreenElement?'Quitter':'Plein écran');
for(const button of document.querySelectorAll('[data-drive]')){
    const bit=Number(button.dataset.drive);
    button.onpointerdown=e=>{
        e.preventDefault();
        button.setPointerCapture(e.pointerId);
        landscape.buttons|=bit;
    };
    button.onlostpointercapture=button.onpointercancel=button.onpointerup=()=>landscape.buttons&=~bit;
    button.oncontextmenu=e=>e.preventDefault();
}
window.addEventListener('blur',()=>landscape.buttons=0);
(async()=>{
    schema=await (await fetch('schema.json')).json();
    controls();
    const engine=new Engine({canvas,executable:'world',canvasResizePolicy:0,focusCanvasOnStart:false});
    new ResizeObserver(()=>{
        canvas.width=canvas.clientWidth;canvas.height=canvas.clientHeight;
    }).observe(canvas);
    const options={printErr:line=>console.error(line)};
    if(document.body.dataset.pack){
        const pack=async()=>{
            const response=await fetch(document.body.dataset.pack);
            if(!response.ok)throw Error('Ressources inaccessibles ('+response.status+')');
            const total=Number(response.headers.get('content-length'));
            let size=0;
            const progress=new TransformStream({transform(chunk,controller){
                size+=chunk.byteLength;
                byId('detail').textContent=total ? "Textures et modèles · "+Math.round(size*100/total)+" %" : Math.round(size/1048576)+" Mio reçus";
                controller.enqueue(chunk);
            }});
            const data=response.body.pipeThrough(progress).pipeThrough(new DecompressionStream('gzip'));
            await engine.preloadFile(await new Response(data).arrayBuffer(),'world.pck');
        };
        await Promise.all([engine.init('world'),pack()]);
        await engine.start({...options,args:['--main-pack','world.pck']});
    }else{
        await engine.startGame(options);
    }
})().catch(fail);
