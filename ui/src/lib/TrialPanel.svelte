<script lang="ts">
  // Panneau de l'essai de l'installation (docs/adr/0052-essai-de-l-installation.md). Il prend la place de la fiche
  // tant que l'essai dure. Ce qui est sous tension, et pourquoi un élément est éteint, viennent du cœur
  // (`View.trial`) ; ici, seulement le texte et les boutons qui envoient un `Part`. Rien ne modifie le document.
  import { t } from './i18n';
  import type { Cause, Part, Power, Target, View } from './types';

  interface Props {
    view: View;
    trial: Power;
    selected: Target | null;
    /** Le nom d'un différentiel tel que la fiche l'écrit, pour les phrases « pourquoi c'est éteint ». */
    diffName: (id: number) => string;
    /** Secondes avant que la minuterie s'éteigne seule. */
    timerSeconds: number;
    onflip: (part: Part) => void;
    onreset: () => void;
    onstop: () => void;
    onselect: (target: Target) => void;
  }
  let { view, trial, selected, diffName, timerSeconds, onflip, onreset, onstop, onselect }: Props = $props();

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

  const protectionState = (id: number) => (trial.tested.includes(id) ? t('trial.tripped') : trial.open.includes(id) ? t('trial.open') : t('trial.armed'));
  const all = $derived(trial.on.length + trial.off.length);
</script>

{#snippet why(point: number)}
  {@const off = offOf(point)}
  {#if off}
    <div class="why">
      <span class="k">{t('trial.why')}</span>
      <p>{causeText(off.cause)}</p>
      <button type="button" onclick={() => onselect(causeTarget(off.cause))}>{t('trial.go')}</button>
    </div>
  {/if}
{/snippet}

{#snippet protection(id: number, testable: boolean)}
  {@const open = trial.open.includes(id)}
  <p class="state" class:open role="status"><i aria-hidden="true">{open ? '0' : 'I'}</i>{protectionState(id)}</p>
  <div class="acts">
    <button type="button" class="primary" onclick={() => onflip({ t: 'protection', id })}>{open ? t('trial.arm') : t('trial.cut')}</button>
    {#if testable}<button type="button" disabled={open} onclick={() => onflip({ t: 'test', id })}>{t('trial.test')}</button>{/if}
  </div>
  {#if testable}<p class="help">{t('trial.testHelp')}</p>{/if}
{/snippet}

<aside class="panel" aria-label={t('trial.title')}>
  <div class="pbody">
    <div class="head">
      <span class="kind">{t('trial.title')}</span>
      <button type="button" class="stop" onclick={onstop}>{t('trial.stop')}</button>
    </div>
    <p class="summary" role="status">{t('trial.summary', { on: trial.on.length, all, circuits: trial.circuits.length, total: doc.circuits.length })}</p>

    {#if selected?.t === 'differential' && doc.differentials.some((d) => d.id === selected!.id)}
      <h2>{diffName(selected.id)}</h2>
      {@render protection(selected.id, true)}
    {:else if selected?.t === 'circuit' && circuitOf(selected.id)}
      {@const c = circuitOf(selected.id)!}
      <h2>{t('target.circuit')} {letter(c.id)}{c.name ? ` · ${c.name}` : ''}</h2>
      <p class="sub">{trial.circuits.includes(c.id) ? t('trial.live') : t('trial.dead')}</p>
      {@render protection(c.id, !!c.rcd)}
    {:else if found && found.p && isControl(found.p.kind)}
      {@const p = found.p}
      {@const contacts = trial.controls.find((x) => x.point === p.id)?.flipped ?? []}
      {@const names = ways(p.kind, contacts.length)}
      <h2>{t('kind.' + p.kind)}{label(p.id) ? ` · ${label(p.id)}` : ''}</h2>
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
      <h2>{t('kind.' + p.kind)}{label(p.id) ? ` · ${label(p.id)}` : ''}</h2>
      <p class="state" class:open={!on} role="status"><i aria-hidden="true">{on ? 'I' : '0'}</i>{on ? (isLight(p.kind) ? t('trial.on') : t('trial.live')) : (isLight(p.kind) ? t('trial.off') : t('trial.dead'))}</p>
      {@render why(p.id)}
    {:else if found && found.b.device}
      {@const b = found.b}
      {@const on = trial.devices.find((d) => d.branch === b.id)?.on ?? false}
      {@const push = b.device === 'teleswitch' || b.device === 'timer'}
      <h2>{t('kind.device_' + b.device)}</h2>
      <p class="state" class:open={!on} role="status"><i aria-hidden="true">{on ? 'I' : '0'}</i>{on ? t('trial.deviceOn') : t('trial.deviceOff')}</p>
      <div class="acts">
        <button type="button" class="primary" onclick={() => onflip({ t: 'device', branch: b.id })}>{push ? t('trial.press') : on ? t('trial.openDevice') : t('trial.closeDevice')}</button>
      </div>
      {#if b.device === 'timer'}<p class="help">{t('trial.timerHelp', { s: timerSeconds })}</p>{/if}
    {:else}
      <p class="intro">{t('trial.intro')}</p>
    {/if}
  </div>
  <div class="pfoot">
    <p class="notice">{t('trial.notice')}</p>
    <button type="button" class="quiet" onclick={onreset}>{t('trial.reset')}</button>
  </div>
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
  h2::first-letter { text-transform: uppercase; }
  @keyframes slidein { from { transform: translateX(20px); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { aside.panel { animation: none; } }
  .pbody { flex: 1; min-height: 0; overflow-y: auto; padding: 16px 18px 20px; }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 4px; }
  .kind { font-size: var(--label); font-weight: 600; text-transform: uppercase; letter-spacing: .04em; color: var(--muted); }
  .stop { min-height: 32px; padding: 0 12px; font-size: 14px; }
  h2 { margin: 16px 0 4px; font-size: 17px; font-weight: 650; }
  .summary { margin: 0; font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  .sub, .help, .intro { margin: 8px 0 0; font-size: 14px; line-height: 1.45; color: var(--text-2); }
  .intro { margin-top: 16px; }
  /* Un état = un repère et un texte, jamais la seule couleur : « I » en marche, « 0 » à l'arrêt. */
  .state { display: flex; align-items: center; gap: 8px; margin: 12px 0 0; font-weight: 600; }
  .state i, .ways i {
    display: inline-grid; place-items: center; width: 22px; height: 22px; border-radius: 6px;
    font-style: normal; font-family: var(--mono); font-size: 14px; font-weight: 700;
    background: var(--accent); color: #fff;
  }
  .state.open i, .ways small i { background: transparent; color: var(--text); box-shadow: inset 0 0 0 1.5px var(--text); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .ways { list-style: none; margin: 12px 0 0; padding: 0; display: grid; gap: 4px; }
  .ways li { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 0; border-top: 1px solid var(--line); }
  .ways span { display: grid; gap: 2px; }
  .ways small { display: flex; align-items: center; gap: 6px; color: var(--text-2); }
  .ways small i { width: 18px; height: 18px; font-size: var(--label); }
  .why { margin-top: 16px; padding-top: 12px; border-top: 1px solid var(--line); }
  .why .k { font-size: 14px; font-weight: 600; color: var(--muted); }
  .why p { margin: 4px 0 8px; font-size: 14px; line-height: 1.45; }
  .pfoot { flex: none; padding: 12px 16px; border-top: 1px solid var(--line); display: grid; gap: 8px; }
  .notice { margin: 0; font-size: 14px; line-height: 1.4; color: var(--text-2); }
</style>
