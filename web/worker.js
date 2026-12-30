// Own the same terraforge-core for the lifetime of a single world. This worker has
// no server connection. Restarting it releases the v162 process-wide caches.
let core, view, scale, config, moduleCode, previous = new Map(), tiles = new Map(), depthCenter;
const report = message => postMessage({type:'status', message});
const read = () => core.memory.buffer.slice(core.data(),core.data()+core.len());
const point = (value,step) => Math.round(value/step)*step;
const clamp = (x,lo,hi) => Math.min(hi, Math.max(x,lo));
const distance = (x,z,s) => Math.hypot(Math.max(0,Math.abs(view[0]-x)-s/2),Math.max(0,Math.abs(view[2]-z)-s/2));

function sea() {
    const cell = [1,1,5.4][scale];
    const x = point(view[0],cell*16), z = point(view[2],cell*16);
    if (depthCenter && Math.hypot(x-depthCenter[0],z-depthCenter[1]) < cell*64) return;
    depthCenter = [x,z];
    core.depths(x-256*cell,z-256*cell,cell);
    const data = read();
    postMessage({type:'depths',x,z,cell,data},[data]);
}

// Same distance, grid, flat-node factor and geomorph thresholds as TerrainQuadtree.cs.
function visit(x,z,size,morph,visible,used) {
    const id = [x,z,size].join('/');
    used.add(id);
    let node = tiles.get(id);
    if (!node) {
        core.terrain(x,z,size);
        const data = read();
        const bounds = data.byteLength ? new Float32Array(data,0,2) : null;
        core.missing();
        const keys = new Int32Array(read()), missing = [];
        for(let i=0;i<keys.length;i+=2) missing.push(keys[i]+'/'+keys[i+1]);
        node = {bounds: bounds && [...bounds],data,missing};
        tiles.set(id,node);
    }
    if (!node.bounds) return;
    const [lo,hi] = node.bounds;
    const factor = size < 512 ? 2 : 2*(0.65+0.35*clamp(((hi-lo)/size-0.02)/0.15,0,1));
    const dy = Math.max(0,lo-view[1],view[1]-hi);
    if (size > (scale ? 64 : 32) && Math.hypot(distance(x,z,size),dy) < factor*size) {
        for(const a of [-1,1]) for(const b of [-1,1])
            visit(x+a*size/4,z+b*size/4,size/2,factor*size,visible,used);
    } else {
        visible.set(id,{x,z,size,morph});
        if (!previous.has(id)) {
            if (!node.data) { core.terrain(x,z,size); node.data = read(); }
            const data = node.data;
            postMessage({type:'tile',id,x,z,size,morph,data},[data]);
        }
    }
    node.data = null;
}
function terrain() {
    const root = [1024,2048,32768][scale];
    const range = Math.min([1500,3000,50000][scale],1.5*root);
    const visible = new Map(), used = new Set(), roots = [];
    for(let i = -3; i<=3; i++) for(let j = -3; j<=3; j++) {
        const x = (Math.floor(view[0]/root)+i+0.5)*root;
        const z = (Math.floor(view[2]/root)+j+0.5)*root;
        if(distance(x,z,root)<=range) roots.push([x,z]);
    }
    roots.sort((a,b)=>distance(...a,0)-distance(...b,0));
    for (const [x,z] of roots) visit(x,z,root,1e9,visible,used);
    for(const id of previous.keys()) if(!visible.has(id)) postMessage({type:'remove',id});
    for(const id of tiles.keys()) if(!used.has(id)) tiles.delete(id);
    previous = visible;
    postMessage({type:'ready',count:visible.size});
}
function water(gx,gz) {
    core.water(gx,gz);
    const bytes=read(), dv=new DataView(bytes);
    for(let i=0;i<bytes.byteLength;) {
        const x=dv.getFloat64(i,true), z=dv.getFloat64(i+8,true);
        const kind=dv.getUint32(i+16,true), n=dv.getUint32(i+20,true);
        const data=bytes.slice(i+24,i+24+n);
        postMessage({type:'water',x,z,kind,data},[data]);
        i+=24+n;
    }
}
async function generate(msg) {
    report("Chargement de terraforge-core");
    config = msg;
    moduleCode = await WebAssembly.compile(await (await fetch('terraforge.wasm')).arrayBuffer());
    core = (await WebAssembly.instantiate(moduleCode,{env:{now:()=>performance.now()}})).exports;
    scale = msg.scale;
    msg.values.forEach((value,i)=>core.set_param(i,Number(value)));
    report("Calcul du relief");
    if (!core.start(...msg.seed,msg.relief,scale)) throw Error("Aucune île de départ avec ces paramètres.");
    const start = new Float64Array(read()), [gx,gz]=start.slice(3);
    await initializePlants();
    view = [...start.slice(0,3)];
    report("Simulation des rivières et des lacs");
    core.hydro(gx,gz);
    rivers.add(gx+'/'+gz);
    updateHydrology();
    postMessage({type:'view',x:view[0],y:view[1],z:view[2],scale,blend:msg.blend});
    sea();
    report("Maillages du terrain");
    terrain();
    if (scale===2) water(gx,gz);
    vegetation();
    postMessage({type:'complete'});
}
onmessage = async ({data:m}) => {
    try {
        if (m.type==='generate') await generate(m);
        if (m.type==='catchment') await computeCatchment(m);
        if (m.type==='rivers') return nextRiver();
        if (m.type==='resume') { awaitingRender=false; scheduleRivers(); }
        if (m.type==='power') { config.economy=m.economy; scheduleRivers(); }
        if (m.type==='move') {
            view=m.position;
            if(typeof Worker==='undefined')updateHydrology();
            sea(); terrain(); vegetation();
            postMessage({type:'complete'});
            scheduleRivers();
        }
    } catch (e) { postMessage({type:'error',message:String(e)}); }
};

