<script lang="ts">
  // Écran « Installation » du prototype : l'unifilaire dessiné par le cœur, les boutons + pour ajouter,
  // un panneau de réglages et la vérification. Même code sur le desktop et sur le web.
  import { onMount } from 'svelte';
  import { createBridge, FileError, type CoreBridge, type Project as OpenProject } from './lib/bridge';
  import { dictionary, t } from './lib/i18n';
  import { drawings, layingIcon, symbolSvg } from './lib/symbols.svelte';
  import Library from './lib/Library.svelte';
  import Project from './lib/Project.svelte';
  import Dossier from './lib/Dossier.svelte';
  import Unifilaire from './lib/Unifilaire.svelte';
  import type { Command, Kind, Network, Reply, Target, View } from './lib/types';

  const BREAKERS = [10, 16, 20, 25, 32, 40];
  const SECTIONS = [15, 25, 40, 60, 100];
  const SENSITIVITIES = [30, 100, 300];
  const RATINGS = [25, 40, 63];
  const NETWORKS: Network[] = ['mono230', 'tri230', 'tri400_n'];
  const CATEGORIES = ['sockets', 'lighting', 'kitchen', 'heating', 'energy', 'other'];

  const STEPS = ['project', 'installation', 'dossier'] as const;
  let step = $state<(typeof STEPS)[number]>('installation');
  let bridge = $state<CoreBridge | null>(null);
  let view = $state<View | null>(null);
  let message = $state('');
  let selected = $state<Target | null>(null);
  let popover = $state<{ target: Target; x: number; y: number } | null>(null);
  // Glisser un symbole depuis la bibliothèque : `over` est l'endroit du schéma où il se brancherait.
  let drag = $state<{ key: string; x0: number; y0: number; x: number; y: number; active: boolean; over: Target | null } | null>(null);
  // Vue du schéma : position et zoom, comme dans les outils de dessin.
  let cam = $state<{ x: number; y: number; k: number } | null>(null);
  let viewport = $state<HTMLElement | null>(null);
  let pan: { x: number; y: number; cx: number; cy: number; moved: boolean } | null = null;
  let spaceHeld = false;
  let swallowClick = false;
  // Fichier du projet (desktop) : enregistré peu après chaque changement, sans jamais poser de question (docs/04-ux.md).
  let fileName = $state<string | null>(null);
  let saveFailed = $state(false);
  let saving = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  const SAVE_DELAY_MS = 400;

  // La date vient de l'enveloppe : le cœur n'a pas d'horloge.
  const today = () => new Date().toISOString().slice(0, 10);
  const defaultName = () => t('file.defaultName', { date: today() });

  // PDF du dossier : produit par le cœur, enregistré par l'enveloppe.
  let pdfBusy = $state(false);
  let pdfNotice = $state('');

  onMount(async () => {
    bridge = await createBridge();
    // Le cœur écrit le dossier imprimé avec nos traductions : il ne contient aucun texte lui-même.
    await bridge.send({ op: 'texts', texts: dictionary() });
    try {
      show(await bridge.start(today(), defaultName()));
    } catch (e) {
      // Le dossier Documents est introuvable : on travaille quand même, sans fichier.
      message = fileError(e);
      view = (await bridge.send({ op: 'get' })).view;
    }
    if (!view!.document.meta.date) await run({ type: 'set_meta', field: 'date', value: today() });
  });

  const errorText = (reply: Reply) =>
    reply.ok ? '' : reply.error?.code === 'circuit_limit' ? t('error.circuit_limit', { max: reply.error.max ?? 0 }) : t('error.' + (reply.error?.code ?? 'generic'));
  const fileError = (e: unknown) => t('error.' + (e instanceof FileError ? e.code : 'generic'));

  async function send(request: Parameters<CoreBridge['send']>[0]) {
    if (!bridge) return false;
    const reply = await bridge.send(request);
    view = reply.view;
    message = errorText(reply);
    if (bridge.target === 'desktop' && reply.view.dirty) {
      clearTimeout(saveTimer);
      saveTimer = setTimeout(flush, SAVE_DELAY_MS);
    }
    return reply.ok;
  }
  const run = (command: Command) => send({ op: 'apply', command });

  function show(project: OpenProject) {
    view = project.reply.view;
    fileName = project.name;
    message = errorText(project.reply);
  }

  /** Écrit tout de suite ce qui attend d'être enregistré (desktop). */
  async function flush() {
    clearTimeout(saveTimer);
    if (!bridge || bridge.target !== 'desktop' || !view?.dirty) return;
    saving = true;
    try {
      const project = await bridge.save();
      view = project.reply.view;
      fileName = project.name;
      saveFailed = false;
    } catch (e) {
      saveFailed = true;
      message = fileError(e);
    } finally {
      saving = false;
    }
  }

  /** Nouveau, ouvrir, enregistrer une copie : le projet en cours est d'abord écrit dans son fichier. */
  async function fileAction(action: (b: CoreBridge) => Promise<OpenProject | null>, then?: () => void) {
    if (!bridge) return;
    await flush();
    try {
      const project = await action(bridge);
      if (!project) return;
      show(project);
      if (project.reply.ok) {
        saveFailed = false;
        selected = null;
        popover = null;
        cam = null;
        then?.();
      }
    } catch (e) {
      message = fileError(e);
    }
  }
  const newProject = () => fileAction((b) => b.newProject!(today(), defaultName()), () => (step = 'project'));
  const openProject = () => fileAction((b) => b.open());
  const saveCopy = () => fileAction((b) => b.saveAs(fileName ?? (doc?.meta.address || defaultName())));
  const fileStatus = $derived(
    bridge?.target === 'web' ? t('file.browser') : saveFailed ? t('file.failed') : saving || view?.dirty ? t('file.saving') : t('file.saved'),
  );

  // Les dessins des symboles viennent du cœur avec la vue ; ils ne changent pas, une fois suffit.
  $effect(() => { if (view && !Object.keys(drawings.map).length) drawings.map = view.symbols; });

  async function exportPdf() {
    if (!bridge || pdfBusy) return;
    pdfBusy = true;
    pdfNotice = '';
    message = '';
    try {
      const name = await bridge.exportPdf(fileName ?? (doc?.meta.address || defaultName()));
      if (name) pdfNotice = t('dossier.pdfSaved', { name });
    } catch (e) {
      message = fileError(e);
    } finally {
      pdfBusy = false;
    }
  }

  const doc = $derived(view?.document ?? null);
  const selCircuit = $derived(selected?.t === 'circuit' && doc ? doc.circuits.find((c) => c.id === selected!.id) ?? null : null);
  const selDiff = $derived(selected?.t === 'differential' && doc ? doc.differentials.find((d) => d.id === selected!.id) ?? null : null);
  const selPoint = $derived.by(() => {
    if (selected?.t !== 'point' || !doc) return null;
    for (const c of doc.circuits) { const p = c.points.find((x) => x.id === selected!.id); if (p) return { c, p }; }
    return null;
  });
  const kindOf = (key: string): Kind | undefined => view?.catalog.find((k) => k.key === key);
  const letterOf = (id: number | null) => (view && id !== null ? view.labels.circuits[String(id)] ?? '' : '');
  const section = (x10: number) => String(x10 / 10).replace('.', ',') + ' mm²';

  // Ce qui se branche à l'endroit d'un « + » : la même logique que dans la maquette.
  const popDiff = $derived(popover?.target.t === 'differential' && doc ? doc.differentials.find((d) => d.id === popover!.target.id) ?? null : null);

  // Ce qui se branche où : un différentiel après le compteur ou sous un différentiel de tête,
  // un circuit sous un différentiel, tout le reste dans un circuit.
  function accepts(target: Target, key: string): boolean {
    if (!doc) return false;
    if (key === 'differential') return target.t === 'meter' || (target.t === 'differential' && doc.differentials.find((d) => d.id === target.id)?.parent === null);
    if (key === 'circuit') return target.t === 'differential';
    if (key === 'surge_arrester') return target.t === 'meter';
    if (key.startsWith('control_') || key.startsWith('device_')) {
      if (target.t !== 'point') return false;
      const p = doc.circuits.flatMap((c) => c.points).find((x) => x.id === target.id);
      const light = !!p && !!kindOf(p.kind)?.light;
      if (key.startsWith('control_')) return light;
      return !!p && (light || !view!.devices.find((d) => 'device_' + d.key === key)?.light_only);
    }
    return target.t === 'circuit';
  }
  // Remonte de l'endroit visé vers son circuit puis son différentiel : lâcher une prise sur une prise l'ajoute à son circuit.
  function resolve(target: Target | null, key: string): Target | null {
    if (key === 'surge_arrester') return { t: 'meter', id: 0 }; // il protège tout le tableau : où qu'on le lâche
    if (!target || !doc) return null;
    const chain: Target[] = [target];
    if (target.t === 'point') {
      const c = doc.circuits.find((x) => x.points.some((p) => p.id === target.id));
      if (c) chain.push({ t: 'circuit', id: c.id });
    }
    const circuit = chain.find((x) => x.t === 'circuit');
    const owner = circuit ? doc.circuits.find((x) => x.id === circuit.id) : undefined;
    if (owner) chain.push({ t: 'differential', id: owner.differential });
    return chain.find((x) => accepts(x, key)) ?? null;
  }
  function where(key: string) {
    if (key === 'differential' || key === 'circuit') return t('where.' + key);
    if (key.startsWith('control_')) return t('where.control');
    if (key.startsWith('device_')) return t(view?.devices.find((d) => 'device_' + d.key === key)?.light_only ? 'where.deviceLight' : 'where.device');
    return t('where.point');
  }

  async function addTo(target: Target, key: string) {
    if (!doc) return;
    popover = null;
    if (key === 'differential') {
      const before = new Set(doc.differentials.map((d) => d.id));
      if (await run({ type: 'add_differential', parent: target.t === 'differential' ? target.id : null })) {
        const added = view!.document.differentials.find((d) => !before.has(d.id));
        if (added) selected = { t: 'differential', id: added.id };
      }
    } else if (key === 'circuit') {
      const before = new Set(doc.circuits.map((c) => c.id));
      if (await run({ type: 'add_circuit', differential: target.id })) {
        const added = view!.document.circuits.find((c) => !before.has(c.id));
        if (added) selected = { t: 'circuit', id: added.id };
      }
    } else if (key === 'surge_arrester') {
      await run({ type: 'set_surge', on: true });
      selected = { t: 'surge', id: 0 };
    } else if (key.startsWith('control_')) {
      await run({ type: 'set_control', point: target.id, control: key.slice('control_'.length) });
      selected = target;
    } else if (key.startsWith('device_')) {
      await run({ type: 'set_device', point: target.id, device: key.slice('device_'.length) });
      selected = target;
    } else {
      await run({ type: 'add_point', circuit: target.id, kind: key });
      selected = { t: 'circuit', id: target.id };
    }
  }
  const addHere = (key: string) => { if (popover) addTo(popover.target, key); };

  // Clic dans la bibliothèque : ajoute à l'endroit sélectionné s'il convient, sinon explique où le symbole se branche.
  function pick(key: string) {
    if (swallowClick) return;
    const target = resolve(selected, key);
    if (target) addTo(target, key); else message = where(key);
  }

  function targetAt(x: number, y: number): Target | null {
    const el = document.elementFromPoint(x, y)?.closest('[data-t]') as HTMLElement | SVGElement | null;
    return el && viewport?.contains(el) ? { t: el.dataset.t as Target['t'], id: Number(el.dataset.id) } : null;
  }

  // --- vue : zoom et déplacement
  function fit() {
    if (!viewport || !view) return;
    const { width: w, height: h } = view.scene;
    const k = Math.max(0.25, Math.min(1, (viewport.clientWidth - 48) / w, (viewport.clientHeight - 96) / h));
    cam = { k, x: Math.max(24, (viewport.clientWidth - w * k) / 2), y: 24 };
  }
  function zoomAt(factor: number, cx?: number, cy?: number) {
    if (!viewport || !cam) return;
    const r = viewport.getBoundingClientRect();
    const px = (cx ?? r.left + r.width / 2) - r.left, py = (cy ?? r.top + r.height / 2) - r.top;
    const k = Math.max(0.25, Math.min(3, cam.k * factor));
    cam = { k, x: px - (px - cam.x) * k / cam.k, y: py - (py - cam.y) * k / cam.k };
  }
  $effect(() => { if (viewport && view && !cam) fit(); });
  $effect(() => { if (step !== 'installation') { cam = null; popover = null; drag = null; } });
  $effect(() => {
    // La molette doit pouvoir empêcher le défilement de la page : écouteur non passif.
    const el = viewport; if (!el) return;
    const onwheel = (e: WheelEvent) => {
      if (!cam) return;
      e.preventDefault();
      popover = null;
      if (e.ctrlKey || e.metaKey) zoomAt(Math.exp(-e.deltaY * 0.002), e.clientX, e.clientY);
      else cam = { ...cam, x: cam.x - (e.shiftKey ? e.deltaY : e.deltaX), y: cam.y - (e.shiftKey ? 0 : e.deltaY) };
    };
    el.addEventListener('wheel', onwheel, { passive: false });
    return () => el.removeEventListener('wheel', onwheel);
  });

  function viewportDown(e: PointerEvent) {
    if (!cam) return;
    const onElement = (e.target as Element).closest('[data-t], .zoom');
    if (e.button === 1 || (e.button === 0 && (spaceHeld || e.ctrlKey || !onElement))) {
      pan = { x: e.clientX, y: e.clientY, cx: cam.x, cy: cam.y, moved: false };
      e.preventDefault();
    }
  }
  function pointerMove(e: PointerEvent) {
    if (pan && cam) {
      const dx = e.clientX - pan.x, dy = e.clientY - pan.y;
      if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
      if (pan.moved) cam = { ...cam, x: pan.cx + dx, y: pan.cy + dy };
      return;
    }
    if (!drag) return;
    const active = drag.active || Math.hypot(e.clientX - drag.x0, e.clientY - drag.y0) >= 6;
    if (active && !drag.active) popover = null;
    drag = { ...drag, x: e.clientX, y: e.clientY, active, over: active ? resolve(targetAt(e.clientX, e.clientY), drag.key) : null };
  }
  function pointerUp(e: PointerEvent) {
    if (pan) {
      if (pan.moved) { swallowClick = true; setTimeout(() => (swallowClick = false), 0); }
      pan = null;
      return;
    }
    if (!drag) return;
    const d = drag;
    drag = null;
    if (!d.active) return; // simple clic : géré par `pick`
    swallowClick = true; setTimeout(() => (swallowClick = false), 0);
    const inside = viewport?.contains(document.elementFromPoint(e.clientX, e.clientY));
    const target = d.over ?? (inside ? resolve(null, d.key) : null);
    if (target) addTo(target, d.key); else if (inside) message = where(d.key);
  }

  async function remove(command: Command) {
    if (await run(command)) selected = null;
  }

  const typing = (e: KeyboardEvent) => /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName);
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') { popover = null; drag = null; return; }
    // Raccourcis habituels, jamais nécessaires : Ctrl/Cmd + S enregistre (télécharge sur le web), Ctrl/Cmd + O ouvre.
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 's' || e.key === 'o')) {
      e.preventDefault();
      if (e.key === 'o') openProject();
      else if (bridge?.target === 'desktop') flush();
      else saveCopy();
      return;
    }
    if (typing(e)) return;
    if (e.code === 'Space') { spaceHeld = true; e.preventDefault(); }
    if (e.shiftKey && e.code === 'Digit1') fit();
  }
  function onkeyup(e: KeyboardEvent) {
    if (e.code === 'Space') spaceHeld = false;
  }
