// Mouvement et bascules du site vitrine. Aucune dépendance, aucun appel réseau, rien n'est enregistré.
// Règles (docs/adr/0020-site-vitrine.md) : chaque animation joue une fois ; aucun texte n'attend une animation ;
// avec `prefers-reduced-motion`, tout est dans son état final dès le départ.
(() => {
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches || !('IntersectionObserver' in window);
  const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];
  /** Appelle `fn` une fois, quand l'élément entre dans la fenêtre (tout de suite si rien ne doit bouger). */
  const once = (els, fn, margin = '0px 0px -18% 0px') => {
    if (still) { els.forEach(fn); return; }
    const io = new IntersectionObserver((entries) => {
      for (const e of entries) if (e.isIntersecting) { io.unobserve(e.target); fn(e.target); }
    }, { rootMargin: margin });
    els.forEach((el) => io.observe(el));
  };

  // --- Le fil : il avance avec la page, et le point de chaque section s'allume quand on y arrive. ---
  const main = document.querySelector('main');
  const wire = document.querySelector('.wire__on');
  const nodes = $$('.node');
  // Sous 900 px, le fil est une barre sous l'en-tête (style.css) : elle suit la part de la page déjà parcourue.
  const narrow = matchMedia('(max-width: 899px)');
  if (still) nodes.forEach((n) => n.classList.add('on'));
  else {
    let queued = false;
    // Positions mises en cache au chargement, au redimensionnement et à l'ouverture d'une question : zéro lecture de
    // géométrie dans le défilement.
    let mainTop = 0, mainHeight = 1, scrollSpan = 1, nodeOffsets = [];
    const measure = () => {
      const sy = scrollY;
      const r = main.getBoundingClientRect();
      mainTop = r.top + sy;
      mainHeight = Math.max(1, r.height);
      scrollSpan = Math.max(1, document.documentElement.scrollHeight - innerHeight);
      nodeOffsets = nodes.map((n) => n.getBoundingClientRect().top + sy - mainTop);
    };
    const draw = () => {
      queued = false;
      const sy = scrollY;
      const rTop = mainTop - sy;
      // Jusqu'où le fil est arrivé, depuis le haut du contenu. Sur écran étroit, un point s'allume dès qu'il est bien entré.
      const reach = innerHeight * (narrow.matches ? 0.82 : 0.55) - rTop;
      const done = narrow.matches ? sy / scrollSpan : reach / mainHeight;
      wire.style.setProperty('--p', Math.max(0, Math.min(1, done)).toFixed(4));
      for (let i = 0; i < nodes.length; i++) {
        if (!nodes[i].classList.contains('on') && nodeOffsets[i] <= reach) nodes[i].classList.add('on');
      }
    };
    const ask = () => { if (!queued) { queued = true; requestAnimationFrame(draw); } };
    const remeasure = () => { measure(); ask(); };
    addEventListener('scroll', ask, { passive: true });
    addEventListener('resize', remeasure);
    addEventListener('load', remeasure);
    for (const d of $$('details')) d.addEventListener('toggle', remeasure);
    measure();
    draw();
  }

  // --- Téléchargements : le bouton du système du visiteur passe en tête et en bleu. Sans script, les trois restent égaux. ---
  const ua = navigator.userAgentData?.platform || navigator.platform || navigator.userAgent;
  const mine = /Win/i.test(ua) ? 'windows' : /Mac/i.test(ua) ? 'macos' : /Linux/i.test(ua) && !/Android/i.test(navigator.userAgent) ? 'linux' : null;
  const pick = mine && document.querySelector(`[data-os="${mine}"]`);
  if (pick) { pick.setAttribute('data-mine', ''); pick.classList.add('primary'); }

  // --- Ce qui se trace une fois en arrivant : les cercles des deux vues, le schéma final (délais précalculés par build.mjs). ---
  once($$('[data-reveal]'), (el) => el.classList.add('in'));

  // --- Quatre étapes : un bouton par étape, comme la barre de l'application. Rien ne défile tout seul. ---
  const swap = (change) => (!still && document.startViewTransition ? document.startViewTransition(change) : change());
  for (const box of $$('[data-steps]')) {
    const buttons = $$('[data-step]', box), panels = $$('[data-panel]', box);
    const bar = box.querySelector('.steps__bar');
    const show = (i) => {
      buttons.forEach((b) => { b.setAttribute('aria-pressed', String(b.dataset.step === i)); b.toggleAttribute('data-done', Number(b.dataset.step) < Number(i)); });
      panels.forEach((p) => p.toggleAttribute('data-on', p.dataset.panel === i));
      bar?.style.setProperty('--at', i); // sur téléphone, le fil entre les points est bleu jusqu'à cette étape
    };
    buttons.forEach((b) => b.addEventListener('click', () => swap(() => show(b.dataset.step))));
  }

  // --- Deux vues : côte à côte sur grand écran, l'une sous l'autre sur écran étroit. ---
  for (const box of $$('[data-views]')) {
    // Le fil qui relie la même prise d'un dessin à l'autre : du bord d'un cercle au bord de l'autre, à angles droits.
    const path = box.querySelector('.views__link path'), rings = $$('.ring', box);
    const link = () => {
      if (!path || rings.length < 2 || getComputedStyle(path.ownerSVGElement).display === 'none') return;
      const o = box.getBoundingClientRect();
      // Centre et rayon de chaque cercle d'après sa place dans son image : sa taille du moment (il s'anime) ne compte pas.
      const [a, b] = rings.map((r) => { const q = r.parentElement.getBoundingClientRect(); return { x: q.left - o.left + r.parentElement.clientLeft + r.offsetLeft, y: q.top - o.top + r.parentElement.clientTop + r.offsetTop, r: r.offsetWidth / 2, top: q.top - o.top, bottom: q.bottom - o.top }; });
      const n = (v) => Math.round(v * 10) / 10;
      if (b.top >= a.bottom) {
        // L'un sous l'autre : le fil descend du premier cercle, tourne entre les deux images et rejoint le second.
        const y1 = a.y + a.r, y2 = b.y - b.r, mid = (a.bottom + b.top) / 2, c = Math.min(14, Math.abs(b.x - a.x) / 2), s = b.x > a.x ? 1 : -1;
        path.setAttribute('d', `M${n(a.x)} ${n(y1)} V${n(mid - c)} Q${n(a.x)} ${n(mid)} ${n(a.x + s * c)} ${n(mid)} H${n(b.x - s * c)} Q${n(b.x)} ${n(mid)} ${n(b.x)} ${n(mid + c)} V${n(y2)}`);
        return;
      }
      const x1 = a.x + a.r, y1 = a.y, x2 = b.x - b.r, y2 = b.y, mid = (x1 + x2) / 2, c = Math.min(14, Math.abs(y2 - y1) / 2), s = y2 > y1 ? 1 : -1;
      path.setAttribute('d', `M${n(x1)} ${n(y1)} H${n(mid - c)} Q${n(mid)} ${n(y1)} ${n(mid)} ${n(y1 + s * c)} V${n(y2 - s * c)} Q${n(mid)} ${n(y2)} ${n(mid + c)} ${n(y2)} H${n(x2)}`);
    };
    addEventListener('resize', link);
    addEventListener('load', link);
    link();
  }
})();