let catalog, patches = new Map(), visiblePlants = new Map();
async function initializePlants() {
    catalog=await (await fetch('plants.json')).json();
    const files=[['options.bin',0],['species.bin',8]];
    if (catalog.wild) files.push(['megapack.bin',-1],['kit.bin',9]);
    for(const [name,id] of files) {
        const bytes=new Uint8Array(await (await fetch(name)).arrayBuffer());
        const ptr=core.reserve_input(bytes.length);
        new Uint8Array(core.memory.buffer,ptr,bytes.length).set(bytes);
        if((id===-1?core.mount():core.settings(id))!==0) throw Error("Configuration v162 incompatible");
    }
}
function vegetation() {
    const [wx,wy,wz] = view;
    const dy = Math.max(0,wy-Math.max(0,core.height(wx,wz)));
    const next = new Map(), shown = new Map();
    for(const {id,size,range,spacing} of catalog.layers) {
        if(dy>range) continue;
        const reach=Math.sqrt(range*range-dy*dy)+size*(id===0?1.3:0.9);
        for(let i=Math.floor((wx-reach)/size);i<=Math.floor((wx+reach)/size);i++){
            for(let j=Math.floor((wz-reach)/size);j<=Math.floor((wz+reach)/size);j++){
                const x=i*size,z=j*size;
                if(Math.hypot(x+size/2-wx,z+size/2-wz)>reach)continue;
                const key=id+'/'+i+'/'+j;
                let data=patches.get(key);
                if(!data) {
                    core.plants(id,x,z,size,spacing);
                    data=read();
                }
                next.set(key,data);
                const dv=new DataView(data);
                let offset=0;
                while(offset<data.byteLength){
                    const s=dv.getInt32(offset,true), v=dv.getInt32(offset+4,true), n=dv.getInt32(offset+8,true);
                    const inst=new Float32Array(data,offset+12,n);
                    offset+=12+4*n;
                    const variants=catalog.variants[s+'_'+v];
                    if(!variants)continue;
                    for(const variant of variants){
                        const {file,fade,shadow}=variant;
                        const lo=Math.max(0,fade[0]-4),hi=fade[3]+(variants.length>1?4:0);
                        // Placement data is immutable until a patch is invalidated.
                        // Test exact LOD membership before allocating any transforms.
                        const tag=key+'/'+file, old=visiblePlants.get(tag);
                        const selected=new Uint32Array(n/7);
                        let count=0, same=old?.source===data;
                        for(let k=0;k<n;k+=7){
                            const dx=inst[k]+x-wx,dy=inst[k+1]-wy,dz=inst[k+2]-z+wz;
                            const d=dx*dx+dy*dy+dz*dz;
                            if(d<lo*lo||d>=hi*hi)continue;
                            if(same && old.indices[count]!==k)same=false;
                            selected[count++]=k;
                        }
                        if(!count)continue;
                        if(same && old.indices.length===count){
                            shown.set(tag,old);
                            continue;
                        }
                        shown.set(tag,{source:data,indices:selected.slice(0,count)});
                        const buffer=new Float32Array(count*16);
                        let length=0;
                        for(let q=0;q<count;q++){
                            const k=selected[q];
                            const sc=inst[k+4],c=Math.cos(inst[k+3])*sc,sn=Math.sin(inst[k+3])*sc;
                            buffer.set([c,0,sn,inst[k],0,sc,0,inst[k+1],-sn,0,c,inst[k+2],inst[k+5],inst[k+6],0,0],length);
                            if (variant.tilt||variant.stretch||variant.roll||variant.spin)
                                propBasis(inst,k,variant,buffer,length);
                            length+=16;
                        }
                        const payload=buffer.buffer;
                        postMessage({type:'plants',id:tag,x,z,file,shadow,data:payload},[payload]);
                    }
                }
            }
        }
    }
    for(const tag of visiblePlants.keys())if(!shown.has(tag))postMessage({type:'remove',id:tag});
    patches=next; visiblePlants=shown;
    nature(wx,wz,dy);
}

