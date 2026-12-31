// One owner for movement. Browser keys and pointer IDs are released independently.
// Godot's ui_* actions also listen to gamepads and must not steer the web camera.
function bindNavigation(canvas, bridge, home) {
    const keys = new Map(), touches = new Map();
    const codes = {ArrowLeft:1, KeyA:1, ArrowRight:2, KeyD:2, ArrowUp:4, KeyW:4,
        ArrowDown:8, KeyS:8, Space:16, KeyC:32, ShiftLeft:64, ShiftRight:64};
    let drag = null, dx = 0, dy = 0;
    function update() {
        let mask = 0;
        for (const bit of keys.values()) mask |= bit;
        for (const bit of touches.values()) mask |= bit;
        bridge.buttons = mask;
    }
    function stop() {
        keys.clear();
        touches.clear();
        drag = null;
        dx = dy = 0;
        update();
    }
    const ready = () => !home.disabled && !document.body.classList.contains('editing');
    window.addEventListener('keydown', e => {
        if (e.code === 'Escape') { stop(); return; }
        if (!ready() || document.activeElement !== canvas || e.altKey || e.ctrlKey || e.metaKey) return;
        const bit = codes[e.code];
        if (!bit) return;
        e.preventDefault();
        if (e.repeat) return;
        keys.set(e.code, bit);
        update();
    }, true);
    window.addEventListener('keyup', e => {
        if (keys.delete(e.code)) update();
    }, true);
    window.addEventListener('blur', stop);
    window.addEventListener('pagehide', stop);
    document.addEventListener('visibilitychange', stop);
    document.addEventListener('fullscreenchange', stop);
    document.addEventListener('focusin', e => { if (e.target !== canvas) stop(); });
    window.addEventListener('pointerdown', e => {
        const pad = e.target.closest('[data-drive]');
        if (!ready() || (!pad && e.target !== canvas)) { stop(); return; }
        if (e.button !== 0 && e.button !== 2) return;
        const target = pad || canvas;
        e.preventDefault();
        canvas.focus({preventScroll:true});
        target.setPointerCapture(e.pointerId);
        if (pad) {
            touches.set(e.pointerId, Number(pad.dataset.drive));
            update();
        } else if (!drag) {
            drag = {id:e.pointerId, x:e.clientX, y:e.clientY, mask:e.button === 2 ? 2 : 1};
        }
    }, true);
    window.addEventListener('pointermove', e => {
        if (drag?.id !== e.pointerId) return;
        if (!(e.buttons & drag.mask)) { drag = null; return; }
        dx += e.clientX - drag.x;
        dy += e.clientY - drag.y;
        drag.x = e.clientX;
        drag.y = e.clientY;
    }, true);
    function release(e) {
        if (drag?.id === e.pointerId) drag = null;
        if (touches.delete(e.pointerId)) update();
    }
    for (const name of ['pointerup','lostpointercapture','pointercancel']) {
        window.addEventListener(name, release, true);
    }
    for (const el of [canvas, ...document.querySelectorAll('[data-drive]')]) {
        el.oncontextmenu = e => e.preventDefault();
    }
    return {
        stop,
        look() {
            if (!dx && !dy) return null;
            const change = {type:'look', dx, dy};
            dx = dy = 0;
            return change;
        }
    };
}
