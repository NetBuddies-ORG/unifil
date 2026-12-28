<script lang="ts">
  // Panneau de l'essai de l'installation (docs/adr/0052-essai-de-l-installation.md). Il prend la place de la fiche
  // tant que l'essai dure. Ce qui est sous tension, et pourquoi un élément est éteint, viennent du cœur
  // (`View.trial`) ; ici, seulement le texte et les boutons qui envoient un `Part`. Rien ne modifie le document.
  // Arrêter se fait par le bouton de la barre des vues, toujours au même endroit.
  import { tick } from 'svelte';
  import { t } from './i18n';
  import { locale } from './locale.svelte';
  import { amps, kohms, most, openedBy, share, strained, watts } from './trialText';
  import type { Cause, Fault, Flow, Hunt, Load, Offer, Part, Power, Target, View } from './types';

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
    /** La protection qui vient de se rouvrir aussitôt réarmée. */
    again: number | null;
    onflip: (part: Part) => void;
    onreset: () => void;
    onselect: (target: Target | null) => void;
  }
  let { view, trial, selected, diffName, board, timerSeconds, again, onflip, onreset, onselect }: Props = $props();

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
  const cutter = (c: Cause) => (c.t === 'breaker' || c.t === 'overload' || c.t === 'short' ? c.circuit : c.t === 'differential' || c.t === 'tested' || c.t === 'leak' ? c.id : null);
  /** Ce qui coupe une protection, si ce n'est pas elle-même. */
  const above = (id: number) => { const c = trial.cut.find((x) => x.id === id)?.cause; return c && cutter(c) !== id ? c : null; };
  const targetOf = (id: number): Target => ({ t: circuitOf(id) ? 'circuit' : 'differential', id });
  const openedText = (id: number) => { const o = openedBy(trial, id); return t(o.key, { n: o.n }); };
  const tripOf = (id: number) => trial.tripped.find((x) => x.id === id)?.by.t;
  /** Les leviers en bas, dans l'ordre du projet, et combien de circuits chacun coupe. */
  const cuts = $derived(trial.open.map((id) => {
    const c = circuitOf(id), others = trial.cut.filter((x) => cutter(x.cause) === id && x.id !== id && circuitOf(x.id)).length;
    return { id, name: c ? `${letter(id)} · ${c.name || t('target.circuit')}` : diffName(id),
      why: openedText(id) + (others ? ` · ${t(others > 1 ? 'trial.othersN' : 'trial.others', { n: others })}` : '') };
  }));

  /** Ce qui dépasse son calibre, l'arrivée d'abord. */
  const over = $derived(strained(trial));
  const flowOf = (id: number) => trial.flows.find((f) => f.id === id);
  const flowName = (f: Flow) => { const c = circuitOf(f.id); return f.id === 0 ? t('trial.supply') : c ? `${letter(f.id)} · ${c.name || t('target.circuit')}` : diffName(f.id); };
  const strainText = (f: Flow) => (f.strain === 'fine' ? '' : t(f.id === 0 ? 'trial.strain.supply' : circuitOf(f.id) ? `trial.strain.${f.strain}` : 'trial.strain.differential'));
  const ampsText = (f: Flow, x10 = most(f)) => t(f.rating_a ? 'trial.ampsOf' : 'trial.amps', { a: amps(x10, locale.code), max: f.rating_a });
  const threePhase = $derived(doc.network === 'tri230' || doc.network === 'tri400_n');
  const sources = $derived(doc.circuits.some((c) => c.branches.some((b) => b.items.some((p) => ['solar_panels', 'inverter', 'battery'].includes(p.kind)))));
  const pointOf = (id: number) => doc.circuits.flatMap((c) => c.branches).flatMap((b) => b.items).find((p) => p.id === id);
  /** Un appareil : la note écrite sur le schéma, sinon son genre, et combien d'identiques. */
  function loadName(l: Load): string {
    const p = l.point === null ? undefined : pointOf(l.point);
    return p ? (p.note || t('kind.' + p.kind)) + (p.quantity > 1 ? ` × ${p.quantity}` : '') : t('trial.plugged');
  }
  const lit = (l: Load) => l.point !== null && isLight(pointOf(l.point)?.kind ?? '');

  /** Les défauts qu'on peut simuler sur un circuit. */
  const FAULTS: { key: string; ma: number; fault: Fault | null }[] = [
    { key: 'none', ma: 0, fault: null }, { key: 'leak', ma: 15, fault: { t: 'leak', ma: 15 } },
    { key: 'leak', ma: 35, fault: { t: 'leak', ma: 35 } }, { key: 'short', ma: 0, fault: { t: 'short' } },
  ];
  const faultOf = (circuit: number) => trial.faults.find((f) => f.circuit === circuit)?.fault ?? null;
  const same = (a: Fault | null, b: Fault | null) => a?.t === b?.t && (a?.t !== 'leak' || b?.t !== 'leak' || a.ma === b.ma);
  const faultText = (f: Fault) => t('trial.fault.' + f.t, { n: f.t === 'leak' ? f.ma : 0 });

  const TOOLS = ['volts', 'amps', 'earth'] as const;
  let tool = $state<(typeof TOOLS)[number]>('volts');
  /** Ce que l'appareil de mesure affiche sur un circuit, et ce que cela veut dire. */
  function measure(id: number): { value: string; text: string } {
    const r = trial.readings.find((x) => x.circuit === id), f = flowOf(id);
    if (!r || !f) return { value: '', text: '' };
    if (tool === 'volts') return { value: `${r.volts}\u00a0V`, text: t(r.volts ? (r.phases ? 'trial.read.phases' : 'trial.read.neutral') : above(id) ? 'trial.read.noFeed' : 'trial.read.dead') };
    if (tool === 'amps') return { value: f.lines.map((l) => t('trial.amps', { a: amps(l.amps_x10, locale.code) })).join(' · '), text: t(f.lines.length > 1 ? 'trial.read.clamps' : 'trial.read.clamp') };
    if (!trial.open.includes(id)) return { value: '- - -', text: t('trial.read.cutFirst') };
    if (r.short) return { value: '0\u00a0Ω', text: t('trial.read.short') };
    return r.earth_ohm === null ? { value: t('trial.read.beyond'), text: t('trial.read.noFault') } : { value: `≈ ${kohms(r.earth_ohm, locale.code)}`, text: t('trial.read.leak') };
  }

  /** La panne à trouver : tant qu'elle l'est, aucun défaut ne se choisit, sinon les boutons donneraient la réponse. */
  const hunting = $derived(!!trial.hunt && trial.hunt.found === null);
  /** Repart d'un essai neuf avec cette situation ; le tirage de la panne se fait ici, le cœur n'a pas de hasard. */
  function play(o: Offer) {
    onflip({ t: 'situation', key: o.key, pick: Math.floor(Math.random() * 1000) });
    go(o.target === null ? null : { t: 'circuit', id: o.target });
  }

  let body = $state<HTMLElement | null>(null);
  let title = $state<HTMLElement | null>(null);
  /** Passe à un autre élément depuis le panneau : le bouton cliqué disparaît, le focus va au titre. */
  async function go(target: Target | null) {
    onselect(target);
    await tick();
    if (body) body.scrollTop = 0;
    title?.focus();
  }

  function causeText(c: Cause): string {
    switch (c.t) {
      case 'differential': return t('trial.cause.differential', { name: diffName(c.id) });
      case 'leak': return t('trial.cause.leak', { name: protectionName(c.id) });
      case 'short': return t('trial.cause.short', { letter: letter(c.circuit) });
      case 'tested': {
        const own = circuitOf(c.id);
        return t('trial.cause.tested', { name: own ? `${t('kind.rcbo').toLocaleLowerCase()} ${letter(own.id)}` : diffName(c.id) });
      }
      case 'breaker': return t('trial.cause.breaker', { letter: letter(c.circuit) });
      case 'overload': return t('trial.cause.overload', { letter: letter(c.circuit) });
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
      case 'leak':
      case 'tested': return circuitOf(c.id) ? { t: 'circuit', id: c.id } : { t: 'differential', id: c.id };
      case 'breaker':
      case 'short':
      case 'overload': return { t: 'circuit', id: c.circuit };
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

{#snippet current(f: Flow)}
  <ul class="lines">
    {#each f.lines as l (l.phase)}
      <li>
        {#if l.phase}<b>L{l.phase}</b>{/if}
        {#if f.rating_a}<i class={f.strain} aria-hidden="true"><s style="width: {share(f, l.amps_x10) * 100}%"></s></i>{/if}
        <span>{ampsText(f, l.amps_x10)}</span>
      </li>
    {/each}
  </ul>
  {#if f.strain !== 'fine'}<p class="strain" role="status"><i aria-hidden="true">!</i><span>{strainText(f)}{f.strain === 'trips' ? ' ' + t('trial.faster') : ''}</span></p>{/if}
{/snippet}

{#snippet toggle(l: Load)}
  <label class="load">
    <span>{loadName(l)}</span><em>{watts(l.watts, locale.code)}</em>
    <input type="checkbox" role="switch" checked={l.on} onchange={() => onflip(l.point === null ? { t: 'plug', circuit: l.circuit } : { t: 'load', point: l.point })} />
  </label>
{/snippet}

{#snippet protection(id: number, testable: boolean)}
  {@const open = trial.open.includes(id)}
  {@const up = above(id)}
  <p class="state" class:open={open || !!up} role="status"><i aria-hidden="true">{open ? '0' : 'I'}</i>{open ? openedText(id) : t(up ? 'trial.dead' : 'trial.live')}</p>
  {#if again === id && open}<p class="strain" role="status" data-again><i aria-hidden="true">!</i><span>{t('trial.again')}</span></p>{/if}
  <div class="acts">
    <button type="button" class="primary" data-flip onclick={() => onflip({ t: 'protection', id })}>{open ? t('trial.arm') : t('trial.cut')}</button>
    {#if testable}<button type="button" data-test disabled={open || !!up} onclick={() => onflip({ t: 'test', id })}>{t('trial.test')}</button>{/if}
  </div>
  {#if up}{@render upstream(up)}{/if}
  {#if open && tripOf(id) === 'short'}<p class="help">{t('trial.shortHelp')} {t('trial.cascade')}</p>
  {:else if open && tripOf(id) === 'leak'}<p class="help">{FAULTS.some((x) => x.ma === openedBy(trial, id).n) ? '' : t('trial.leakSum') + ' '}{t('trial.cascade')}</p>
  {:else if testable}<p class="help">{t('trial.testHelp')}</p>{/if}
  {@const l = trial.leaks.find((x) => x.id === id)}
  {#if l}
    <h3>{t('trial.leak')}</h3>
    <p class="leak" data-leak={l.ma}>{t('trial.leakOf', { n: l.ma, max: l.sensitivity_ma })}</p>
    <p class="help">{t(l.may_trip ? 'trial.leakMay' : 'trial.leakSmall')}{l.circuits > 1 ? ' ' + t('trial.leakSum') : ''}</p>
  {/if}
{/snippet}

{#snippet measures(id: number)}
  {@const m = measure(id)}
  {@const now = faultOf(id)}
  <h3>{t('trial.measures')}</h3>
  <p class="screen" role="status" data-reading={tool}>{m.value}</p>
  <div class="picks three" role="group" aria-label={t('trial.measures')}>
    {#each TOOLS as k (k)}<button type="button" data-tool={k} aria-pressed={tool === k} onclick={() => (tool = k)}>{t('trial.tool.' + k)}</button>{/each}
  </div>
  <p class="help"><b>{t('trial.with.' + tool)}</b> {m.text}</p>
  {#if !hunting}
  <h3>{t('trial.faultTitle')}</h3>
  <div class="picks" role="group" aria-label={t('trial.faultTitle')}>
    {#each FAULTS as f, i (i)}<button type="button" data-fault={i} aria-pressed={same(now, f.fault)} onclick={() => onflip({ t: 'fault', circuit: id, fault: f.fault })}>{t('trial.fault.' + f.key, { n: f.ma })}</button>{/each}
  </div>
  {/if}
  <p class="danger"><i aria-hidden="true">!</i><span>{t('trial.danger')}</span></p>
{/snippet}

{#snippet hunt(h: Hunt)}
  <div class="hunt" role="status" data-hunt={h.found === null ? 'looking' : 'found'}>
    {#if h.found === null}
      <b>{t('trial.huntTitle')}</b>
      <p>{t('trial.huntHow', { name: diffName(h.differential) })}</p>
    {:else}
      <b>{t('trial.huntFound', { letter: letter(h.found) })}</b>
      <p>{t('trial.huntWell')}</p>
    {/if}
  </div>
{/snippet}

<aside class="panel" aria-label={t('trial.title')}>
  <header>
    <h2 tabindex="-1" bind:this={title}>{heading ?? t('trial.title')}</h2>
    {#if heading}<button type="button" class="quiet" data-all onclick={() => go(null)}>{t('trial.all')}</button>{/if}
  </header>
  <div class="pbody" bind:this={body}>
    {#if trial.hunt}{@render hunt(trial.hunt)}{/if}
    {#if selected?.t === 'differential' && heading}
      {@const f = flowOf(selected.id)}
      {@render protection(selected.id, true)}
      {#if f}
        <h3>{t('trial.current')}</h3>
        {@render current(f)}
        {#if threePhase}<p class="help">{t('trial.phases')}</p>{/if}
      {/if}
    {:else if selected?.t === 'circuit' && heading}
      {@const id = selected.id}
      {@const f = flowOf(id)}
      {@const loads = trial.loads.filter((l) => l.circuit === id)}
      {@const lights = loads.filter(lit)}
      {@const own = loads.filter((l) => !lit(l))}
      {@render protection(id, !!circuitOf(id)?.rcd)}
      {#if f}
        <h3>{t('trial.current')}</h3>
        {@render current(f)}
      {/if}
      {#if !doc.boards.some((b) => b.feed === id)}
        <h3>{t('trial.loads')}</h3>
        {#each own as l (l.point)}{@render toggle(l)}{/each}
        {#if lights.length}<p class="load"><span>{t('trial.lights')}</span><em>{watts(lights.reduce((a, l) => a + l.draws, 0), locale.code)}</em></p>{/if}
        <p class="help">{t(loads.length ? 'trial.usual' : 'trial.noLoad')}</p>
      {/if}
      {@render measures(id)}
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
      {@const l = trial.loads.find((x) => x.point === p.id)}
      {#if l && !lit(l)}{@render toggle(l)}<p class="help">{t('trial.usual')}</p>{/if}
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
      {#if trial.supply}
        <h3>{t('trial.supplyTitle')}</h3>
        {@render current(trial.supply)}
        {#if threePhase}<p class="help">{t('trial.phases')}</p>{/if}
        {#if sources}<p class="help">{t('trial.noSource')}</p>{/if}
      {/if}
      {#if over.some((f) => f.id)}
        <h3>{t('trial.over')}</h3>
        <ul class="cuts">
          {#each over.filter((f) => f.id) as f (f.id)}
            <li><button type="button" data-over onclick={() => go(targetOf(f.id))}><i class="bang" aria-hidden="true">!</i><span><b>{flowName(f)}</b><small>{ampsText(f)}</small></span></button></li>
          {/each}
        </ul>
      {/if}
      {#if trial.faults.length}
        <h3>{t('trial.faults')}</h3>
        <ul class="cuts">
          {#each trial.faults as f (f.circuit)}
            <li><button type="button" data-faulty onclick={() => go({ t: 'circuit', id: f.circuit })}><i class="bang" aria-hidden="true">!</i><span><b>{letter(f.circuit)} · {circuitOf(f.circuit)?.name || t('target.circuit')}</b><small>{faultText(f.fault)}</small></span></button></li>
          {/each}
        </ul>
      {/if}
      {#if cuts.length}
        <h3>{t('trial.cuts')}</h3>
        <ul class="cuts">
          {#each cuts as c (c.id)}
            <li><button type="button" onclick={() => go(targetOf(c.id))}><i aria-hidden="true">0</i><span><b>{c.name}</b><small>{c.why}</small></span></button></li>
          {/each}
        </ul>
      {/if}
      {#if trial.situations.length}
        <h3>{t('trial.situations')}</h3>
        <ul class="sits">
          {#each trial.situations as o (o.key)}
            <li><button type="button" data-situation={o.key} onclick={() => play(o)}><span><b>{t(`trial.situation.${o.key}`)}</b><small>{o.target === null ? t(`trial.situation.${o.key}.sub`) : `${letter(o.target)} · ${circuitOf(o.target)?.name || t('target.circuit')}`}</small></span><i class="go" aria-hidden="true">›</i></button></li>
          {/each}
        </ul>
      {/if}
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
    container: trial / size;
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
  :is(.cuts, .sits) { list-style: none; margin: 8px -10px 0; padding: 0; }
  :is(.cuts, .sits) button { width: 100%; min-height: 52px; display: flex; align-items: center; gap: 12px; padding: 6px 10px; border-color: transparent; background: transparent; text-align: left; white-space: normal; }
  :is(.cuts, .sits) button:hover { background: var(--hover); }
  :is(.cuts, .sits) span { display: grid; min-width: 0; }
  :is(.cuts, .sits) b { font-weight: 600; overflow-wrap: anywhere; }
  :is(.cuts, .sits) b::first-letter { text-transform: uppercase; }
  :is(.cuts, .sits) small { font-size: 14px; font-weight: 400; color: var(--text-2); }
  .lines { list-style: none; margin: 8px 0 0; padding: 0; display: grid; gap: 6px; }
  .lines li { display: flex; align-items: center; gap: 10px; font-size: 14px; font-variant-numeric: tabular-nums; }
  .lines b { flex: none; width: 22px; font-weight: 600; }
  .lines i { flex: 1; height: 8px; border-radius: 4px; overflow: hidden; background: #e6e6e2; box-shadow: inset 0 0 0 1px var(--faint); }
  .lines s { display: block; height: 100%; background: var(--accent); transition: width .2s var(--ease); }
  .lines .slight s, .lines .over s { background: var(--warn-dot); }
  .lines .trips s { background: var(--err); }
  .lines span { flex: none; min-width: 112px; text-align: right; }
  .leak { margin: 8px 0 0; font-size: 15px; font-variant-numeric: tabular-nums; }
  .screen { margin: 10px 0 8px; padding: 10px 14px; border-radius: var(--radius); background: #dfe6da; box-shadow: inset 0 0 0 1px var(--faint); color: #0c0d10; font-size: 22px; font-weight: 600; text-align: right; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .picks { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 8px; }
  .picks.three { grid-template-columns: repeat(3, 1fr); }
  .picks button { min-height: 44px; min-width: 0; padding: 4px 8px; white-space: normal; font-size: 14px; line-height: 1.25; }
  .picks button[aria-pressed='true'] { background: var(--accent); border-color: var(--accent); color: #fff; }
  .strain, .danger { display: flex; gap: 10px; margin: 10px 0 0; font-size: 14px; line-height: 1.45; }
  .strain i, .danger i, .cuts i.bang {
    flex: none; display: inline-grid; place-items: center; width: 22px; height: 22px; border-radius: 6px;
    font-style: normal; font-size: 14px; font-weight: 700; color: var(--err); background: var(--err-bg); box-shadow: inset 0 0 0 1.5px var(--err);
  }
  .load { display: flex; align-items: center; gap: 10px; min-height: 44px; margin: 0; font-size: 15px; }
  label.load { cursor: pointer; }
  .load span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .load em { flex: none; font-style: normal; font-size: 14px; color: var(--text-2); font-variant-numeric: tabular-nums; }
  p.load { padding-right: 48px; }
  .load input {
    flex: none; appearance: none; position: relative; width: 38px; height: 22px; min-height: 0; margin: 0; padding: 0; border: 0; border-radius: 11px;
    background: #6f7480; cursor: pointer; transition: background .15s;
  }
  .load input::after { content: ''; position: absolute; left: 3px; top: 3px; width: 16px; height: 16px; border-radius: 50%; background: #fff; transition: transform .15s var(--ease); }
  .load input:checked { background: var(--accent); }
  .load input:checked::after { transform: translateX(16px); }
  @media (prefers-reduced-motion: reduce) { .lines s, .load input, .load input::after { transition: none; } }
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
  .sits i.go { margin-left: auto; font-style: normal; font-size: 20px; color: var(--text-2); }
  .hunt { margin: 0 0 16px; padding: 12px 14px; border-radius: var(--radius); background: var(--accent-bg); font-size: 14px; line-height: 1.45; }
  .hunt b { font-size: 15px; }
  .hunt p { margin: 4px 0 0; }
  .pfoot { flex: none; margin: 0; padding: 12px 18px; border-top: 1px solid var(--line); font-size: 14px; line-height: 1.4; color: var(--text-2); }
  /* Texte agrandi, ou fenêtre basse : la hauteur va au contenu. */
  @container trial (max-height: 360px) {
    header { min-height: 44px; padding-block: 2px; }
    .pbody { padding-block: 10px 12px; }
    .pfoot { padding-block: 6px; line-height: 1.25; }
  }
</style>
