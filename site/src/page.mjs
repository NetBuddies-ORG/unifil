// Gabarit de la page : aucun texte ici, tout vient de content/<langue>.json par `t` (une clé) ou `x` (un texte d'une liste).
// Le fil (`.wire`, `.node`) et les repères sont un décor, masqué aux lecteurs d'écran : la page se lit sans eux.
// Cinq blocs (retour du porteur, 17 décembre 2026 : moins verbeux, centré sur un outil libre et gratuit) :
// en-tête avec téléchargements et film, un point sur deux dessins, trois engagements, ce qu'il fait ou pas, pied de page.

export function page({ t, x, c, site, img, symbol, logo, links, film }) {
  const node = (n) => `<span class="node" aria-hidden="true"><i>${n}</i></span>`;
  const os = (key, href) => `<a class="button large" href="${href}" data-os="${key}" download>${t(`hero.${key}`)}</a>`;

  return `<!doctype html>
<html lang="${site.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; font-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'">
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
      <a href="#vues">${t('nav.how')}</a>
      <a href="${links.repo}">${t('nav.code')}</a>
    </nav>
    <a class="button primary small" href="#telecharger">${t('nav.try')}</a>
  </div>
</header>

<main id="contenu">
  <div class="wire" aria-hidden="true"><span class="wire__on"></span></div>

  <section class="hero" data-section>
    ${node(1)}
    <h1>${c.hero.title.map((line) => `<span>${x(line)}</span>`).join(' ')}</h1>
    <p class="lead">${t('hero.subtitle')}</p>
    <div class="get" id="telecharger" role="group" aria-label="${t('hero.downloadsLabel', { plain: true })}">
      <div class="get__os">
        ${os('windows', links.windows)}
        ${os('macos', links.macos)}
        ${os('linux', links.linux)}
      </div>
      <a class="get__web" href="${links.app}">${t('hero.web')}</a>
      <p class="facts">${t('hero.facts')} · v${x('{version}')}</p>
      <details class="first-run">
        <summary>${t('hero.firstRun')}</summary>
        <p>${t('hero.firstRunWindows')}</p>
        <p>${t('hero.firstRunMac')}</p>
      </details>
    </div>
    <div class="phone-note">
      <p>${t('hero.phoneNote')}</p>
      <a class="button" href="${links.phone}">${t('hero.phoneButton')}</a>
      <p class="note">${t('hero.phoneButtonNote')}</p>
    </div>
    <figure class="film">
      ${film.map((f) => `<video class="film__${f.kind}" controls preload="none" playsinline poster="${f.poster}" width="${f.w}" height="${f.h}" aria-label="${t('hero.filmPlay', { plain: true })}"><source src="${f.src}" type="video/mp4"></video>`).join('\n      ')}
      <figcaption class="note">${t('hero.filmNote')}</figcaption>
    </figure>
  </section>

  <section id="vues" data-section>
    ${node(2)}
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
    <p class="caption">${t('views.caption')}</p>
  </section>

  <section id="engagements" data-section>
    ${node(3)}
    <h2>${t('pledges.title')}</h2>
    <ul class="pledges">
      ${c.pledges.items.map((p) => `<li><h3>${x(p.title)}</h3><p>${x(p.text)}</p></li>`).join('\n      ')}
    </ul>
  </section>

  <section id="perimetre" data-section>
    ${node(4)}
    <h2>${t('scope.title')}</h2>
    <div class="scope">
      <div><h3>${t('scope.doesLabel')}</h3><ul class="list list--now">${c.scope.does.map((s) => `<li>${x(s)}</li>`).join('')}</ul></div>
      <div><h3>${t('scope.doesNotLabel')}</h3><ul class="list list--not">${c.scope.doesNot.map((s) => `<li>${x(s)}</li>`).join('')}</ul></div>
    </div>
    <p class="caption">${t('scope.later')}</p>
  </section>
</main>

<footer class="foot">
  <div class="foot__in">
    <div>
      <p class="brand">${logo}<span>${t('footer.name')}</span></p>
      <h2>${t('footer.join')}</h2>
      <ul>
        <li><a href="${links.issues}">${t('footer.issue')}</a></li>
        <li><a href="${links.repo}">${t('footer.code')}</a></li>
        <li><a href="${links.releases}">${t('footer.releases')}</a></li>
      </ul>
    </div>
    <div>
      <h2>${t('footer.legal')}</h2>
      <ul>
        <li>${t('footer.publisher')}</li>
        <li>${t('footer.host')}</li>
        <li>${t('footer.contact')}</li>
        <li><a href="licence.html">${t('footer.license')}</a></li>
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
