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
    if(!validInputs())return;
    const cfg=settings();
    remember(cfg);
    byId("viewCode").hidden=true;
    selectTab(current,false);
    for(const id of ['home','pin','recall'])byId(id).disabled=true;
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
else if(matchMedia('(pointer:coarse)').matches)quality.value='eco';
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
        const look=navigation.look();
        if(look)return look;
        const message=queue.shift()||waterUploads.shift();
        if(message?.type==='refreshed'){
            worker.postMessage({type:'resume'});
            return null;
        }
        return message||null;
    },
    pinned(...position){
        byId('viewCode').hidden=false;
        byId('setView').value='paysage.SetView('+position.map(v=>v.toFixed(5)).join(', ')+')';
        byId('recall').disabled=false;
        notify('Point de vue enregistré.');
    },
    rendered(n){
        byId('home').disabled=byId('pin').disabled=false;
        byId('loading').hidden=true;
        byId('state').textContent=n+" tuiles";
    },
    idle(){
        busy=false;
        if(firstFrame){firstFrame=false;worker.postMessage({type:'resume'});}
    },
    move(x,y,z){if(busy)return false;busy=true;worker.postMessage({type:'move',position:[x,y,z]});return true;}
};
const compact = matchMedia('(max-width:780px),(max-height:490px)');
const tabs = document.querySelectorAll('[data-tab]');
let current = 'world';
function selectTab(name, open = true) {
    current = name;
    document.body.classList.toggle('editing', compact.matches && open);
    for (const button of tabs) {
        const selected = name === button.dataset.tab;
        byId(button.dataset.tab).hidden = !selected;
        button.setAttribute('aria-pressed', selected && (open || !compact.matches));
        if (selected) byId('tabTitle').textContent = button.textContent;
    }
    byId('scroll').scrollTop = 0;
    byId('generate').hidden = name === 'light';
    byId('notice').textContent = '';
    navigation.stop();
}
for (const tab of tabs) tab.onclick = () => {
    const active = document.body.classList.contains('editing') && current === tab.dataset.tab;
    selectTab(tab.dataset.tab, !active);
};
byId('close').onclick = () => selectTab(current, false);
compact.addEventListener('change', () => selectTab(current, false));
window.addEventListener('keydown', e => {
    if (e.key === 'Escape' && !byId('guide').open && document.body.classList.contains('editing')) {
        selectTab(current, false);
    }
});
byId('help').onclick = () => byId('guide').showModal();
canvas.addEventListener('pointerdown', () => {
    byId('hint').hidden = true;
    if (document.body.classList.contains('editing')) selectTab(current, false);
});
function notify(text, error = false) {
    byId('notice').textContent = text;
    byId('notice').classList.toggle('error', error);
}
const normalize = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
function filter() {
    const term = normalize(byId('search').value.trim());
    let any = false;
    for (const section of byId('groups').children) {
        let found = false;
        for (const label of section.querySelectorAll('label')) {
            label.hidden = !normalize(section.firstChild.textContent+' '+label.textContent+' '+label.title).includes(term);
            if (!label.hidden) found = any = true;
        }
        section.hidden = !found;
        section.open = term ? found : section === byId('groups').firstChild;
    }
    byId('empty').hidden = any;
}
byId('search').oninput = filter;
const variants = [];
let cursor = -1;
function updateHistory() {
    byId('undo').disabled = cursor <= 0;
    byId('redo').disabled = cursor >= variants.length-1;
}
function remember(cfg) {
    if (JSON.stringify(cfg) === JSON.stringify(variants[cursor])) return;
    variants.splice(cursor+1);
    variants.push(cfg);
    if (variants.length > 20) variants.shift();
    cursor = variants.length-1;
    updateHistory();
}
function loadSettings(cfg) {
    byId('seedX').value = cfg.seed[0];
    byId('seedZ').value = cfg.seed[1];
    byId('relief').selectedIndex = cfg.relief;
    byId('scale').selectedIndex = cfg.scale;
    for (const {name,type} of schema) field(name)[type === 'bool' ? 'checked' : 'value'] = cfg.params[name];
}
function restore(index) {
    cursor = index;
    updateHistory();
    loadSettings(variants[index]);
    generate();
}
byId('undo').onclick = () => restore(cursor-1);
byId('redo').onclick = () => restore(cursor+1);
byId('random').onclick = () => {
    for (const id of ['seedX','seedZ']) byId(id).value = Math.floor(Math.random()*99000)+1000;
    notify('Nouvelle graine prête à générer.');
};
function invalid(input, msg) {
    const section = input.closest('details');
    selectTab(section ? 'advanced' : 'world');
    if (section) {
        byId('search').value = '';
        filter();
        section.open = true;
    }
    input.focus();
    notify(msg, true);
    return false;
}
function validInputs() {
    const bad = form.querySelector('input:invalid');
    if (bad) return invalid(bad, bad.validationMessage);
    for (const {name} of schema) {
        if (name.endsWith('Min') && field(name).valueAsNumber > field(name.slice(0,-3)+'Max').valueAsNumber)
            return invalid(field(name), 'Le minimum dépasse le maximum.');
    }
    return true;
}
// Check a candidate off-screen. A malformed import must not partially replace the design.
function checkProfile(c) {
    const valid = (el, v) => {
        if (!Number.isFinite(v)) return false;
        const copy = el.cloneNode();
        copy.value = v;
        return copy.checkValidity();
    };
    if (c?.version !== 162 || !Array.isArray(c.seed) || c.seed.length !== 2 ||
        !c.seed.every(v => valid(byId('seedX'), v)) || !c.params ||
        !Number.isInteger(c.relief) || c.relief < 0 || c.relief > 5 ||
        !Number.isInteger(c.scale) || c.scale < 0 || c.scale > 2) throw Error('Profil v162 attendu.');
    for (const {name,type} of schema) {
        const value = c.params[name];
        if ((type === 'bool' ? typeof value !== 'boolean' : !valid(field(name), value)) ||
            (name.endsWith('Min') && value > c.params[name.slice(0,-3)+'Max']))
            throw Error('Paramètre absent ou invalide · '+name);
    }
}
byId('reset').onclick = () => {
    form.reset();
    filter();
    notify('Réglages par défaut prêts à générer.');
};
form.onsubmit = e => {e.preventDefault(); if (!byId('generate').disabled) generate();};
byId('search').onkeydown = e => { if (e.key === 'Enter') e.preventDefault(); };
byId('save').onclick = () => {
    if (!validInputs()) return;
    const a = document.createElement('a');
    const config = settings();
    a.href = URL.createObjectURL(new Blob([JSON.stringify(config,null,2)], {type:'application/json'}));
    a.download = 'terraforge-'+config.seed.join('-')+'.json';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href),1000);
};
byId('open').onclick = () => byId('file').click();
byId('file').onchange = async e => {
    const file = e.target.files[0];
    if (!file) return;
    e.target.value = '';
    try {
        if (file.size > 1048576) throw Error('Fichier trop volumineux.');
        const c = JSON.parse(await file.text());
        checkProfile(c);
        loadSettings(c);
        selectTab('world');
        notify('Profil importé. Générez pour le visualiser.');
    } catch (error) {
        notify(error instanceof SyntaxError ? 'Fichier JSON illisible.' : error.message, true);
    }
};
for (const button of document.querySelectorAll('[data-minute]')) {
    button.onclick = () => {hour.value = button.dataset.minute; paused = true; changeTime();};
}
byId('setView').onclick = e => e.target.select();
const navigation = bindNavigation(canvas, landscape, byId('home'));
selectTab('world', false);
for (const type of ['home','pin','recall']) {
    byId(type).onclick = () => {
        navigation.stop();
        queue.unshift({type});
        if (type !== 'pin') {
            selectTab(current, false);
            canvas.focus({preventScroll:true});
        }
    };
}
const scene = canvas.closest('main');
if (!scene.requestFullscreen) byId('full').hidden = true;
byId('full').onclick = async () => {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await scene.requestFullscreen();
    canvas.focus({preventScroll:true});
};
document.addEventListener('fullscreenchange', () => {
    const text = document.fullscreenElement ? 'Quitter le plein écran' : 'Plein écran';
    byId('full').title = text;
    byId('full').setAttribute('aria-label', text);
});
(async()=>{
    schema=await (await fetch('schema.json')).json();
    controls();
    byId("save").disabled=byId("open").disabled=false;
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
