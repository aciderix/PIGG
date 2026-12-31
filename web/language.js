// Shared by the landing page and the standalone editor. Change text nodes in
// place so switching languages never recreates inputs, the canvas or workers.
const language = (() => {
    const key = 'archipelago-editor.language';
    const button = document.getElementById('language');
    const supported = value => value === 'en' || value === 'fr';
    const requested = new URL(location.href).searchParams.get('lang');
    let saved;
    try { saved = localStorage.getItem(key); } catch { /* Storage is optional. */ }
    let current = supported(requested) ? requested : supported(saved) ? saved :
        navigator.language.toLowerCase().startsWith('fr') ? 'fr' : 'en';

    const attrs = ['title', 'aria-label', 'placeholder', 'alt', 'content', 'href'];
    const translated = document.querySelectorAll(attrs.map(a => '[data-en-'+a+']').join(','));
    for (const element of translated) {
        for (const name of attrs) {
            if (element.hasAttribute('data-en-'+name))
                element.setAttribute('data-fr-'+name, element.getAttribute(name));
        }
    }
    function render(element) {
        // Buttons with icons and labels with inputs each have one direct text node.
        const node = [...element.childNodes].find(n => n.nodeType === Node.TEXT_NODE);
        if (element.dataset.fr === undefined) element.dataset.fr = node?.data.trim() || '';
        const value = element.dataset[current];
        if (node) node.data = value;
        else element.append(document.createTextNode(value));
    }
    function text(element, fr, en) {
        element.dataset.fr = fr;
        element.dataset.en = en;
        render(element);
    }
    function apply() {
        document.documentElement.lang = current;
        document.querySelectorAll('[data-en]').forEach(render);
        for (const element of translated) {
            for (const attr of attrs) {
                const value = element.getAttribute('data-'+current+'-'+attr);
                if (value !== null) element.setAttribute(attr, value);
            }
        }
        for (const link of document.querySelectorAll('[data-lang-link]')) {
            const url = new URL(link.href);
            url.searchParams.set('lang',current);
            link.href = url.href;
        }
        button.textContent = current === 'fr' ? 'EN' : 'FR';
        button.title = current === 'fr' ? 'Switch to English' : 'Passer en français';
        button.setAttribute('aria-label',button.title);
        button.lang = current === 'fr' ? 'en' : 'fr';
    }
    function save() {
        try { localStorage.setItem(key,current); } catch { /* Links carry the choice too. */ }
    }
    button.addEventListener('click', () => {
        current = current === 'fr' ? 'en' : 'fr';
        save();
        const url = new URL(location.href);
        url.searchParams.set('lang',current);
        history.replaceState(history.state,'',url);
        apply();
        document.dispatchEvent(new Event('editorlanguagechange'));
    });
    if (supported(requested)) save();
    apply();
    return {text, get current() {return current;}};
})();
