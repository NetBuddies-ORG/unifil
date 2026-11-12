// Gabarit de la page : aucun texte ici, tout vient de content/<langue>.json par `t` (une clé) ou `x` (un texte d'une liste).
// Le fil (`.wire`, `.node`) et les repères sont un décor, masqué aux lecteurs d'écran : la page se lit sans eux.

/** Le contact d'un disjoncteur, comme sur le schéma : le motif du logo, repris en tête de chaque départ. */
const contact = `<svg class="contact" viewBox="0 0 24 40" aria-hidden="true" focusable="false"><path d="M16 0V8M16 34V40M16 34L6 10"/><circle cx="6" cy="10" r="2.6"/></svg>`;

export function page({ t, x, c, site, img, schema, symbol, logo, links }) {
  const node = (n) => `<span class="node" aria-hidden="true"><i>${n}</i></span>`;
  const todo = links.appReady ? '' : ' data-todo="appUrl"';
  const tryButton = (label, cls = 'primary') => `<a class="button ${cls}" href="${links.app}"${todo}>${label}</a>`;
  const notifyButton = (label, cls = '') => `<a class="button ${cls}" href="${links.notify}">${label}</a>`;
  const steps = c.steps.items, offers = c.offers.items;

  return `<!doctype html>
<html lang="${site.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<title>${t('meta.title', { plain: true })}</title>
<meta name="description" content="${t('meta.description', { plain: true })}">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="assets/icon.svg" type="image/svg+xml">
<link rel="preload" href="assets/inter.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="style.css">
<script src="boot.js"></script>
<script src="site.js" defer></script>
</head>
<body>
<a class="skip" href="#contenu">${t('nav.skip')}</a>

<header class="top">
  <div class="top__in">
    <a class="brand" href="#" aria-label="${t('nav.logoAlt', { plain: true })}">${logo}<span>${x('{name}')}</span></a>
    <nav aria-label="${t('nav.label', { plain: true })}">
      <a href="#etapes">${t('nav.how')}</a>
      <a href="#offres">${t('nav.offers')}</a>
      <a href="#questions">${t('nav.faq')}</a>
    </nav>
    <a class="button primary small" href="${links.app}"${todo} aria-label="${t('nav.try', { plain: true })}"><span class="wide">${t('nav.try')}</span><span class="narrow">${t('nav.tryShort')}</span></a>
  </div>
</header>

<main id="contenu">
  <div class="wire" aria-hidden="true"><span class="wire__on"></span></div>

  <section class="hero" data-section>
    ${node(1)}
    <p class="eyebrow">${t('hero.eyebrow')}</p>
    <h1>${c.hero.title.map((line) => `<span>${x(line)}</span>`).join(' ')}</h1>
    <p class="lead">${t('hero.subtitle')}</p>
    <div class="actions">
      <div class="action">
        ${tryButton(t('hero.primary'), 'primary large')}
        <p class="note">${t('hero.primaryNote')}</p>
      </div>
      <div class="action">
        ${notifyButton(t('hero.secondary'), 'large')}
        <p class="note note--wide">${t('hero.secondaryNote')}</p>
      </div>
    </div>
    <p class="phone-note">${t('hero.phoneNote')}</p>
    <figure class="shot shot--hero" data-reveal>
      <figcaption>${t('hero.frame')}</figcaption>
      ${img('installation', t('hero.alt', { plain: true }), { eager: true, phone: true })}
    </figure>
  </section>

  <section id="etapes" data-section>
    ${node(2)}
    <h2>${t('steps.title')}</h2>
    <div class="steps" data-steps>
      <div class="steps__bar" role="group" aria-label="${t('steps.label', { plain: true })}">
        ${steps.map((s, i) => `<button type="button" aria-pressed="${i === 1}" data-step="${i}"${i < 1 ? ' data-done' : ''}><b>${i + 1}</b> <span>${x(s.title)}</span></button>`).join('\n        ')}
      </div>
      ${steps.map((s, i) => `<article class="step" data-panel="${i}"${i === 1 ? ' data-on' : ''}>
        <div class="step__text"><h3><b>${i + 1}</b> ${x(s.title)}</h3><p>${x(s.text)}</p></div>
        <figure class="shot">${img(s.shot, x(s.alt, { plain: true }), { phone: true })}</figure>
      </article>`).join('\n      ')}
    </div>
  </section>

  <section id="vues" data-section>
    ${node(3)}
    <h2>${t('views.title')}</h2>
    <p class="sub">${t('views.subtitle')}</p>
    <div class="views" data-views data-reveal>
      <figure class="view">
        <figcaption>${t('views.schema')}</figcaption>
        <div class="view__img">${img('view-schema', t('views.schemaAlt', { plain: true }), { sizes: '(min-width: 900px) 500px, 92vw' })}<span class="ring ring--schema" aria-hidden="true"></span></div>
      </figure>
      <figure class="view">
        <figcaption>${t('views.plan')}</figcaption>
        <div class="view__img">${img('view-plan', t('views.planAlt', { plain: true }), { sizes: '(min-width: 900px) 500px, 92vw' })}<span class="ring ring--plan" aria-hidden="true"></span></div>
      </figure>
      <svg class="views__link" aria-hidden="true" focusable="false"><path pathLength="1"/></svg>
    </div>
    <p class="views__text">${t('views.text')}</p>
    <p class="caption">${t('views.caption')}</p>
  </section>

  <section id="fonctions" data-section>
    ${node(4)}
    <h2>${t('features.title')}</h2>
    <ul class="features">
      ${c.features.items.map((f) => `<li>${symbol(f.icon)}<div><h3>${x(f.title)}</h3><p>${x(f.text)}</p></div></li>`).join('\n      ')}
    </ul>
    <div class="soon">
      <h3>${t('features.soonTitle')}</h3>
      <ul class="list list--later">${c.features.soon.map((s) => `<li>${x(s)}</li>`).join('')}</ul>
    </div>
  </section>

  <section id="offres" data-section>
    ${node(5)}
    <h2>${t('offers.title')}</h2>
    <p class="sub">${t('offers.subtitle')}</p>
    <div class="offers" data-reveal>
      <div class="rail" aria-hidden="true"></div>
      <ul aria-label="${t('offers.rail', { plain: true })}">
        ${offers.map((o, i) => `<li class="offer offer--${o.key}">
          <div class="offer__drop" aria-hidden="true">${contact}<i>${'ABC'[i]}</i></div>
          <div class="offer__card">
            <h3>${x(o.title)}</h3>
            <p class="offer__lead">${x(o.lead)}</p>
            <ul class="list list--now">${o.points.map((p) => `<li>${x(p)}</li>`).join('')}</ul>
            ${o.action === 'try' ? tryButton(x(o.button)) : notifyButton(x(o.button))}
            <p class="note">${x(o.note)}</p>
          </div>
        </li>`).join('\n        ')}
      </ul>
    </div>
    <p class="plain">${t('offers.disclaimer')}</p>
  </section>

  <section id="questions" data-section>
    ${node(6)}
    <h2>${t('faq.title')}</h2>
    <div class="faq">
      ${c.faq.items.map((q) => `<details><summary>${x(q.q)}</summary><p>${x(q.a)}</p></details>`).join('\n      ')}
    </div>
  </section>

  <section class="end" data-section>
    ${node(7)}
    <h2>${t('end.title')}</h2>
    <p class="sub">${t('end.text')}</p>
    <div class="actions actions--row">
      ${tryButton(t('end.primary'), 'primary large')}
      ${notifyButton(t('end.secondary'), 'large')}
    </div>
    <div class="end__schema" data-reveal data-draw>${schema(t('end.alt', { plain: true }))}</div>
  </section>
</main>

<footer class="foot">
  <div class="foot__in">
    <div>
      <p class="brand">${logo}<span>${t('footer.name')}</span></p>
      <p>${t('footer.state')}</p>
      <p>${t('footer.disclaimer')}</p>
    </div>
    <div>
      <h2>${t('footer.legal')}</h2>
      <ul>
        <li>${t('footer.publisher')}</li>
        <li>${t('footer.company')}</li>
        <li>${t('footer.address')}</li>
        <li>${t('footer.host')}</li>
        <li>${t('footer.contact')}</li>
      </ul>
    </div>
    <div>
      <p>${t('footer.privacy')}</p>
      <p>${t('footer.copyright')}</p>
      <p><a href="#">${t('footer.top')}</a></p>
    </div>
  </div>
</footer>
</body>
</html>
`;
}