</script>

<svelte:window onkeydown={onkey} onkeyup={onkeyup} onpointermove={pointerMove} onpointerup={pointerUp} />

{#snippet tile(key: string, perBox = 1)}
  <button class="tile" onclick={() => addHere(key)}>
    <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key, perBox)}</g></svg>
    <span>{t('kind.' + key)}</span>
  </button>
{/snippet}

<header class="bar">
  <strong>{t('app.title')}</strong><span class="muted">{t('app.prototype')}</span>
  {#if bridge}<span class="target">{t('target.' + bridge.target)}</span>{/if}
  {#if bridge && view}
    <button class="quiet file" title={t('file.show')} onclick={() => (step = 'project')}>
      {#if fileName}<span class="fname">{fileName}</span>{/if}<span class:failed={saveFailed}>{fileStatus}</span>
    </button>
  {/if}
  <nav class="steps">
    {#each STEPS as name, i}
      <button class:on={step === name} aria-current={step === name ? 'step' : undefined} onclick={() => (step = name)}><span class="n">{i + 1}</span>{t('step.' + name)}{#if name === 'installation' && view?.findings.length}<span class="badge">{view.findings.length}</span>{/if}</button>
    {/each}
  </nav>
  <button disabled={!view?.can_undo} onclick={() => send({ op: 'undo' })}>↶ {t('action.undo')}</button>
  <button disabled={!view?.can_redo} onclick={() => send({ op: 'redo' })}>↷ {t('action.redo')}</button>
</header>

{#if !view || !doc}
  <p class="loading">{t('loading')}</p>
{:else if step === 'project'}
  <Project meta={doc.meta} {run} onnext={() => (step = 'installation')} target={bridge!.target} {fileName} {message}
    onnew={bridge?.newProject ? newProject : null} onopen={openProject} onsavecopy={saveCopy} />
{:else if step === 'dossier'}
  <Dossier {view} busy={pdfBusy} notice={pdfNotice} {message} onpdf={exportPdf}
    onpaper={(a3) => { pdfNotice = ''; run({ type: 'set_paper', a3 }); }} onfix={() => (step = 'installation')} />
{:else}
  <main>
    <aside class="lib">
      <Library catalog={view.catalog} controls={view.controls} devices={view.devices} onpick={pick} ondragstart={(key, e) => { drag = { key, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, over: null }; }} />
    </aside>

    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <section class="canvas" class:dragging={drag?.active} bind:this={viewport} onpointerdown={viewportDown}
      onclick={(e) => { if (swallowClick) return; if (!(e.target as Element).closest('[data-t], .zoom')) { selected = null; popover = null; } }}>
      {#if cam}
        <div class="sheet" style="transform: translate({cam.x}px, {cam.y}px) scale({cam.k})">
          <Unifilaire scene={view.scene} {selected} droppable={drag?.active ? (target) => accepts(target, drag!.key) : null} over={drag?.over ?? null}
            onselect={(target) => { if (swallowClick) return; selected = target; popover = null; }}
            onplus={(target, x, y) => { if (swallowClick) return; selected = target; popover = { target, x, y }; }} />
        </div>
        <div class="zoom">
          <button title={t('zoom.out')} aria-label={t('zoom.out')} onclick={() => zoomAt(0.8)}>−</button>
          <button title={t('zoom.reset')} onclick={() => zoomAt(1 / cam!.k)}>{Math.round(cam.k * 100)} %</button>
          <button title={t('zoom.in')} aria-label={t('zoom.in')} onclick={() => zoomAt(1.25)}>+</button>
          <button title={t('zoom.fitTitle')} onclick={fit}>{t('zoom.fit')}</button>
        </div>
      {/if}
      {#if message}<p class="msg" role="alert">{message}</p>{/if}
      <p class="viewhint">{t('view.hint')}</p>
    </section>

    <aside class="panel">
      {#if selected?.t === 'meter'}
        <h2>{t('target.meter')}</h2>
        <label class="f">{t('network.label')}
          <select value={doc.network} onchange={(e) => run({ type: 'set_network', network: e.currentTarget.value as Network })}>
            {#each NETWORKS as n}<option value={n}>{t('network.' + n)}</option>{/each}
          </select>
        </label>
        <label class="chk"><input type="checkbox" checked={doc.surge} onchange={(e) => run({ type: 'set_surge', on: e.currentTarget.checked })} /> {t('surge.add')}</label>
      {:else if selected?.t === 'surge' && doc.surge}
        <h2>{t('target.surge')}</h2>
        <p class="muted">{t('surge.where')}</p>
        <p class="muted">{t('point.legend')}</p>
        <button class="danger" onclick={() => remove({ type: 'set_surge', on: false })}>{t('action.remove')}</button>
      {:else if selDiff}
        {@const d = selDiff}
        <h2>{t('target.differential')}</h2>
        <p class="muted">{d.parent === null ? t('differential.head') : t('differential.child')}</p>
        <label class="f">{t('differential.sensitivity')}
          <select value={d.sensitivity_ma} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: +e.currentTarget.value, kind: d.kind, rating_a: d.rating_a })}>
            {#each SENSITIVITIES as s}<option value={s}>{s} mA</option>{/each}
          </select>
        </label>
        <label class="f">{t('differential.type')}
          <select value={d.kind} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: e.currentTarget.value as 'A' | 'B', rating_a: d.rating_a })}>
            <option value="A">Type A</option><option value="B">Type B</option>
          </select>
        </label>
        <label class="f">{t('differential.rating')}
          <select value={d.rating_a} onchange={(e) => run({ type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: d.kind, rating_a: +e.currentTarget.value })}>
            {#each RATINGS as a}<option value={a}>{a} A</option>{/each}
          </select>
        </label>
        <button class="danger" onclick={() => remove({ type: 'remove_differential', differential: d.id })}>{t('action.remove')}</button>
      {:else if selCircuit}
        {@const c = selCircuit}
        <h2>{t('circuit.title', { letter: letterOf(c.id) })}</h2>
        <label class="f">{t('circuit.name')}
          <input value={c.name} onchange={(e) => run({ type: 'rename_circuit', circuit: c.id, name: e.currentTarget.value })} />
        </label>
        <label class="f">{t('circuit.breaker')}
          <select value={c.breaker_a} onchange={(e) => run({ type: 'set_breaker', circuit: c.id, amps: +e.currentTarget.value })}>
            {#each BREAKERS as a}<option value={a}>{a} A</option>{/each}
          </select>
        </label>
        <label class="f">{t('circuit.section')}
          <select value={c.section_x10} onchange={(e) => run({ type: 'set_section', circuit: c.id, section_x10: +e.currentTarget.value })}>
            {#each SECTIONS as s}<option value={s}>{section(s)}</option>{/each}
          </select>
        </label>
        <label class="f">{t('circuit.cable')}
          <select value={c.cable} onchange={(e) => run({ type: 'set_cable', circuit: c.id, cable: e.currentTarget.value })}>
            {#each view.cables as cable}<option value={cable}>{t('cable.' + cable)}</option>{/each}
          </select>
        </label>
        <div class="f">{t('circuit.laying')}
          <div class="layings">
            {#each view.layings as l (l.key)}
              <button class:on={c.laying === l.key} aria-pressed={c.laying === l.key} onclick={() => run({ type: 'set_laying', circuit: c.id, laying: l.key })}>
                <svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html layingIcon(l.key)}</g></svg><span>{t('laying.' + l.key)}</span>
              </button>
            {/each}
          </div>
        </div>
        {#if doc.network !== 'mono230'}
          <label class="chk"><input type="checkbox" checked={c.three_phase} onchange={(e) => run({ type: 'set_three_phase', circuit: c.id, on: e.currentTarget.checked })} /> {t('circuit.threePhase')}</label>
        {/if}
        <button class="danger" onclick={() => remove({ type: 'remove_circuit', circuit: c.id })}>{t('action.remove')}</button>
      {:else if selPoint}
        {@const p = selPoint.p}
        <h2>{view.labels.points[String(p.id)]} · {t('kind.' + p.kind)}</h2>
        <p class="muted">{t('circuit.title', { letter: letterOf(selPoint.c.id) })}</p>
        {#if kindOf(p.kind)?.socket}
          <label class="f">{t('point.perBox')}
            <select value={p.per_box} onchange={(e) => run({ type: 'set_per_box', point: p.id, per_box: +e.currentTarget.value })}>
              {#each [1, 2, 3, 4] as n}<option value={n}>{t('point.perBox.' + n)}</option>{/each}
            </select>
          </label>
        {/if}
        {#if !kindOf(p.kind)?.dedicated}
          <label class="f">{kindOf(p.kind)?.socket ? t('point.boxes') : t('point.quantity')}
            <select value={p.quantity} onchange={(e) => run({ type: 'set_quantity', point: p.id, quantity: +e.currentTarget.value })}>
              {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}<option value={n}>x{n}</option>{/each}
            </select>
          </label>
          {#if p.quantity > 1}
            <label class="chk"><input type="checkbox" checked={p.side_by_side} onchange={(e) => run({ type: 'set_side_by_side', point: p.id, on: e.currentTarget.checked })} /> {t('point.sideBySide')}</label>
          {/if}
        {/if}
        {#if kindOf(p.kind)?.light}
          <label class="f">{t('point.control')}
            <select value={p.control ?? ''} onchange={(e) => run({ type: 'set_control', point: p.id, control: e.currentTarget.value || null })}>
              <option value="">{t('point.noControl')}</option>
              {#each view.controls as k}<option value={k.key}>{t('kind.control_' + k.key)}</option>{/each}
            </select>
          </label>
          {#if p.control === 'pushbutton'}
            <label class="f">{t('point.buttons')}
              <select value={p.buttons} onchange={(e) => run({ type: 'set_buttons', point: p.id, buttons: +e.currentTarget.value })}>
                {#each [1, 2, 3, 4, 5, 6] as n}<option value={n}>{n}</option>{/each}
              </select>
            </label>
          {/if}
        {/if}
        <label class="f">{t('point.device')}
          <select value={p.device ?? ''} onchange={(e) => run({ type: 'set_device', point: p.id, device: e.currentTarget.value || null })}>
            <option value="">{t('point.noDevice')}</option>
            {#each view.devices.filter((d) => !d.light_only || kindOf(p.kind)?.light) as d}<option value={d.key}>{t('kind.device_' + d.key)}</option>{/each}
          </select>
        </label>
        {#if kindOf(p.kind)?.official === null || (p.device && view.devices.find((d) => d.key === p.device)?.official === null)}<p class="muted">{t('point.legend')}</p>{/if}
        <button class="danger" onclick={() => remove({ type: 'remove_point', point: p.id })}>{t('action.remove')}</button>
      {:else}
        <h2>{t('panel.none')}</h2>
        <p class="muted">{t('panel.noneHint')}</p>
      {/if}

      <h2 class="sep">{t('findings.title')}</h2>
      {#each view.findings as f}
        <button class="finding" class:warn={f.severity === 'warning'} onclick={() => { if (f.code.startsWith('missing_')) step = 'project'; selected = f.circuit !== null ? { t: 'circuit', id: f.circuit } : f.differential !== null ? { t: 'differential', id: f.differential } : null; }}>
          <span>{t('finding.' + f.code, { letter: letterOf(f.circuit), value: f.value, limit: f.limit })}</span>
          <small>{f.reference ? t('findings.reference', { ref: f.reference }) : t('findings.consistency')}</small>
        </button>
      {:else}
        <p class="ok">{t('findings.none')}</p>
      {/each}
      {#if view.entitlements.watermark}<p class="muted note">{t('offer.watermark')}</p>{/if}
    </aside>
  </main>

  {#if drag?.active}
    <div class="ghost" style="left: {drag.x}px; top: {drag.y}px"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(drag.key)}</g></svg></div>
  {/if}

  {#if popover}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="pop" style="left: {Math.min(popover.x + 14, window.innerWidth - 360)}px; top: {Math.max(8, Math.min(popover.y - 24, window.innerHeight - 440))}px" onclick={(e) => e.stopPropagation()}>
      <div class="pophead">
        <b>{popover.target.t === 'meter' ? t('pop.meter') : popover.target.t === 'differential' ? t('pop.differential') : t('pop.circuit', { letter: letterOf(popover.target.id) })}</b>
        <button class="quiet" aria-label={t('action.close')} onclick={() => (popover = null)}>✕</button>
      </div>
      {#if popover.target.t === 'meter'}
        <div class="tiles">{@render tile('differential')}</div>
      {:else if popover.target.t === 'differential'}
        <div class="tiles">{@render tile('circuit')}{#if popDiff?.parent === null}{@render tile('differential')}{/if}</div>
      {:else}
        {#each CATEGORIES as cat}
          <h3>{t('category.' + cat)}</h3>
          <div class="tiles">{#each view.catalog.filter((k) => k.category === cat) as k (k.key)}{@render tile(k.key)}{/each}</div>
        {/each}
      {/if}
    </div>
  {/if}
{/if}

<style>
  :global(#app) { height: 100vh; display: grid; grid-template-rows: auto 1fr; }
  .bar { display: flex; align-items: center; gap: 10px; padding: 8px 16px; background: var(--panel); border-bottom: 1px solid var(--line); }
  .bar strong { font-size: 18px; }
  .file { display: flex; gap: 8px; align-items: baseline; max-width: 340px; padding: 0 8px; font-size: 13px; }
  .file .fname { color: var(--text); font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .file .failed { color: var(--err); font-weight: 600; }
  .target { font-size: 13px; color: var(--accent); background: var(--accent-bg); border-radius: 12px; padding: 2px 10px; }
  .steps { flex: 1; display: flex; justify-content: center; align-items: center; }
  .steps button { position: relative; border: 0; background: transparent; color: var(--muted); border-radius: 20px; padding: 0 12px 0 6px; margin-left: 26px; }
  .steps button:first-child { margin-left: 0; }
  .steps button + button::before { content: ""; position: absolute; right: 100%; top: 50%; width: 26px; height: 1px; background: var(--line); }
  .steps button.on { color: var(--text); font-weight: 600; }
  .steps .n { display: inline-block; width: 24px; height: 24px; line-height: 22px; border-radius: 50%; border: 1px solid var(--line); background: #fff; color: var(--muted); text-align: center; font-size: 13px; margin-right: 7px; }
  .steps button.on .n { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 700; }
  .steps .badge { margin-left: 6px; padding: 1px 7px; border-radius: 10px; font-size: 12px; background: var(--err); color: #fff; font-weight: 600; }
  @media print { .bar { display: none; } :global(#app) { display: block; height: auto; } :global(body) { background: #fff; } }
  .muted { color: var(--muted); font-size: 14px; margin: 4px 0; }
  .loading { padding: 24px; color: var(--muted); }
  main { display: grid; grid-template-columns: 290px 1fr 300px; min-height: 0; }
  .canvas { position: relative; overflow: hidden; min-width: 0; min-height: 0; touch-action: none; background: var(--paper) radial-gradient(circle, #d3d7de 1px, transparent 1.2px) 0 0 / 22px 22px; }
  .sheet { position: absolute; left: 0; top: 0; transform-origin: 0 0; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; box-shadow: 0 1px 2px rgba(17, 24, 39, .08), 0 6px 20px rgba(17, 24, 39, .08); }
  .canvas.dragging, .canvas.dragging :global(*) { cursor: grabbing !important; }
  .zoom { position: absolute; right: 12px; bottom: 12px; display: flex; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; overflow: hidden; box-shadow: 0 6px 20px rgba(17, 24, 39, .08); }
  .zoom button { border: 0; border-radius: 0; min-height: 36px; padding: 0 12px; background: transparent; font-variant-numeric: tabular-nums; }
  .zoom button + button { border-left: 1px solid var(--line); }
  .zoom button:hover { background: var(--accent-bg); }
  .viewhint { position: absolute; left: 12px; bottom: 12px; right: 280px; margin: 0; font-size: 12px; color: var(--muted); pointer-events: none; }
  .ghost { position: fixed; z-index: 30; width: 52px; height: 52px; margin: -26px 0 0 -26px; padding: 8px; background: #fff; border: 2px solid var(--accent); border-radius: 10px; box-shadow: 0 6px 20px rgba(17, 24, 39, .2); pointer-events: none; }
  .ghost svg { width: 100%; height: 100%; display: block; }
  .ghost .sy { fill: none; stroke: var(--text); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .ghost .sy :global(.fill) { fill: var(--text); }
  .ghost .sy :global(text) { fill: var(--text); stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
  aside.lib { border-left: 0; border-right: 1px solid var(--line); padding: 0; display: flex; flex-direction: column; overflow: hidden; }
  aside { background: var(--panel); border-left: 1px solid var(--line); padding: 14px; overflow: auto; }
  h2 { font-size: 18px; margin: 0 0 6px; }
  h2.sep { font-size: 12px; text-transform: uppercase; letter-spacing: .08em; color: var(--muted); margin: 22px 0 8px; padding-top: 14px; border-top: 1px solid var(--line); }
  label.f { display: block; margin: 10px 0; font-size: 14px; color: var(--muted); }
  label.f :global(select), label.f :global(input) { display: block; width: 100%; margin-top: 3px; color: var(--text); }
  .chk { display: flex; align-items: center; gap: 8px; min-height: 40px; }
  .chk input { width: 18px; height: 18px; min-height: 0; accent-color: var(--accent); }
  .danger { color: var(--err); margin-top: 10px; }
  .finding { display: block; width: 100%; text-align: left; height: auto; padding: 8px 10px; margin-top: 8px; background: var(--err-bg); color: var(--err); border-color: transparent; }
  .finding small { display: block; color: var(--muted); }
  .finding.warn { background: #fff4d6; color: #8a5a00; }
  div.f { margin: 10px 0; font-size: 14px; color: var(--muted); }
  .layings { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 4px; }
  .layings button { display: flex; flex-direction: column; align-items: center; padding: 2px; min-height: 64px; font-size: 12px; line-height: 1.15; color: var(--text); }
  .layings button.on { border-color: var(--accent); background: var(--accent-bg); font-weight: 600; }
  .layings svg { width: 38px; height: 34px; flex: none; }
  .layings .sy { fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .ok { background: var(--ok-bg); color: var(--ok); border-radius: 8px; padding: 8px 10px; }
  .msg { position: absolute; left: 12px; top: 12px; max-width: 520px; margin: 0; background: var(--err-bg); color: var(--err); border-radius: 8px; padding: 8px 10px; box-shadow: 0 6px 20px rgba(17, 24, 39, .08); }
  .note { margin-top: 14px; }
  .pop { position: fixed; z-index: 20; width: 344px; max-height: 430px; overflow: auto; background: var(--panel); border: 1px solid var(--line); border-radius: 12px; box-shadow: 0 10px 40px rgba(17, 24, 39, .25); padding: 8px 12px 6px; }
  .pophead { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .pop h3 { font-size: 12px; text-transform: uppercase; letter-spacing: .08em; color: var(--muted); margin: 8px 0 4px; font-weight: 600; }
  .tiles { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; padding-bottom: 6px; }
  .tile { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 8px 2px; min-height: 84px; font-size: 12.5px; line-height: 1.2; text-align: center; border-color: transparent; background: transparent; }
  .tile:hover { background: var(--accent-bg); border-color: transparent; }
  .tile svg { width: 40px; height: 40px; flex: none; }
  .tile .sy { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tile .sy :global(.fill) { fill: currentColor; }
  .tile .sy :global(text) { fill: currentColor; stroke: none; font-family: system-ui, "Segoe UI", sans-serif; }
</style>
