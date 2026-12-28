<script lang="ts">
  // Panneau de l'essai de l'installation (docs/adr/0052-essai-de-l-installation.md). Il prend la place de la fiche
  // tant que l'essai dure. Ce qui est sous tension, et pourquoi un élément est éteint, viennent du cœur
  // (`View.trial`) ; ici, seulement le texte et les boutons qui envoient un `Part`. Rien ne modifie le document.
  // Arrêter se fait par le bouton de la barre des vues, toujours au même endroit.
  import { tick } from 'svelte';
  import { t } from './i18n';
  import type { Cause, Part, Power, Target, View } from './types';

  interface Props {
    view: View;
    trial: Power;
    selected: Target | null;
    /** Le nom d'un différentiel tel que la fiche l'écrit, pour les phrases « pourquoi c'est éteint ». */
    diffName: (id: number) => string;
    /** On est sur la vue Tableau : les leviers s'actionnent là. */
    board: boolean;
    /** Secondes avant que la minuterie s'éteigne seule. */
    timerSeconds: number;
    onflip: (part: Part) => void;
    onreset: () => void;
    onselect: (target: Target | null) => void;
  }
  let { view, trial, selected, diffName, board, timerSeconds, onflip, onreset, onselect }: Props = $props();

  const doc = $derived(view.document);
  const letter = (circuit: number) => view.labels.circuits[circuit] ?? '';
  const label = (point: number) => view.labels.points[point] ?? '';

  /** L'élément choisi et sa dérivation, s'il en est un. */
  const found = $derived.by(() => {
    const s = selected;
    if (!s || (s.t !== 'point' && s.t !== 'device')) return null;
    for (const c of doc.circuits)
      for (const b of c.branches) {
        if (s.t === 'device' && b.id === s.id) return { c, b, p: null };
        const p = s.t === 'point' ? b.items.find((x) => x.id === s.id) : undefined;
        if (p) return { c, b, p };
      }
    return null;
  });
  const isControl = (kind: string) => !!view.catalog.find((k) => k.key === kind)?.switch;
  const isLight = (kind: string) => !!view.catalog.find((k) => k.key === kind)?.light;

  /** Les contacts d'une commande, nommés comme on les trouve dans la maison. */
  function ways(kind: string, n: number): string[] {
    if (kind === 'control_two_way') return Array.from({ length: n }, (_, i) => (i === 0 ? t('trial.way.end1') : i === n - 1 ? t('trial.way.end2') : t('trial.way.middle', { n: i })));
    if (kind === 'control_double') return [t('trial.way.out1'), t('trial.way.out2')];
    return [t('trial.way.single')];
  }
  const deviceName = (key: string) => t('kind.device_' + key).toLocaleLowerCase();
  const circuitOf = (id: number) => doc.circuits.find((c) => c.id === id);

  /** La protection nommée par une cause, pour « coupé plus haut, par… ». */
  const protectionName = (id: number) => { const own = circuitOf(id); return own ? t('trial.breakerName', { letter: letter(id) }) : diffName(id); };
  const cutter = (c: Cause) => (c.t === 'breaker' ? c.circuit : c.t === 'differential' || c.t === 'tested' ? c.id : null);
  /** Ce qui coupe une protection, si ce n'est pas elle-même. */
  const above = (id: number) => { const c = trial.cut.find((x) => x.id === id)?.cause; return c && cutter(c) !== id ? c : null; };
  const targetOf = (id: number): Target => ({ t: circuitOf(id) ? 'circuit' : 'differential', id });
  /** Les leviers en bas, dans l'ordre du projet, et combien de circuits chacun coupe. */
  const cuts = $derived(trial.open.map((id) => {
    const c = circuitOf(id), others = trial.cut.filter((x) => cutter(x.cause) === id && x.id !== id && circuitOf(x.id)).length;
    return { id, name: c ? `${letter(id)} · ${c.name || t('target.circuit')}` : diffName(id),
      why: t(trial.tested.includes(id) ? 'trial.byTest' : 'trial.byHand') + (others ? ` · ${t(others > 1 ? 'trial.othersN' : 'trial.others', { n: others })}` : '') };
  }));

  let title = $state<HTMLElement | null>(null);
  /** Passe à un autre élément depuis le panneau : le bouton cliqué disparaît, le focus va au titre. */
  async function go(target: Target | null) {
    onselect(target);
    await tick();
    title?.focus();
  }

  function causeText(c: Cause): string {
    switch (c.t) {
      case 'differential': return t('trial.cause.differential', { name: diffName(c.id) });
      case 'tested': {
        const own = circuitOf(c.id);
        return t('trial.cause.tested', { name: own ? `${t('kind.rcbo').toLocaleLowerCase()} ${letter(own.id)}` : diffName(c.id) });
      }
      case 'breaker': return t('trial.cause.breaker', { letter: letter(c.circuit) });
      case 'device': {
        const b = doc.circuits.flatMap((x) => x.branches).find((x) => x.id === c.branch);
        return t('trial.cause.device', { name: b?.device ? deviceName(b.device) : '' });
      }
      case 'control': return t('trial.cause.control', { label: label(c.point) });
    }
  }
  function causeTarget(c: Cause): Target {
    switch (c.t) {
      case 'differential': return { t: 'differential', id: c.id };
      case 'tested': return circuitOf(c.id) ? { t: 'circuit', id: c.id } : { t: 'differential', id: c.id };
      case 'breaker': return { t: 'circuit', id: c.circuit };
      case 'device': return { t: 'device', id: c.branch };
      case 'control': return { t: 'point', id: c.point };
    }
  }
  const offOf = (point: number) => trial.off.find((o) => o.point === point) ?? null;

  /** Ce que montre le panneau ; `null` : la vue d'ensemble, aussi pour ce qui ne s'actionne pas (compteur, terre…). */
  const heading = $derived.by(() => {
    const s = selected;
    if (s?.t === 'differential' && doc.differentials.some((d) => d.id === s.id)) return diffName(s.id);
    if (s?.t === 'circuit') { const c = circuitOf(s.id); if (c) return `${letter(c.id)} · ${c.name || t('target.circuit')}`; }
    if (found?.p) return t('kind.' + found.p.kind) + (label(found.p.id) ? ` · ${label(found.p.id)}` : '');
    if (found?.b.device) return `${t('kind.device_' + found.b.device)} ·\u00a0${letter(found.c.id)}`;
    return null;
  });
  const all = $derived(trial.on.length + trial.off.length);
