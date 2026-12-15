<script lang="ts">
  // Capsule de chargement discrète pendant la lecture locale d'un projet (ouverture d'un fichier récent, modèle,
  // démonstration, reprise). Apparaît après un court délai anti-flash pour ne jamais clignoter sur les actions rapides
  // tout en garantissant un retour visuel au-dessus de 100 ms (docs/04-ux.md).
  let { label }: { label: string } = $props();
</script>

<div class="veil" role="status" aria-live="polite" aria-busy="true">
  <div class="pill glass">
    <svg class="logo" viewBox="0 0 32 32" aria-hidden="true">
      <rect class="bg" width="32" height="32" rx="7" />
      <path class="wire" d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" />
      <circle class="dot" cx="9.4" cy="10.3" r="2.6" />
    </svg>
    <div class="info">
      <span class="label">{label}</span>
      <span class="track" aria-hidden="true"><span class="runner"></span></span>
    </div>
  </div>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 80;
    display: grid;
    place-items: center;
    background: rgba(248, 248, 246, .45);
    backdrop-filter: blur(4px);
    -webkit-backdrop-filter: blur(4px);
    opacity: 0;
    animation: veil-in .18s var(--ease) .09s forwards;
  }

  .pill {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 18px 12px 14px;
    border-radius: var(--radius-lg);
    background: rgba(255, 255, 255, .92);
    transform: translateY(4px) scale(.96);
    animation: pill-in .2s var(--ease) .09s forwards;
  }

  .logo {
    flex: none;
    width: 28px;
    height: 28px;
  }
  .logo .bg { fill: var(--accent); }
  .logo .wire {
    fill: none;
    stroke: #fff;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .logo .dot {
    fill: var(--volt);
    animation: breathe 1.1s ease-in-out infinite;
  }

  .info {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 148px;
  }
  .label {
    font-size: 14px;
    font-weight: 560;
    color: var(--text);
    line-height: 1.2;
  }
  .track {
    position: relative;
    display: block;
    width: 100%;
    height: 2px;
    border-radius: 999px;
    background: var(--line);
    overflow: hidden;
  }
  .runner {
    position: absolute;
    inset: 0 auto 0 0;
    width: 56px;
    border-radius: 999px;
    background: linear-gradient(90deg, transparent, var(--volt) 35%, var(--accent) 85%, transparent);
    transform: translateX(-60px);
    animation: flow 1.05s cubic-bezier(.4, 0, .2, 1) infinite;
  }

  @keyframes veil-in {
    to { opacity: 1; }
  }
  @keyframes pill-in {
    to { transform: none; }
  }
  @keyframes breathe {
    0%, 100% { opacity: 1; }
    50% { opacity: .4; }
  }
  @keyframes flow {
    0% { transform: translateX(-60px); }
    100% { transform: translateX(170px); }
  }

  @media (prefers-reduced-motion: reduce) {
    .veil { opacity: 1; animation: none; }
    .pill { transform: none; animation: none; }
    .logo .dot { opacity: 1; animation: none; }
    .runner { width: 100%; transform: none; background: var(--volt); opacity: .55; animation: none; }
  }

  @media print {
    .veil { display: none; }
  }
</style>
