<script lang="ts">
  // Écran de démarrage, pendant l'initialisation du cœur et la lecture locale des projets : le logo se met sous tension
  // et la maison autour de lui s'éclaire, pièce après pièce (maquette retenue du lot 5, docs/adr/0023-le-fil.md).
  // Tout tient dans les 850 ms que l'écran dure déjà (`MIN_SPLASH_MS`, App.svelte) : l'animation n'ajoute aucune attente.
  // `prefers-reduced-motion` : la maison éclairée, sans mouvement.
  import { t } from './i18n';

  let { label, leaving = false }: {
    label: string;
    leaving?: boolean;
  } = $props();

  const WALLS = 'M250 150H1190V760H250ZM250 420H560M560 150V340M560 420V560M560 650V760M880 150V300M880 390V420H1190M880 420V760';
  /** Les lampes, dans l'ordre où elles s'allument ; chacune est reliée au logo par son fil. */
  const LAMPS = [[720, 240], [405, 285], [1035, 285], [405, 590], [1035, 590]].map(([x, y], i) => ({
    x, y, at: 420 + i * 60,
    wire: `M720 450H${x === 720 ? 720 : x < 720 ? 560 : 880}V${y}H${x}`,
  }));
</script>

<div class="splash" class:leaving aria-busy={!leaving}>
  <svg class="house" viewBox="0 0 1440 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    <defs>
      <radialGradient id="splash-light"><stop offset="0" stop-color="#ffd976" stop-opacity=".75" /><stop offset="1" stop-color="#ffd976" stop-opacity="0" /></radialGradient>
    </defs>
    <path class="walls" pathLength="1" d={WALLS} />
    {#each LAMPS as l}<path class="wire" pathLength="1" style:animation-delay="{l.at - 180}ms" d={l.wire} />{/each}
    {#each LAMPS as l}
      <circle class="light" style:animation-delay="{l.at}ms" cx={l.x} cy={l.y} r="150" fill="url(#splash-light)" />
      <path class="lamp" d="M{l.x - 13} {l.y - 13}l26 26m0-26l-26 26" />
    {/each}
  </svg>

  <div class="core">
    <!-- Même géométrie que l'icône de l'application (Home.svelte, ProjectHeader.svelte). -->
    <svg class="logo" viewBox="0 0 32 32" aria-hidden="true">
      <rect width="32" height="32" rx="7" />
      <path pathLength="1" d="M16 27.5V21.6L9.4 10.3" />
      <path pathLength="1" d="M16 4.6V10.3" />
      <path pathLength="1" d="M20.6 16H26.2" />
      <circle cx="9.4" cy="10.3" r="2.6" />
    </svg>
    <span class="wordmark">{t('app.title')}</span>
    <!-- Dit tout de suite aux lecteurs d'écran ; montré seulement si le démarrage dure plus que l'animation. -->
    <p class="status" role="status" aria-live="polite">{label}</p>
  </div>
</div>

<style>
  .splash { position: fixed; inset: 0; z-index: 90; display: grid; place-items: center; overflow: hidden; background: var(--paper); user-select: none; transition: opacity .24s var(--ease), transform .24s var(--ease); }
  .splash.leaving { opacity: 0; transform: scale(1.015); pointer-events: none; }

  .house { position: absolute; inset: 0; width: 100%; height: 100%; fill: none; stroke-linecap: round; stroke-linejoin: round; }
  .walls { stroke: #d3d4cf; stroke-width: 7; stroke-dasharray: 1; animation: draw .42s var(--ease) backwards; }
  .wire { stroke: var(--volt); stroke-width: 2.5; stroke-dasharray: 1; opacity: .75; animation: draw .18s ease-out backwards; }
  .lamp { stroke: #84898f; stroke-width: 3; animation: show .18s .2s backwards; }
  /* La lumière monte d'un trait, sans clignoter : des éclairs rapprochés gênent des personnes sensibles. */
  .light { animation: show .18s ease-out backwards; }

  .core { position: relative; isolation: isolate; display: flex; flex-direction: column; align-items: center; gap: 14px; }
  .core::before { content: ""; position: absolute; inset: -60px -80px; z-index: -1; background: radial-gradient(closest-side, var(--paper) 45%, transparent); }
  .logo { width: 112px; height: 112px; }
  .logo rect { fill: var(--accent); }
  .logo path { fill: none; stroke: #fff; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; stroke-dasharray: 1; animation: draw .24s .02s var(--ease) backwards; }
  .logo circle { fill: var(--volt); transform-origin: 9.4px 10.3px; animation: pop .2s .22s var(--ease) backwards; }
  .wordmark { font-size: 30px; font-weight: 680; letter-spacing: -0.03em; line-height: 1.2; color: var(--text); animation: show .2s .16s backwards; }
  .status { position: absolute; top: calc(100% + 10px); margin: 0; padding: 2px 10px; border-radius: 6px; background: var(--paper); font-size: 14px; color: var(--muted); white-space: nowrap; animation: show .2s 1.2s backwards; }

  @keyframes draw { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
  @keyframes show { from { opacity: 0; } }
  @keyframes pop { from { transform: scale(0); } 60% { transform: scale(1.4); } }

  @media (prefers-reduced-motion: reduce) {
    .splash, .splash :is(path, circle, .wordmark) { animation: none; transition: none; }
  }
  @media print { .splash { display: none; } }
</style>