</script>

{#snippet why(point: number)}
  {@const off = offOf(point)}
  {#if off}
    <div class="why">
      <span class="k">{t('trial.why')}</span>
      <p>{causeText(off.cause)}</p>
      <button type="button" onclick={() => go(causeTarget(off.cause))}>{t('trial.go')}</button>
    </div>
  {/if}
{/snippet}

{#snippet upstream(c: Cause)}
  {@const by = cutter(c)}
  {#if by !== null}
    <p class="sub">{t('trial.above', { name: protectionName(by) })}</p>
    <div class="acts"><button type="button" onclick={() => go(targetOf(by))}>{t('trial.goTo', { name: protectionName(by) })}</button></div>
  {/if}
{/snippet}

{#snippet protection(id: number, testable: boolean)}
  {@const open = trial.open.includes(id)}
  {@const up = above(id)}
  <p class="state" class:open={open || !!up} role="status"><i aria-hidden="true">{open ? '0' : 'I'}</i>{t(trial.tested.includes(id) ? 'trial.byTest' : open ? 'trial.byHand' : up ? 'trial.dead' : 'trial.live')}</p>
  <div class="acts">
    <button type="button" class="primary" data-flip onclick={() => onflip({ t: 'protection', id })}>{open ? t('trial.arm') : t('trial.cut')}</button>
    {#if testable}<button type="button" data-test disabled={open || !!up} onclick={() => onflip({ t: 'test', id })}>{t('trial.test')}</button>{/if}
  </div>
  {#if up}{@render upstream(up)}{/if}
  {#if testable}<p class="help">{t('trial.testHelp')}</p>{/if}
{/snippet}

<aside class="panel" aria-label={t('trial.title')}>
  <header>
    <h2 tabindex="-1" bind:this={title}>{heading ?? t('trial.title')}</h2>
    {#if heading}<button type="button" class="quiet" data-all onclick={() => go(null)}>{t('trial.all')}</button>{/if}
  </header>
  <div class="pbody">
    {#if selected?.t === 'differential' && heading}
      {@render protection(selected.id, true)}
    {:else if selected?.t === 'circuit' && heading}
      {@const id = selected.id}
      {@render protection(id, !!circuitOf(id)?.rcd)}
    {:else if found && found.p && isControl(found.p.kind)}
      {@const p = found.p}
      {@const contacts = trial.controls.find((x) => x.point === p.id)?.flipped ?? []}
      {@const names = ways(p.kind, contacts.length)}
      {#if p.kind === 'control_two_way'}<p class="help">{t('trial.twoWayHelp')}</p>{/if}
      <ul class="ways">
        {#each names as name, w (w)}
          <li>
            <span><b>{name}</b><small><i aria-hidden="true">{contacts[w] ? 'I' : '0'}</i>{contacts[w] ? t('trial.contactOn') : t('trial.contactOff')}</small></span>
            <button type="button" aria-label={`${t('trial.flip')} : ${name}`} onclick={() => onflip({ t: 'way', point: p.id, way: w })}>{t('trial.flip')}</button>
          </li>
        {/each}
      </ul>
      {#if label(p.id)}<p class="sub">{t('trial.controls')} : {label(p.id)}</p>{/if}
    {:else if found && found.p}
      {@const p = found.p}
      {@const on = trial.on.includes(p.id)}
      <p class="state" class:open={!on} role="status"><i aria-hidden="true">{on ? 'I' : '0'}</i>{on ? (isLight(p.kind) ? t('trial.on') : t('trial.live')) : (isLight(p.kind) ? t('trial.off') : t('trial.dead'))}</p>
      {@render why(p.id)}
    {:else if found && found.b.device}
      {@const b = found.b}
      {@const on = trial.devices.find((d) => d.branch === b.id)?.on ?? false}
      {@const push = b.device === 'teleswitch' || b.device === 'timer'}
      <p class="state" class:open={!on} role="status"><i aria-hidden="true">{on ? 'I' : '0'}</i>{on ? t('trial.deviceOn') : t('trial.deviceOff')}</p>
      <div class="acts">
        <button type="button" class="primary" onclick={() => onflip({ t: 'device', branch: b.id })}>{push ? t('trial.press') : on ? t('trial.openDevice') : t('trial.closeDevice')}</button>
      </div>
      {#if b.device === 'timer'}<p class="help">{t('trial.timerHelp', { s: timerSeconds })}</p>{/if}
      {@const up = trial.cut.find((x) => x.id === found.c.id)?.cause}
      {#if up}{@render upstream(up)}{/if}
    {:else}
      <p class="summary" role="status">{t('trial.summary', { on: trial.on.length, all, circuits: trial.circuits.length, total: doc.circuits.length })}</p>
      <h3>{t('trial.cuts')}</h3>
      {#if cuts.length}
        <ul class="cuts">
          {#each cuts as c (c.id)}
            <li><button type="button" onclick={() => go(targetOf(c.id))}><i aria-hidden="true">0</i><span><b>{c.name}</b><small>{c.why}</small></span></button></li>
          {/each}
        </ul>
      {:else}<p class="help">{t('trial.noCut')}</p>{/if}
      <h3>{t('trial.howTitle')}</h3>
      <p class="help">{t(board ? 'trial.howBoard' : 'trial.intro')} {t('trial.follows')}</p>
      <button type="button" class="again" onclick={onreset}>{t('trial.reset')}</button>
    {/if}
  </div>
  <p class="pfoot">{t('trial.notice')}</p>
</aside>

<style>
  aside.panel {
    position: absolute;
    top: var(--gap);
    right: var(--gap);
    bottom: var(--gap);
    z-index: 10;
    width: 352px;
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-lg);
    overflow: hidden;
    background: rgba(255, 255, 255, .97);
    box-shadow: var(--glass-shadow);
    animation: slidein .2s var(--ease);
  }
  @keyframes slidein { from { transform: translateX(20px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  header { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 56px; padding: 8px 10px 8px 18px; border-bottom: 1px solid var(--line); }
  header button { flex: none; min-height: 40px; }
  .pbody { flex: 1; min-height: 0; overflow-y: auto; padding: 16px 18px 20px; }
  h2 { margin: 0; min-width: 0; font-size: 17px; font-weight: 650; line-height: 1.3; overflow-wrap: anywhere; }
  /* Le focus y vient du panneau lui-même, pour la lecture d'écran : ce n'est pas une commande. */
  h2:focus-visible { outline: none; box-shadow: none; }
  h2::first-letter { text-transform: uppercase; }
  h3 { margin: 20px 0 0; font-size: 15px; font-weight: 650; }
  .cuts { list-style: none; margin: 8px -10px 0; padding: 0; }
  .cuts button { width: 100%; min-height: 52px; display: flex; align-items: center; gap: 12px; padding: 6px 10px; border-color: transparent; background: transparent; text-align: left; white-space: normal; }
  .cuts button:hover { background: var(--hover); }
  .cuts span { display: grid; min-width: 0; }
  .cuts b { font-weight: 600; overflow-wrap: anywhere; }
  .cuts b::first-letter { text-transform: uppercase; }
  .cuts small { font-size: 14px; font-weight: 400; color: var(--text-2); }
  .again { margin-top: 20px; min-height: 40px; }
  .summary { margin: 0; font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  .sub, .help { margin: 8px 0 0; font-size: 14px; line-height: 1.45; color: var(--text-2); }
  /* Un état = un repère et un texte, jamais la seule couleur : « I » en marche, « 0 » à l'arrêt. */
  .state { display: flex; align-items: center; gap: 8px; margin: 0; font-weight: 600; }
  .state i, .ways i, .cuts i {
    flex: none;
    display: inline-grid; place-items: center; width: 22px; height: 22px; border-radius: 6px;
    font-style: normal; font-family: var(--mono); font-size: 14px; font-weight: 700;
    background: var(--accent); color: #fff;
  }
  .state.open i, .ways small i, .cuts i { background: transparent; color: var(--text); box-shadow: inset 0 0 0 1.5px var(--text); }
  .acts button, .ways button, .why button { min-height: 40px; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .ways { list-style: none; margin: 12px 0 0; padding: 0; display: grid; gap: 4px; }
  .ways li { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 0; border-top: 1px solid var(--line); }
  .ways span { display: grid; gap: 2px; }
  .ways small { display: flex; align-items: center; gap: 6px; color: var(--text-2); }
  .ways small i { width: 18px; height: 18px; font-size: var(--label); }
  .why { margin-top: 16px; padding-top: 12px; border-top: 1px solid var(--line); }
  .why .k { font-size: 14px; font-weight: 600; color: var(--muted); }
  .why p { margin: 4px 0 8px; font-size: 14px; line-height: 1.45; }
  .pfoot { flex: none; margin: 0; padding: 12px 18px; border-top: 1px solid var(--line); font-size: 14px; line-height: 1.4; color: var(--text-2); }
</style>
