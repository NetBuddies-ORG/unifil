<script lang="ts">
  import { tick } from 'svelte';
  import { t } from './i18n';
  import type { FindingCount } from './findings';
  import { STEPS, type ProjectStep } from './steps';
  let {
    step,
    fileName,
    address,
    fileStatus,
    saveFailed,
    notKept,
    saving,
    dirty,
    web,
    demo,
    savedFlash,
    canUndo,
    canRedo,
    started,
    counts,
    countText,
    onhome,
    onfile,
    onstep,
    onundo,
    onredo,
    onsave,
  }: {
    step: ProjectStep;
    fileName: string | null;
    address: string;
    fileStatus: string;
    saveFailed: boolean;
    notKept: boolean;
    saving: boolean;
    dirty: boolean;
    web: boolean;
    demo: boolean;
    savedFlash: boolean;
    canUndo: boolean;
    canRedo: boolean;
    started: boolean;
    /** Les constats de chaque étape, là où ils se corrigent. */
    counts: Record<ProjectStep, FindingCount>;
    countText: (count: FindingCount) => string;
    onhome: () => void;
    onfile: () => void;
    onstep: (step: ProjectStep) => void;
    onundo: () => void;
    onredo: () => void;
    onsave: () => void;
  } = $props();

  let stepsEl = $state<HTMLElement | null>(null);
  let thumb = $state({ x: 0, w: 0 });
  let thumbReady = $state(false);

  function placeThumb() {
    const button = stepsEl?.querySelector<HTMLElement>('button.on');
    if (button && (button.offsetLeft !== thumb.x || button.offsetWidth !== thumb.w)) {
      thumb = { x: button.offsetLeft, w: button.offsetWidth };
    }
    if (button && !thumbReady) setTimeout(() => (thumbReady = true), 80);
  }

  $effect(() => {
    void step;
    if (stepsEl) tick().then(placeThumb);
  });
  $effect(() => {
    if (!stepsEl) { thumbReady = false; return; }
    const watch = new ResizeObserver(placeThumb);
    watch.observe(stepsEl);
    for (const button of stepsEl.querySelectorAll('button')) watch.observe(button);
    return () => watch.disconnect();
  });
</script>