// Simulate every island as it enters the game's 6 km hydrology priority area.
const rivers = new Set();
let backgroundJob, erosion, awaitingRender=true;
function scheduleRivers(){
    // Prioritize movement. A nested worker computes a single island with the
    // same compiled module. Its memory is released as soon as the cache arrives.
    if(awaitingRender || !view || scale!==2 || erosion || typeof Worker==='undefined')return;
    clearTimeout(backgroundJob);
    backgroundJob=setTimeout(()=>onmessage({data:{type:'rivers'}}),350);
}
async function computeCatchment({moduleCode,config,x,z}){
    core=(await WebAssembly.instantiate(moduleCode,{env:{now:()=>performance.now()}})).exports;
    config.values.forEach((v,i)=>core.set_param(i,Number(v)));
    if(!core.start(...config.seed,config.relief,config.scale))throw Error("Île introuvable");
    const options=new Uint8Array(await (await fetch("options.bin")).arrayBuffer());
    const ptr=core.reserve_input(options.length);
    new Uint8Array(core.memory.buffer,ptr,options.length).set(options);
    if(core.settings(0)!==0) throw Error("Configuration des rivières incompatible");
    core.catchment(x,z);
    const data=read();
    postMessage({type:'catchment',data},[data]);
}
function nextRiver(){
    if(erosion || !core.next_island(view[0],view[2],config.economy?6000:Infinity))return false;
    const [x,z]=new Int32Array(read());
    erosion=new Worker('worker.js');
    erosion.onerror=event=>{
        erosion.terminate(); erosion=null;
        postMessage({type:'warning',message:event.message || 'Calcul hydrologique indisponible'});
    };
    erosion.onmessage=({data:m})=>{
        erosion.terminate(); erosion=null;
        if(m.type==='error')return postMessage({...m,type:'warning'});
        try{
            const ptr=core.reserve_input(m.data.byteLength);
            new Uint8Array(core.memory.buffer,ptr,m.data.byteLength).set(new Uint8Array(m.data));
            const fitted=core.fit_rivers(x,z);
            if(fitted<0) throw Error("Cache des rivières incompatible");
            if(fitted){
                awaitingRender=true;
                refreshIsland(x,z);
            }else scheduleRivers();
        }catch(e){postMessage({type:'warning',message:String(e)});}
    };
    erosion.postMessage({type:'catchment',moduleCode,config,x,z});
    return true;
}
function refreshIsland(x,z){
    const key=x+'/'+z;
    rivers.add(key);
    for(const [id,tile] of tiles){
        if(!tile.missing.includes(key))continue;
        tiles.delete(id);
        if(previous.delete(id))postMessage({type:'remove',id});
    }
    terrain();
    water(x,z);
    // Refresh local instances only if the new river can affect the viewer.
    core.nearby(view[0],view[2],6000);
    const near=new Int32Array(read());
    for(let i=0;i<near.length;i+=2){
        if(near[i]!==x || near[i+1]!==z)continue;
        depthCenter=null; sea();
        patches.clear();
        for(const id of squares.keys())postMessage({type:'remove',id});
        squares.clear(); vegetation();
        break;
    }
    postMessage({type:'refreshed',count:previous.size});
}
function updateHydrology() {
    if (scale!==2) return;
    core.nearby(view[0],view[2],6000);
    const cells = new Int32Array(read());
    const additions=[];
    for (let i=0;i<cells.length;i+=2){
        const x=cells[i],z=cells[i+1],id=x+'/'+z;
        if(rivers.has(id)) continue;
        rivers.add(id);
        core.hydro(x,z);
        additions.push([x,z]);
    }
    if (!additions.length) return;
    // Previously dry terrain and vegetation need to follow the carved banks.
    for(const id of previous.keys())postMessage({type:'remove',id});
    previous.clear();tiles.clear();patches.clear();depthCenter=null;
    for(const key of squares.keys())postMessage({type:'remove',id:key});
    squares.clear();
    for(const [x,z] of additions)water(x,z);
}

