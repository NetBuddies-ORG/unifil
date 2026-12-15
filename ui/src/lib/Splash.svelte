<script lang="ts">
  // Écran de démarrage d'Unifil : chorégraphie « mise sous tension » du logo (tracé des conducteurs, allumage du
  // contact volt, révélation du nom) pendant l'initialisation du cœur et la lecture locale des projets.
  // Respecte le système visuel « Le fil » (docs/adr/0023-le-fil.md) et `prefers-reduced-motion` (docs/04-ux.md).
  import { t } from './i18n';

  let { label, leaving = false }: {
    label: string;
    leaving?: boolean;
  } = $props();
</script>

<div class="splash" class:leaving aria-busy={!leaving}>
  <div class="grid" aria-hidden="true"></div>
  <div class="glow" aria-hidden="true"></div>

  <div class="core">
    <div class="mark">
      <svg class="logo" viewBox="0 0 32 32" aria-hidden="true">
        <!-- Même géométrie que l'icône de l'application (Home.svelte, ProjectHeader.svelte) : chaque conducteur se
             trace à son tour, puis le point de contact s'allume en volt. -->
        <rect class="bg" width="32" height="32" rx="7" />
        <path class="wire w1" d="M16 4.6V10.3" pathLength="1" />
        <path class="wire w2" d="M9.4 10.3L16 21.6V27.5" pathLength="1" />
        <path class="wire w3" d="M20.6 16H26.2" pathLength="1" />
        <circle class="pulse" cx="9.4" cy="10.3" r="2.6" />
        <circle class="dot" cx="9.4" cy="10.3" r="2.6" />
      </svg>
    </div>

    <span class="wordmark">{t('app.title')}</span>

    <div class="progress">
      <div class="track" aria-hidden="true">
        <span class="runner" class:done={leaving}></span>
      </div>
      <p class="status" role="status" aria-live="polite">{label}</p>
    </div>
  </div>
</div>

<style>
  .splash {
    position: fixed;
    inset: 0;
    z-index: 90;
    display: grid;
    place-items: center;
    background: var(--paper);
    overflow: hidden;
    user-select: none;
    transition: opacity .24s var(--ease), transform .24s var(--ease);
  }
  .splash.leaving {
    opacity: 0;
    transform: scale(1.015);
    pointer-events: none;
  }

  /* Discrète planche à points en fondu radial, clin d'œil au plan de travail Unifil. */
  .grid {
    position: absolute;
    inset: 0;
    background-image: radial-gradient(circle, rgba(12, 13, 16, .11) 1px, transparent 1.2px);
    background-size: 24px 24px;
    background-position: center;
    mask-image: radial-gradient(ellipse 46% 44% at 50% 48%, #000 0%, rgba(0, 0, 0, .35) 58%, transparent 100%);
    -webkit-mask-image: radial-gradient(ellipse 46% 44% at 50% 48%, #000 0%, rgba(0, 0, 0, .35) 58%, transparent 100%);
    opacity: 0;
    animation: fade-in .4s var(--ease) .04s forwards;
  }

  /* Lueur douce qui accompagne la mise sous tension du contact volt. */
  .glow {
    position: absolute;
    width: 280px;
    height: 280px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(76, 157, 255, .22) 0%, rgba(76, 157, 255, .06) 45%, transparent 72%);
    transform: translateY(-30px) scale(.92);
    opacity: 0;
    pointer-events: none;
    animation: glow-in .4s var(--ease) .22s forwards;
  }

  .core {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .mark {
    width: 68px;
    height: 68px;
    border-radius: 15px;
    box-shadow:
      0 0 0 1px rgba(12, 13, 16, .08),
      0 18px 36px -16px rgba(12, 13, 16, .38),
      0 6px 16px -6px rgba(76, 157, 255, .22);
    opacity: 0;
    transform: translateY(6px) scale(.93);
    animation: mark-in .24s var(--ease) forwards;
  }

  .logo {
    display: block;
    width: 100%;
    height: 100%;
  }
  .logo .bg { fill: var(--accent); }
  .logo .wire {
    fill: none;
    stroke: #fff;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 1.05;
    stroke-dashoffset: 1.05;
    opacity: 0;
  }
  .logo .w1 { animation: draw .18s var(--ease) .06s forwards; }
  .logo .w2 { animation: draw .24s var(--ease) .12s forwards; }
  .logo .w3 { animation: draw .16s var(--ease) .2s forwards; }

  .logo .dot {
    fill: var(--volt);
    opacity: 0;
    transform-box: fill-box;
    transform-origin: center;
    transform: scale(.6);
    animation: dot-in .22s var(--spring) .24s forwards;
  }
  .logo .pulse {
    fill: none;
    stroke: var(--volt);
    stroke-width: 1.4;
    opacity: 0;
    transform-box: fill-box;
    transform-origin: center;
    animation: ring-out .48s var(--ease) .26s forwards;
  }

  .wordmark {
    margin-top: 16px;
    font-size: 26px;
    font-weight: 680;
    letter-spacing: -0.04em;
    line-height: 1.1;
    color: var(--text);
    opacity: 0;
    transform: translateY(8px);
    animation: rise-in .26s var(--ease) .14s forwards;
  }

  .progress {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    margin-top: 20px;
    opacity: 0;
    transform: translateY(4px);
    animation: rise-in .22s var(--ease) .22s forwards;
  }

  .track {
    position: relative;
    width: 148px;
    height: 2.5px;
    border-radius: 999px;
    background: var(--line);
    overflow: hidden;
  }
  .runner {
    position: absolute;
    inset: 0 auto 0 0;
    width: 60px;
    border-radius: 999px;
    background: linear-gradient(90deg, transparent, var(--volt) 35%, var(--accent) 85%, transparent);
    transform: translateX(-64px);
    animation: flow 1.15s cubic-bezier(.4, 0, .2, 1) infinite;
  }
  .runner.done {
    width: 100%;
    background: var(--volt);
    transform: translateX(0);
    animation: none;
  }

  .status {
    margin: 0;
    min-height: 1.4em;
    font-size: 13px;
    font-weight: 480;
    color: var(--muted);
    letter-spacing: -0.005em;
  }

  @keyframes fade-in {
    to { opacity: 1; }
  }
  @keyframes glow-in {
    to { opacity: 1; transform: translateY(-28px) scale(1); }
  }
  @keyframes mark-in {
    to { opacity: 1; transform: none; }
  }
  @keyframes draw {
    0% { opacity: 0; stroke-dashoffset: 1.05; }
    1% { opacity: 1; }
    100% { opacity: 1; stroke-dashoffset: 0; }
  }
  @keyframes dot-in {
    to { opacity: 1; transform: scale(1); }
  }
  @keyframes ring-out {
    0% { opacity: .65; transform: scale(1); }
    100% { opacity: 0; transform: scale(2.4); }
  }
  @keyframes rise-in {
    to { opacity: 1; transform: none; }
  }
  @keyframes flow {
    0% { transform: translateX(-64px); }
    100% { transform: translateX(156px); }
  }

  @media (prefers-reduced-motion: reduce) {
    .grid, .glow, .mark, .wordmark, .progress { opacity: 1; transform: none; animation: none; }
    .glow { transform: translateY(-30px); }
    .logo .wire { opacity: 1; stroke-dashoffset: 0; animation: none; }
    .logo .dot { opacity: 1; transform: none; animation: none; }
    .logo .pulse { display: none; }
    .runner { width: 100%; transform: none; background: var(--volt); opacity: .55; animation: none; }
  }

  @media print {
    .splash { display: none; }
  }
</style>