<header class="bar glass">
  <div class="left">
    <button class="quiet back" title={t('home.back')} aria-label={t('home.back')} onclick={onhome}><svg class="logo" viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7" /><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" /><circle cx="9.4" cy="10.3" r="2.6" /></svg><span class="lbl">{t('home.back')}</span></button>
    <span class="sepv" aria-hidden="true"></span>
    <button data-project-file class="quiet file" class:alert={saveFailed || notKept} title="{fileName ?? (address || t('home.untitled'))} · {fileStatus} — {t('file.show')}" onclick={onfile}>
      <span class="fname">{fileName ?? (address || t('home.untitled'))}</span>
      <span class="fstate" class:failed={saveFailed || notKept} class:busy={!saveFailed && !notKept && (web || saving || dirty)} class:saving={!saveFailed && !notKept && saving}><i></i><span>{fileStatus}</span></span>
    </button>
  </div>
  <nav class="steps" class:ready={thumbReady} bind:this={stepsEl}>
    <span class="thumb" style:left="{thumb.x}px" style:width="{thumb.w}px"></span>
    {#each STEPS as name}
      {@const count = counts[name]}
      <button class:on={step === name} aria-current={step === name ? 'step' : undefined} title={t('step.' + name)} aria-label={t('step.' + name)} onclick={() => onstep(name)}>
        <span class="node"></span><span class="lbl">{t('step.' + name)}</span>{#if started && (count.toFix || count.toCheck)}<span class="badge" class:warn={!count.toFix} title={countText(count)}>{count.toFix || count.toCheck}</span>{/if}
      </button>
    {/each}
  </nav>
  <div class="right">
    <!-- Deux flèches sans texte : exception à « jamais une icône seule » (`docs/adr/0022-barre-du-projet`). -->
    <div class="history">
      <button class="quiet icon undo" disabled={!canUndo} title={t('action.undoTip')} aria-label={t('action.undo')} onclick={onundo}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.5 4.5 11 9 15.5M5 11h9.5a4.5 4.5 0 0 1 0 9H11" /></svg>
      </button>
      <button class="quiet icon redo" disabled={!canRedo} title={t('action.redoTip')} aria-label={t('action.redo')} onclick={onredo}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6.5 19.5 11 15 15.5M19 11H9.5a4.5 4.5 0 0 0 0 9H13" /></svg>
      </button>
    </div>
    <span class="sepv" aria-hidden="true"></span>
    {#if !demo}<button class="save" class:done={savedFlash} title={t(web ? 'file.downloadTip' : 'file.saveTip')} onclick={onsave}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        {#if savedFlash}<path class="check" pathLength="1" d="M5 12.5l4.5 4.5L19 7.5" />
        {:else if web}<path d="M12 4.5V15M7.5 10.5 12 15l4.5-4.5M5 19.5h14" />
        {:else}<path d="M5.5 4.5h10.5l3.5 3.5v11.5h-14zM8.5 4.5v4.5h6.5V4.5M8.5 19.5v-6h7v6" />{/if}
      </svg><span class="slbl">{t(web ? 'file.downloadProject' : 'file.save')}</span>
    </button>{/if}
    <span class="sr" role="status">{savedFlash ? t(web ? 'file.downloaded' : 'file.saved') : ''}</span>
  </div>
</header>

<style>
  /* Barre du projet : retour et fichier à gauche, étapes au centre, annuler et rétablir à droite. */
  /* Sur un grand écran, les étapes sont au centre. En dessous, la droite se réduit à ses deux boutons et le nom du
     projet prend toute la place qui reste : c'est lui qu'on doit lire en entier. */
  .bar { flex: none; display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); align-items: center; gap: 24px; height: var(--bar); margin: var(--gap) var(--gap) 0; padding: 0 8px 0 6px; }
  .bar :global(button) { min-height: 36px; padding: 0 12px; font-size: 14px; white-space: nowrap; }
  .bar :global(button.quiet) { color: var(--text-2); }
  @container app (max-width: 1500px) { .bar { grid-template-columns: minmax(0, 1fr) auto auto; } }
  .left, .right { display: flex; align-items: center; gap: 4px; min-width: 0; }
  .right { justify-content: flex-end; gap: 8px; }
  .right svg { flex: none; width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .history { display: flex; gap: 2px; }
  .right .icon { width: 40px; min-height: 40px; padding: 0; display: grid; place-items: center; color: var(--text); transition: background-color .14s var(--ease), opacity .14s var(--ease); }
  .right .icon svg { width: 20px; height: 20px; transition: transform .14s var(--ease); }
  .right .icon.undo:active:not(:disabled) svg { transform: scale(.9) rotate(-12deg); }
  .right .icon.redo:active:not(:disabled) svg { transform: scale(.9) rotate(12deg); }
  .right .save { display: inline-flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px 0 12px; background: transparent; transition: background-color .16s var(--ease), border-color .16s var(--ease), color .16s var(--ease); }
  .right .save.done { background: var(--ok-bg); border-color: rgba(29, 111, 66, .28); color: var(--ok); }
  .right .save.done svg { stroke: var(--ok); }
  .right .save .check { stroke-dasharray: 1.05; stroke-dashoffset: 1.05; animation: draw-check .22s var(--ease) forwards; }
  @keyframes draw-check { to { stroke-dashoffset: 0; } }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .back { flex: none; display: inline-flex; align-items: center; gap: 10px; padding-left: 6px !important; transition: background-color .14s var(--ease), color .14s var(--ease); }
  .back .logo { width: 26px; height: 26px; margin: 0; }
  .back .logo rect { fill: var(--accent); stroke: none; }
  .back .logo path { fill: none; stroke: #fff; stroke-width: 2.4; }
  .back .logo circle { fill: var(--volt); stroke: none; }
  .sepv { flex: none; width: 1px; height: 20px; margin: 0 4px; background: var(--line); }
  .file { flex: 0 1 auto; display: flex; align-items: center; gap: 10px; min-width: 0; overflow: hidden; transition: background-color .14s var(--ease); }
  .fname { font-size: 15px; font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .fstate { flex: 0 1000000 auto; min-width: 6px; height: 20px; display: inline-flex; flex-wrap: wrap; column-gap: 6px; color: var(--muted); line-height: 20px; white-space: nowrap; overflow: hidden; }
  .fstate span { flex: none; }
  .fstate i { flex: none; width: 6px; height: 6px; margin: 7px 0; border-radius: 50%; background: var(--ok); transition: background-color .18s var(--ease); }
  .fstate.busy i { background: var(--idle-dot); }
  .fstate.saving i { animation: dot-pulse 1s ease-in-out infinite; }
  @keyframes dot-pulse { 0%, 100% { opacity: 1; } 50% { opacity: .35; } }
  .fstate.failed { flex-shrink: 0; color: var(--err); font-weight: 600; }
  .fstate.failed i { background: var(--err); }
  .steps { position: relative; display: flex; align-items: center; gap: 4px; height: 36px; }
  .steps .thumb { position: absolute; top: 0; height: 36px; border-radius: 18px; background: var(--accent-bg); }
  .steps.ready .thumb { transition: left .26s var(--ease), width .26s var(--ease); }
  .steps button { position: relative; display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px; border: 0; border-radius: 18px; background: transparent; color: var(--muted); font-size: 14px; font-weight: 560; transition: color .18s var(--ease); }
  .steps button:hover { background: transparent; color: var(--text); }
  .steps button.on { color: var(--text); }
  /* Un point neutre, le même pour toutes, seulement là où le nom de l'étape est caché : il ne dit rien de l'avancement
     (24 décembre 2026). Les constats restants se lisent dans le compteur. */
  .steps .node { display: none; flex: none; width: 9px; height: 9px; border-radius: 50%; border: 2px solid currentColor; background: #fff; }
  @container app (max-width: 1180px) { .steps button { gap: 6px; padding: 0 9px; } .right .save { padding: 0 10px 0 8px; } .right { gap: 4px; } .bar { gap: 12px; } .back .lbl { display: none; } .back { padding: 0 6px !important; } }
  /* Fenêtre étroite ou texte agrandi (200 % sur un portable : 683 px) : le bouton d'enregistrement garde son icône,
     son nom reste pour le lecteur d'écran ; le nom du projet garde la place qui reste. */
  @container app (max-width: 820px) {
    .slbl { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
    .right .save { width: 40px; padding: 0; justify-content: center; }
    .sepv { display: none; }
    .bar { gap: 6px; padding: 0 4px; }
    /* L'état du fichier passe sous son nom au lieu d'être réduit à son point. */
    .file { flex-direction: column; align-items: flex-start; justify-content: center; gap: 0; line-height: 1.2; }
    .fname { max-width: 100%; font-size: 14px; }
    /* L'état se lit en entier, sur deux lignes au plus : la barre garde sa hauteur (24 décembre 2026). */
    .fstate { flex-flow: row nowrap; flex-shrink: 0; height: auto; max-width: 100%; font-size: var(--label); line-height: 14px; }
    .fstate span { flex: 0 1 auto; min-width: 0; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; text-align: left; white-space: normal; }
    .fstate i { margin: 4px 0; }
  }
  @container app (max-width: 940px) { .steps button:not(.on) .lbl { display: none; } .steps button:not(.on) .node { display: block; } .steps button:not(.on) { padding: 0 8px; } }
  /* Texte à 200 % sur un écran de 1024 px (512 px) : les marges cèdent leur place à l'état du fichier. */
  @container app (max-width: 600px) { .bar { gap: 2px; } .bar .file { padding: 0 2px; } .left, .right, .steps, .history { gap: 0; } .steps button.on { padding: 0 8px; } }
  .steps .badge { display: inline-flex; align-items: center; gap: 5px; font-size: 14px; font-weight: 600; color: var(--err); font-variant-numeric: tabular-nums; animation: badge-in .16s var(--ease); }
  @keyframes badge-in { from { opacity: 0; transform: scale(.85); } }
  .steps .badge::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--err); }
  .steps .badge.warn { color: var(--warn); }
  .steps .badge.warn::before { background: var(--warn-dot); }
  /* Même largeur, avec des compteurs : le chiffre garde sa couleur sans sa pastille, et une alerte (« Non gardé :
     téléchargez le fichier ») prend la place du nom du projet, qui reste dans l'info-bulle et pour le lecteur d'écran. */
  @container app (max-width: 600px) {
    .steps .badge::before { display: none; }
    .steps button, .steps button.on { gap: 4px; }
    .file.alert .fname { position: absolute; width: 1px; height: 1px; clip-path: inset(50%); }
    .file.alert .fstate span { -webkit-line-clamp: 3; line-clamp: 3; }
  }
  @media (prefers-reduced-motion: reduce) { .right .save .check { stroke-dashoffset: 0; animation: none; } .fstate.saving i, .steps .badge { animation: none; } }
  @media print { .bar { display: none; } }
</style>