// WorldManager.RichNature. The merged surfaces and the position of each
// individual plant come from EngineWork.Wild and WildMesh in terraforge-core.
let squares = new Map();
function nature(wx,wz,altitude) {
    if (!catalog.wild) return;
    const k=catalog.rangeScale, next=new Map();
    const cx=Math.floor(wx/64),cz=Math.floor(wz/64);
    if(altitude<=450) for(let j=cz-9;j<=cz+9;j++)for(let i=cx-9;i<=cx+9;i++){
        const x=i*64,z=j*64,d=Math.hypot(x+32-wx,z+32-wz);
        if(d>496) continue;
        let mask=256;
        if(d<105+58)mask|=128;
        if(d<34+58)mask|=64;
        if(altitude<=120 && d<92*k+68){
            mask|=32;
            if(d<38*k+68)mask|=16;
            for(let q=0;q<4;q++){
                const dx=x+(q%2?48:16)-wx,dz=z+(q>=2?16:48)-wz;
                if(Math.hypot(dx,dz)<13*k+45)mask|=1<<q;
            }
        }
        const id='nature/'+i+'/'+j;
        next.set(id,mask);
        if(squares.get(id)===mask)continue;
        if(squares.has(id))postMessage({type:'remove',id});
        core.wild(i,j,mask);
        if(core.len()){
            const data=read();
            postMessage({type:'nature',id,x,z:z+64,mask,k,data},[data]);
        }
    }
    for(const id of squares.keys())if(!next.has(id))postMessage({type:'remove',id});
    squares=next;
}

// WorldManager.Vegetation keeps each prop's basis stable across LOD changes.
// Hash the same two binary32 positions and keep the original multiplication order.
const bits = new Float32Array(2), words = new Uint32Array(bits.buffer);
function propBasis(a,k,{tilt,roll,spin,stretch},out,p) {
    bits[0]=a[k]; bits[1]=a[k+2];
    let h=Math.imul(words[0],0x9E3779B1)^Math.imul(words[1],0x85EBCA77);
    h=Math.imul(h^(h>>>15),0x2C1B3C6D); h=Math.imul(h^(h>>>12),0x297A2D39); h^=h>>>15;
    const random=i=>{
        let v=h^Math.imul(i,0x9E3779B9);
        v=Math.imul(v^(v>>>16),0x7feb352d); v=Math.imul(v^(v>>>15),0x846ca68b);
        return ((v^(v>>>16)) & 0xFFFFFF)/16777216;
    };
    let basis=[1,0,0,0,1,0,0,0,1];
    const rotate=(x,y,z,angle)=>{
        const c=Math.cos(angle),s=Math.sin(angle),u=1-c;
        const r=[c+x*x*u,x*y*u-z*s,x*z*u+y*s,y*x*u+z*s,c+y*y*u,y*z*u-x*s,z*x*u-y*s,z*y*u+x*s,c+z*z*u];
        basis=basis.map((_,j)=>{
            const i=j-j%3, l=j%3;
            return basis[i]*r[l]+basis[i+1]*r[l+3]+basis[i+2]*r[l+6];
        });
    };
    const x=a[k+5]*tilt,z=a[k+6]*tilt,length=Math.hypot(x,z);
    if(length>1e-5)rotate(z/length,0,-x/length,Math.atan(length));
    if(roll){
        const angle=random(4)*2*Math.PI;
        rotate(Math.cos(angle),0,Math.sin(angle),roll*(2*random(5)-1));
    }
    rotate(0,1,0,a[k+3]);
    if(spin)rotate(1,0,0,spin*(2*random(6)-1));
    for(let i=0;i<3;i++){
        const scale=a[k+4]*(1+stretch*(i===1?0.8:1)*(2*random(i+1)-1));
        for(let j=0;j<3;j++)out[p+4*j+i]=basis[3*j+i]*scale;
    }
}
