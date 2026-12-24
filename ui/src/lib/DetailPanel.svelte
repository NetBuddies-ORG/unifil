<script lang="ts">
  // Fiche technique (piste B, retenue le 15 décembre 2026) : centrée sur l'objet cliqué.
  // Cliquer sur un objet ouvre uniquement les réglages de cet objet ; le contexte parent reste
  // purement informatif avec un lien › pour aller l'ouvrir, et les réglages rares sont repliés
  // dans « Plus de détails ».
  import { tick } from 'svelte';
  import { t } from './i18n';
  import { layingIcon, symbolSvg } from './symbols.svelte';
  import { floorsOf } from './cross';
  import { quickFix } from './findings';
  import { MAX_DIFFERENTIAL_NAME, MAX_NOTE_CHARS } from './types';
  import type {
    Branch,
    Circuit,
    Command,
    Curve,
    Differential,
    DifferentialType,
    Document,
    Finding,
    Kind,
    Network,
    Point,
    Segment,
    SocketOption,
    Supply,
    Target,
    View,
  } from './types';

  const BREAKERS = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
  const COMMON_BREAKERS = [10, 16, 20, 25, 32, 40];
  const SECTIONS = [15, 25, 40, 60, 100, 160, 250, 350];
  const COMMON_SECTIONS = [15, 25, 40, 60, 100];
  const SUPPLY_SECTIONS = [60, 100, 160, 250, 350];
  const METER_A = [25, 32, 40, 50, 63];
  const METER_BREAKING = [60, 100];
  const CURVES: Curve[] = ['B', 'C', 'D'];
  const BREAKING = [30, 45, 60, 100];
  const SENSITIVITIES = [10, 30, 100, 300];
  const RATINGS = [16, 25, 40, 63];
  const RCBO_SENSITIVITIES = [10, 30, 100, 300];
  const RCD_TYPES: DifferentialType[] = ['A', 'B', 'F'];
  const CONDUCTORS = [2, 3, 4, 5];
  const FIRE_CLASSES = ['Aca', 'B1ca', 'B2ca', 'Cca', 'Dca', 'Eca', 'Fca'];
  const NETWORKS: Network[] = ['mono230', 'bi230', 'tri230', 'tri400_n'];
  const VOLTS_OUT = [5, 12, 24];
  const VOLTS_MAX = 1000;
  const POWER_MAX = 20000;
  const EARTH_OHM_MAX_X10 = 9_999;
  const SOCKET_OPTIONS: SocketOption[] = ['earth', 'child_safe', 'waterproof', 'switched'];
  const SOCKET_LETTER: Record<SocketOption, string> = { earth: 'e', child_safe: 'c', waterproof: 'w', switched: 's', controlled: '' };
  const DETECTOR_BEAMS: { kind: string; label: string }[] = [
    { kind: 'control_detector', label: 'detector.beam.standard' },
    { kind: 'control_detector_wide', label: 'detector.beam.wide' },
    { kind: 'control_detector_narrow', label: 'detector.beam.narrow' },
  ];
  const detectorBeam = (kind: string) => DETECTOR_BEAMS.find((b) => b.kind === kind) ?? null;

  let {
    view,
    doc,
    selected,
    canRemove,
    onclose,
    onselect,
    onrun,
    onremove,
    ondetach,
    onshowonplan,
    onaddboard,
    onquickfix,
    many = null,
  }: {
    view: View;
    doc: Document;
    selected: Target;
    canRemove: boolean;
    onclose: () => void;
    onselect: (target: Target) => void;
    onrun: (command: Command) => Promise<boolean>;
    onremove: () => void;
    ondetach: (point: number) => void;
    onshowonplan: (target: Target) => void;
    onaddboard: (circuit: number) => void;
    onquickfix: (command: Command, action: string) => void;
    /** Plusieurs éléments choisis ensemble (Ctrl ou Cmd + clic) : la fiche les liste et ne propose que « Supprimer ».
     * `where` : leur circuit et leur dérivation, déjà écrits. */
    many?: { id: number; name: string; where: string }[] | null;
  } = $props();

  let panelEl = $state<HTMLElement | null>(null);
  let bodyEl = $state<HTMLDivElement | null>(null);
  /** Identifiant de la ligne dont la bulle est ouverte, ou `null`. */
  let openRow = $state<string | null>(null);
  /** Vrai quand la bulle ouverte doit s'afficher au-dessus de la ligne pour ne pas sortir du panneau. */
  let popUp = $state(false);
  /** Affichage des valeurs rares dans les bulles Disjoncteur / Câble. */
  let moreBreakers = $state(false);
  let moreSections = $state(false);
  /** Ligne actuellement éditée en texte sur place (`✎`). */
  let editRow = $state<string | null>(null);
  let editDraft = $state('');
  /** Bref éclair bleu sur la dernière ligne modifiée. */
  let flashed = $state<{ id: string; n: number } | null>(null);
  /** Impulsion sur le cadre lorsqu'on navigue vers une fiche liée par `›`. */
  let pulseN = $state(0);
  /** Erreurs de saisie bornée (transformateur, terre). */
  let tfError = $state<{ point: number; field: 'in' | 'out' | 'power' } | null>(null);
  let earthError = $state(false);

  // Changement d'objet choisi : on referme toute bulle et toute saisie en cours.
  $effect(() => {
    const _k = `${selected.t}:${selected.id}`;
    void _k;
    openRow = null;
    popUp = false;
    editRow = null;
    moreBreakers = false;
    moreSections = false;
    tfError = null;
    earthError = false;
  });

  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  function flashRow(id: string) {
    clearTimeout(flashTimer);
    flashed = null;
    requestAnimationFrame(() => {
      flashed = { id, n: (flashed?.n ?? 0) + 1 };
      flashTimer = setTimeout(() => { if (flashed?.id === id) flashed = null; }, 950);
    });
  }

  function jumpTo(target: Target) {
    openRow = null;
    editRow = null;
    pulseN += 1;
    onselect(target);
  }

  async function togglePop(id: string, rowEl: HTMLElement | null) {
    editRow = null;
    if (openRow === id) {
      openRow = null;
      popUp = false;
      return;
    }
    popUp = false;
    openRow = id;
    await tick();
    if (!rowEl || openRow !== id) return;
    const pop = rowEl.querySelector<HTMLElement>('.pop');
    if (!pop) return;
    const rRect = rowEl.getBoundingClientRect();
    const pRect = (bodyEl ?? panelEl)?.getBoundingClientRect();
    const popH = pop.offsetHeight;
    const spaceBelow = Math.min(window.innerHeight - rRect.bottom, (pRect?.bottom ?? window.innerHeight) - rRect.bottom);
    const spaceAbove = Math.min(rRect.top, rRect.top - (pRect?.top ?? 0));
    popUp = popH + 8 > spaceBelow && spaceAbove > spaceBelow;
  }

  function startEdit(id: string, current: string) {
    openRow = null;
    editRow = id;
    editDraft = current;
  }

  async function commitText(id: string, apply: (value: string) => Promise<boolean> | void) {
    if (editRow !== id) return;
    const val = editDraft;
    editRow = null;
    const ok = await apply(val);
    if (ok !== false) flashRow(id);
  }

  function cancelEdit() {
    editRow = null;
  }

  const focusSelect = (node: HTMLInputElement, on = true) => {
    if (on) {
      node.focus({ preventScroll: true });
      node.select();
    }
  };

  function onPanelPointerDown(e: PointerEvent) {
    if (!openRow) return;
    const row = (e.target as Element).closest<HTMLElement>('[data-row]');
    if (!row || row.dataset.row !== openRow) {
      openRow = null;
      popUp = false;
    }
  }

  function onWindowPointerDown(e: PointerEvent) {
    if (!openRow) return;
    if (!panelEl?.contains(e.target as Node)) {
      openRow = null;
      popUp = false;
    }
  }

  // Phase capture : Échap referme d'abord la bulle ou la saisie texte en cours sans fermer toute la fiche.
  $effect(() => {
    const onCaptureKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && (openRow || editRow)) {
        e.preventDefault();
        e.stopPropagation();
        e.stopImmediatePropagation();
        openRow = null;
        popUp = false;
        editRow = null;
      }
    };
    window.addEventListener('keydown', onCaptureKey, true);
    return () => window.removeEventListener('keydown', onCaptureKey, true);
  });

  // --- Helpers métier (lecture seule sur `view` et `doc`) ---
  const kindOf = (key: string): Kind | undefined => view.catalog.find((k) => k.key === key);
  const letterOf = (id: number | null) => (id !== null ? view.labels.circuits[String(id)] ?? '' : '');
  const pointLabel = (id: number) => view.labels.points[String(id)] ?? '';
  const switchKinds = $derived(view.catalog.filter((k) => k.switch).map((k) => k.key));
  const conduitOk = (laying: string) => !!view.layings.find((l) => l.key === laying)?.conduit;
  const marksOf = (laying: string, inConduit: boolean | undefined) =>
    (inConduit && view.layings.find((l) => l.key === laying)?.conduit?.key) || laying;
  const sectionStr = (x10: number) => String(x10 / 10).replace('.', ',');
  const sectionMm2 = (x10: number) => `${sectionStr(x10)} mm²`;
  const ka = (x10: number) => `${String(x10 / 10).replace('.', ',')} kA`;
  const metres = (v: string) => {
    const n = Math.round(Number(v.replace(',', '.')));
    return v.trim() && Number.isFinite(n) && n >= 1 && n <= 1000 ? n : null;
  };
  const earthTextValue = (v: number | null) => (v === null ? '' : String(v / 10).replace('.', ','));
  const whole = (v: string, max: number) => {
    const n = Number(v.trim().replace(',', '.'));
    return v.trim() && Number.isInteger(n) && n >= 1 && n <= max ? n : null;
  };

  function boardName(id: number) {
    const b = doc.boards.find((x) => x.id === id);
    return b ? b.name || (b.feed === null ? t('board.main') : '') : '';
  }

  function boardDiffs(board: number): Differential[] {
    const diffs = doc.differentials.filter((d) => d.board === board);
    const visit = (d: Differential): Differential[] => [d, ...diffs.filter((x) => x.parent === d.id).flatMap(visit)];
    return diffs.filter((d) => d.parent === null).flatMap(visit);
  }

  function diffNumber(d: Differential): number {
    return boardDiffs(d.board).findIndex((x) => x.id === d.id) + 1;
  }

  const fedBoard = (circuitId: number) => doc.boards.find((b) => b.feed === circuitId);

  function autoConductors(c: Circuit): number {
    const withEarth = !c.three_phase ? 3 : doc.network === 'tri230' ? 4 : 5;
    return c.protective ? withEarth : withEarth - 1;
  }

  function supplyLiveConductors(): number {
    return doc.network === 'mono230' || doc.network === 'bi230' ? 2 : doc.network === 'tri230' ? 3 : 4;
  }

  function conduitPrefix(c: Circuit): string {
    if (!c.in_conduit || !c.conduit) return '';
    const m = view.conduits.find((x) => x.key === c.conduit);
    return m ? `${m.text} - ` : '';
  }

  function circuitCableText(c: Circuit): string {
    const n = c.conductors ?? autoConductors(c);
    const sep = c.protective ? 'G' : '×';
    return `${conduitPrefix(c)}${c.cable} ${n}${sep}${sectionStr(c.section_x10)}`;
  }

  function circuitCableShort(c: Circuit): string {
    const n = c.conductors ?? autoConductors(c);
    const sep = c.protective ? 'G' : '×';
    return `${n}${sep}${sectionStr(c.section_x10)}`;
  }

  function layingText(laying: string, inConduit: boolean | undefined): string {
    const base = t('laying.' + laying);
    return inConduit ? t('detail.layingInConduit', { laying: base }) : base;
  }

  /** Combinaisons Pose (+ dans un tube si permis) pour la bulle liste. */
  const layingChoices = $derived.by(() => {
    const out: { laying: string; inConduit: boolean; label: string }[] = [];
    for (const l of view.layings) {
      out.push({ laying: l.key, inConduit: false, label: t('laying.' + l.key) });
      if (l.conduit) {
        out.push({ laying: l.key, inConduit: true, label: t('detail.layingInConduit', { laying: t('laying.' + l.key) }) });
      }
    }
    return out;
  });

  function conduitHint(key: string | null): string {
    if (!key) return t('detail.conduitNoneHint');
    if (key === 'icta') return t('detail.conduitIctaHint');
    if (key === 'rigid') return t('detail.conduitRigidHint');
    return t('detail.conduitOtherHint');
  }

  function circuitUpstream(c: Circuit): { label: string; sub: string; target: Target } {
    const d = doc.differentials.find((x) => x.id === c.differential);
    if (d) {
      return {
        label: d.name ? `${t('detail.diffTitle', { n: diffNumber(d) })} · ${d.name}` : t('detail.diffTitle', { n: diffNumber(d) }),
        sub: `${d.sensitivity_ma} mA`,
        target: { t: 'differential', id: d.id },
      };
    }
    const b = doc.boards.find((x) => x.id === c.differential);
    return {
      label: b ? boardName(b.id) : t('target.board'),
      sub: '',
      target: { t: 'board', id: c.differential },
    };
  }

  /** Rappel court de la protection d'un circuit pour ses enfants (ex. « C 20 A · 30 mA »). */
  function circuitProtectionBrief(c: Circuit): string {
    const brk = `${c.curve} ${c.breaker_a} A`;
    if (c.rcd) return `${brk} · ${c.rcd.sensitivity_ma} mA`;
    const d = doc.differentials.find((x) => x.id === c.differential);
    if (d) return `${brk} · ${d.sensitivity_ma} mA`;
    return brk;
  }

  function branchLabels(b: Branch): string {
    return [...new Set(b.items.filter((p) => !kindOf(p.kind)?.switch).map((p) => pointLabel(p.id)).filter(Boolean))].join(', ');
  }

  function itemName(p: Point): string {
    const k = kindOf(p.kind);
    if (k?.switch) return t('kind.' + p.kind);
    if (k?.socket && p.per_box > 1) return [t('kind.socket') + ' ' + t('point.perBox.' + p.per_box).toLowerCase(), pointLabel(p.id)].filter(Boolean).join(' ');
    return [pointLabel(p.id), t('kind.' + p.kind)].filter(Boolean).join(' · ');
  }

  function switchable(p: Point): boolean {
    const k = kindOf(p.kind);
    return !!k && !k.switch && !k.socket;
  }

  function lightsAfter(b: Branch, index: number): Point[] {
    const out: Point[] = [];
    for (let k = index + 1; k < b.items.length; k++) {
      const p = b.items[k];
      const kind = kindOf(p.kind);
      if (kind?.switch) break;
      if (kind?.socket && !p.controlled) continue;
      out.push(p);
    }
    return out;
  }

  function rangeOf(labels: string[]): string {
    if (labels.length === 0) return t('detail.none');
    if (labels.length === 1) return labels[0];
    return `${labels[0]} – ${labels[labels.length - 1]}`;
  }

  function circuitElementsRange(c: Circuit): string {
    const labels = [...new Set(c.branches.flatMap((b) => b.items.filter((p) => !kindOf(p.kind)?.switch).map((p) => pointLabel(p.id)).filter(Boolean)))];
    return rangeOf(labels);
  }

  function circuitSubtitle(c: Circuit): string {
    const fed = fedBoard(c.id);
    if (fed) return t('board.feeds', { name: fed.name });
    const count = c.branches.reduce((n, b) => n + b.items.filter((p) => !kindOf(p.kind)?.switch).length, 0);
    const itemsPart = count === 0
      ? t('detail.emptyCircuit')
      : c.branches.length === 1
        ? t('detail.elementsSummaryOne', { items: count === 1 ? t('detail.elementsCountOne') : t('detail.elementsCount', { n: count }) })
        : t('detail.elementsSummary', { items: count === 1 ? t('detail.elementsCountOne') : t('detail.elementsCount', { n: count }), branches: c.branches.length });
    return c.name ? `${c.name} · ${itemsPart}` : itemsPart;
  }

  function diffCircuitsRange(d: Differential): string {
    const list = doc.circuits.filter((c) => c.differential === d.id);
    if (list.length === 0) return t('detail.none');
    const letters = list.map((c) => letterOf(c.id)).filter(Boolean);
    if (letters.length === 1) return `${letters[0]} (1)`;
    return `${letters[0]} – ${letters[letters.length - 1]} (${letters.length})`;
  }

  function placedWhere(target: Target): string | null {
    const floors = floorsOf(doc.floors, target);
    if (!floors.length) return null;
    // Si placé dans une pièce nommée du plan, on l'affiche sinon le nom du niveau.
    for (const f of floors) {
      const placement = f.placements.find((pl) =>
        (target.t === 'point' && pl.what.t === 'point' && pl.what.point === target.id)
        || (target.t === 'board' && pl.what.t === 'board' && pl.what.board === target.id)
      );
      if (placement && f.rooms.length) {
        let best = '';
        let bestDist = 260;
        for (const r of f.rooms) {
          const d = Math.hypot(r.x - placement.x, r.y - placement.y);
          if (d < bestDist && r.name) { bestDist = d; best = r.name; }
        }
        if (best) return best;
      }
    }
    return floors.map((f) => f.name || t('floor.default')).join(', ');
  }

  function formatFindingValue(f: Finding): string | number {
    return f.code.startsWith('earth_above_') || f.code === 'common_earth_above_30_ohm'
      ? (f.value / 10).toString().replace('.', ',')
      : f.value;
  }

  function circuitFindings(circuitId: number): Finding[] {
    return view.findings.filter((f) => f.circuit === circuitId);
  }

  function diffFindings(diffId: number): Finding[] {
    return view.findings.filter((f) => f.differential === diffId);
  }

  function earthFindings(): Finding[] {
    return view.findings.filter((f) => f.code.startsWith('earth_above_') || f.code.startsWith('common_earth_'));
  }

  // --- Sélections résolues ---
  function findItem(id: number): { c: Circuit; b: Branch; j: number; i: number; p: Point } | null {
    for (const c of doc.circuits) {
      for (let j = 0; j < c.branches.length; j++) {
        const i = c.branches[j].items.findIndex((p) => p.id === id);
        if (i >= 0) return { c, b: c.branches[j], j, i, p: c.branches[j].items[i] };
      }
    }
    return null;
  }

  function findBranch(id: number): { c: Circuit; b: Branch; j: number } | null {
    for (const c of doc.circuits) {
      const j = c.branches.findIndex((b) => b.id === id);
      if (j >= 0) return { c, b: c.branches[j], j };
    }
    return null;
  }

  const selDiff = $derived(selected.t === 'differential' ? doc.differentials.find((d) => d.id === selected.id) ?? null : null);
  const selBoard = $derived(selected.t === 'board' ? doc.boards.find((b) => b.id === selected.id) ?? null : null);
  const selCircuit = $derived(selected.t === 'circuit' ? doc.circuits.find((c) => c.id === selected.id) ?? null : null);
  const selBranch = $derived(selected.t === 'branch' ? findBranch(selected.id) : null);
  const selDevice = $derived.by(() => {
    if (selected.t !== 'device') return null;
    const f = findBranch(selected.id);
    return f?.b.device ? f : null;
  });
  const selPoint = $derived(selected.t === 'point' ? findItem(selected.id) : null);

  // --- Actions qui envoient des commandes au cœur ---
  async function runAndFlash(rowId: string, cmd: Command, closePop = false) {
    const ok = await onrun(cmd);
    if (ok) {
      flashRow(rowId);
      if (closePop) {
        openRow = null;
        popUp = false;
      }
    }
    return ok;
  }

  async function setCircuitLayingChoice(c: Circuit, laying: string, inConduit: boolean) {
    let ok = true;
    if (c.laying !== laying) {
      ok = await onrun({ type: 'set_laying', circuit: c.id, laying });
    }
    if (ok && !!c.in_conduit !== inConduit && conduitOk(laying)) {
      ok = await onrun({ type: 'set_in_conduit', circuit: c.id, on: inConduit });
    }
    if (ok) {
      flashRow('c-pose');
      openRow = null;
      popUp = false;
    }
  }

  async function setSegment(b: Branch, change: Partial<Segment> | null, c: Circuit, rowId: string, closePop = false) {
    const base: Segment = b.segment ?? { cable: c.cable, section_x10: c.section_x10, laying: c.laying, in_conduit: !!c.in_conduit, length_m: null };
    const next = { ...base, ...change };
    const ok = await onrun({
      type: 'set_segment',
      branch: b.id,
      segment: change === null ? null : { ...next, in_conduit: !!next.in_conduit && conduitOk(next.laying) },
    });
    if (ok) {
      flashRow(rowId);
      if (closePop) { openRow = null; popUp = false; }
    }
    return ok;
  }

  async function setSupply(change: Partial<Supply>, rowId?: string, closePop = false) {
    const ok = await onrun({ type: 'set_supply', supply: { ...doc.supply, ...change } });
    if (ok && rowId) {
      flashRow(rowId);
      if (closePop) { openRow = null; popUp = false; }
    }
    return ok;
  }

  function setEarth(raw: string, input: HTMLInputElement) {
    const trimmed = raw.trim();
    if (!trimmed) {
      earthError = false;
      if (doc.supply.earth_ohm_x10 !== null) setSupply({ earth_ohm_x10: null }, 'e-ohm');
      return;
    }
    const n = Math.round(Number(trimmed.replace(',', '.')) * 10);
    if (!Number.isFinite(n) || n < 1 || n > EARTH_OHM_MAX_X10) {
      earthError = true;
      input.value = earthTextValue(doc.supply.earth_ohm_x10);
      return;
    }
    earthError = false;
    input.value = earthTextValue(n);
    if (doc.supply.earth_ohm_x10 !== n) setSupply({ earth_ohm_x10: n }, 'e-ohm');
  }

  async function setTransformer(p: Point, field: 'in' | 'out' | 'power', raw: string, rowId: string): Promise<boolean> {
    const n = whole(raw, field === 'power' ? POWER_MAX : VOLTS_MAX);
    if (n === null) {
      tfError = { point: p.id, field };
      return false;
    }
    tfError = null;
    const v = { volts_in: p.volts_in ?? 230, volts_out: p.volts_out ?? 12, power_w: p.power_w ?? 60 };
    return runAndFlash(rowId, {
      type: 'set_transformer',
      point: p.id,
      ...v,
      [field === 'in' ? 'volts_in' : field === 'out' ? 'volts_out' : 'power_w']: n,
    });
  }

  function stepBreaker(c: Circuit, dir: -1 | 1) {
    const idx = BREAKERS.indexOf(c.breaker_a);
    const next = BREAKERS[idx + dir];
    if (next !== undefined) runAndFlash('c-brk', { type: 'set_breaker', circuit: c.id, amps: next });
  }

  function onRowKey(e: KeyboardEvent, action: () => void, onStep?: (dir: -1 | 1) => void) {
    if (e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      action();
    } else if (onStep && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
      e.preventDefault();
      onStep(e.key === 'ArrowUp' ? 1 : -1);
    }
  }

  const isFlashed = (id: string) => flashed?.id === id;
</script>

<svelte:window onpointerdown={onWindowPointerDown} />

{#snippet findingsBanner(list: Finding[], okText: string)}
  {#if list.length === 0}
    <p class="ok-line">{okText}</p>
  {:else}
    <div class="warn-stack">
      {#each list as f}
        {@const fix = quickFix(f, doc)}
        <div class="warn-line" class:err={f.severity !== 'warning'}>
          <b>!</b>
          <span>
            {t('finding.' + f.code, { letter: letterOf(f.circuit), value: formatFindingValue(f), limit: f.limit })}
            {#if fix}
              <button class="fix-link" type="button" onclick={() => onquickfix(fix.command, t(fix.labelKey, fix.params))}>{t(fix.labelKey, fix.params)}</button>
            {/if}
          </span>
        </div>
      {/each}
    </div>
  {/if}
{/snippet}

{#snippet planStatus(target: Target)}
  {@const where = placedWhere(target)}
  {#if where}
    <button class="plan-link" type="button" onclick={() => onshowonplan(target)}>{t('detail.placedAt', { where })}</button>
  {:else}
    <button class="plan-link warn" type="button" onclick={() => onshowonplan(target)}>{t('detail.notPlaced')}</button>
  {/if}
{/snippet}

{#key pulseN}
<aside class="panel fx" class:pulse={pulseN > 0} bind:this={panelEl} onpointerdown={onPanelPointerDown}>
  <button class="quiet close" type="button" title={t('panel.close')} aria-label={t('panel.close')} onclick={onclose}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </button>

  <div class="pbody" bind:this={bodyEl}>
    <!-- ═══════════════════════ PLUSIEURS ÉLÉMENTS CHOISIS ENSEMBLE ═══════════════════════ -->
    {#if many && many.length > 1}
      <div class="head">
        <div class="t">
          <span class="kind">{t('detail.manyKind')}</span>
          <h2>{t('detail.manyTitle', { n: many.length })}</h2>
        </div>
      </div>
      <p class="muted-note">{t('detail.manyHint')}</p>
      {#each many as m (m.id)}
        <div class="r nav" role="button" tabindex="0"
          onclick={() => onselect({ t: 'point', id: m.id })}
          onkeydown={(e) => onRowKey(e, () => onselect({ t: 'point', id: m.id }))}>
          <span class="k">{m.name}</span>
          <span class="v"><span class="val">{m.where}</span><span class="ic">›</span></span>
        </div>
      {/each}
    <!-- ═══════════════════════ ÉLÉMENT (PRISE, COMMANDE, LUMINAIRE, APPAREIL) ═══════════════════════ -->
    {:else if selPoint}
      {@const { c: pc, b: pb, i: pi, j: pj, p } = selPoint}
      {@const k = kindOf(p.kind)}
      {@const me = { t: 'point', id: p.id } as Target}
      {@const pLabel = pointLabel(p.id)}
      {@const others = pb.items.filter((x) => x.id !== p.id).map((x) => pointLabel(x.id) || t('kind.' + x.kind))}
      {@const kindBadge = k?.socket ? t('detail.kindSocket') : k?.switch ? t('detail.kindSwitch') : k?.light ? t('detail.kindLight') : t('detail.kindPoint')}
      {@const pointIssues = circuitFindings(pc.id).filter((f) =>
        (k?.socket && !p.earth && f.code === 'socket_without_earth')
        || (k?.switch && (f.code === 'switch_controls_nothing' || f.code === 'double_switch_one_point'))
        || (k?.light && f.code === 'light_without_switch')
      )}
      {@const socketMoreParts = [
        `x${p.quantity}`,
        p.note ? p.note : '',
      ].filter(Boolean)}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo({ t: 'circuit', id: pc.id })}>{t('circuit.title', { letter: letterOf(pc.id) })}</button>
        <span>›</span>
        <button type="button" onclick={() => jumpTo({ t: 'branch', id: pb.id })}>{t('detail.branchNum', { n: pj + 1 })}</button>
        {#if pLabel}<span>›</span><span class="cur">{pLabel}</span>{/if}
      </p>

      <div class="head">
        <span class="badge sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(p.kind, p.per_box)}</g></svg></span>
        <div class="t">
          <span class="kind">{kindBadge}</span>
          <h2>{itemName(p)}</h2>
          <div class="sub">{@render planStatus(me)}</div>
        </div>
      </div>

      {@render findingsBanner(pointIssues, t('detail.ok'))}

      {#if k?.socket}
        <h3>{t('detail.thisSocket')}</h3>

        <!-- Sur le socle : Simple / Double / Triple / Quadruple -->
        <div class="r" class:open={openRow === 'p-perbox'} class:up={openRow === 'p-perbox' && popUp} class:flash={isFlashed('p-perbox')}
          data-row="p-perbox" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('p-perbox', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('p-perbox', e.currentTarget as HTMLElement))}>
          <span class="k">{t('detail.onBox')}</span>
          <span class="v"><span class="val">{t('point.perBox.' + p.per_box)}</span><span class="ic">▾</span></span>
          {#if openRow === 'p-perbox'}
            <div class="pop">
              <div class="lbl">{t('point.perBox')}</div>
              <div class="seg">
                {#each [1, 2, 3, 4] as n}
                  <button type="button" class:on={p.per_box === n} onclick={() => runAndFlash('p-perbox', { type: 'set_per_box', point: p.id, per_box: n }, true)}>{t('point.perBox.' + n)}</button>
                {/each}
              </div>
            </div>
          {/if}
        </div>

        <!-- Terre -->
        <div class="r tog" class:bad={!p.earth} class:flash={isFlashed('p-earth')}
          role="switch" aria-checked={p.earth} tabindex="0"
          onclick={() => runAndFlash('p-earth', { type: 'set_socket_option', point: p.id, option: 'earth', on: !p.earth })}
          onkeydown={(e) => onRowKey(e, () => runAndFlash('p-earth', { type: 'set_socket_option', point: p.id, option: 'earth', on: !p.earth }))}>
          <span class="k">{t('detail.earth')}</span>
          <span class="v"><span class="val">{t(p.earth ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.earthSub')}</span><i class="sw" class:on={p.earth}></i></span>
        </div>

        <!-- Sécurité enfant -->
        <div class="r tog" class:flash={isFlashed('p-child')}
          role="switch" aria-checked={p.child_safe} tabindex="0"
          onclick={() => runAndFlash('p-child', { type: 'set_socket_option', point: p.id, option: 'child_safe', on: !p.child_safe })}
          onkeydown={(e) => onRowKey(e, () => runAndFlash('p-child', { type: 'set_socket_option', point: p.id, option: 'child_safe', on: !p.child_safe }))}>
          <span class="k">{t('socket.child_safe')}</span>
          <span class="v"><span class="val">{t(p.child_safe ? 'detail.yes' : 'detail.no')}</span><i class="sw" class:on={p.child_safe}></i></span>
        </div>

        <!-- Étanche -->
        <div class="r tog" class:flash={isFlashed('p-water')}
          role="switch" aria-checked={p.waterproof} tabindex="0"
          onclick={() => runAndFlash('p-water', { type: 'set_socket_option', point: p.id, option: 'waterproof', on: !p.waterproof })}
          onkeydown={(e) => onRowKey(e, () => runAndFlash('p-water', { type: 'set_socket_option', point: p.id, option: 'waterproof', on: !p.waterproof }))}>
          <span class="k">{t('detail.waterproof')}</span>
          <span class="v"><span class="val">{t(p.waterproof ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.waterproofSub')}</span><i class="sw" class:on={p.waterproof}></i></span>
        </div>

        <!-- Interrupteur intégré -->
        <div class="r tog" class:flash={isFlashed('p-sw')}
          role="switch" aria-checked={p.switched} tabindex="0"
          onclick={() => runAndFlash('p-sw', { type: 'set_socket_option', point: p.id, option: 'switched', on: !p.switched })}
          onkeydown={(e) => onRowKey(e, () => runAndFlash('p-sw', { type: 'set_socket_option', point: p.id, option: 'switched', on: !p.switched }))}>
          <span class="k">{t('detail.switched')}</span>
          <span class="v"><span class="val">{t(p.switched ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.switchedSub')}</span><i class="sw" class:on={p.switched}></i></span>
        </div>

        <!-- Commandée par l'interrupteur avant -->
        {#if (pi > 0 && kindOf(pb.items[pi - 1].kind)?.switch) || p.controlled}
          <div class="r tog" class:flash={isFlashed('p-ctrl')}
            role="switch" aria-checked={!!p.controlled} tabindex="0"
            onclick={() => runAndFlash('p-ctrl', { type: 'set_socket_option', point: p.id, option: 'controlled', on: !p.controlled })}
            onkeydown={(e) => onRowKey(e, () => runAndFlash('p-ctrl', { type: 'set_socket_option', point: p.id, option: 'controlled', on: !p.controlled }))}>
            <span class="k">{t('detail.controlled')}</span>
            <span class="v"><span class="val">{t(p.controlled ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.controlledSub')}</span><i class="sw" class:on={!!p.controlled}></i></span>
          </div>
        {/if}

      {:else if k?.switch}
        <h3>{t('detail.thisSwitch')}</h3>

        <!-- Genre de commande -->
        <div class="r" class:open={openRow === 'sw-kind'} class:up={openRow === 'sw-kind' && popUp} class:flash={isFlashed('sw-kind')}
          data-row="sw-kind" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('sw-kind', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('sw-kind', e.currentTarget as HTMLElement))}>
          <span class="k">{t('detail.kind')}</span>
          <span class="v"><span class="val">{t('kind.' + p.kind)}</span><span class="ic">▾</span></span>
          {#if openRow === 'sw-kind'}
            <div class="pop">
              <div class="list">
                {#each switchKinds as key (key)}
                  <button type="button" class:on={p.kind === key} onclick={() => runAndFlash('sw-kind', { type: 'set_switch_kind', point: p.id, kind: key }, true)}>
                    <span class="li-sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(key)}</g></svg>{t('kind.' + key)}</span>
                  </button>
                {/each}
              </div>
            </div>
          {/if}
        </div>

        <!-- Intermédiaires (va-et-vient) -->
        {#if p.kind === 'control_two_way'}
          <div class="r indent" class:open={openRow === 'sw-inter'} class:up={openRow === 'sw-inter' && popUp} class:flash={isFlashed('sw-inter')}
            data-row="sw-inter" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('sw-inter', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('sw-inter', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.intermediates')}</span>
            <span class="v"><span class="val">{p.intermediates}</span><span class="d">{t('detail.switchesCount', { n: p.intermediates + 2 })}</span><span class="ic">▾</span></span>
            {#if openRow === 'sw-inter'}
              <div class="pop">
                <div class="lbl">{t('point.intermediates')}</div>
                <div class="seg">
                  {#each [0, 1, 2, 3, 4] as n}
                    <button type="button" class:on={p.intermediates === n} onclick={() => runAndFlash('sw-inter', { type: 'set_intermediates', point: p.id, intermediates: n }, true)}>{n}</button>
                  {/each}
                </div>
                <p class="hint">{t('switch.total', { total: p.intermediates + 2 })}</p>
              </div>
            {/if}
          </div>
        {:else if p.kind === 'control_double'}
          {@const lights = lightsAfter(pb, pi)}
          {#if lights.length >= 2}
            {@const split = Math.min(p.split, lights.length - 1)}
            <div class="r indent" class:open={openRow === 'sw-split'} class:up={openRow === 'sw-split' && popUp} class:flash={isFlashed('sw-split')}
              data-row="sw-split" role="button" tabindex="0"
              onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('sw-split', e.currentTarget); }}
              onkeydown={(e) => onRowKey(e, () => togglePop('sw-split', e.currentTarget as HTMLElement))}>
              <span class="k">{t('detail.split')}</span>
              <span class="v"><span class="val">{split}</span><span class="ic">▾</span></span>
              {#if openRow === 'sw-split'}
                <div class="pop">
                  <div class="lbl">{t('switch.split')}</div>
                  <div class="seg">
                    {#each lights.slice(0, -1) as _, n}
                      <button type="button" class:on={split === n + 1} onclick={() => runAndFlash('sw-split', { type: 'set_split', point: p.id, split: n + 1 }, true)}>{n + 1}</button>
                    {/each}
                  </div>
                  <p class="hint">{t('switch.outputs', { a: lights.slice(0, split).map((x) => pointLabel(x.id)).join(', '), b: lights.slice(split).map((x) => pointLabel(x.id)).join(', ') })}</p>
                </div>
              {/if}
            </div>
          {:else}
            <p class="muted-note">{t('switch.splitNeed')}</p>
          {/if}
        {:else if detectorBeam(p.kind)}
          {@const currentBeam = detectorBeam(p.kind)!}
          <div class="r indent" class:open={openRow === 'sw-beam'} class:up={openRow === 'sw-beam' && popUp} class:flash={isFlashed('sw-beam')}
            data-row="sw-beam" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('sw-beam', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('sw-beam', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detector.beam')}</span>
            <span class="v"><span class="val">{t(currentBeam.label)}</span><span class="ic">▾</span></span>
            {#if openRow === 'sw-beam'}
              <div class="pop">
                <div class="lbl">{t('detector.beam')}</div>
                <div class="seg">
                  {#each DETECTOR_BEAMS as b (b.kind)}
                    <button type="button" class:on={p.kind === b.kind} onclick={() => runAndFlash('sw-beam', { type: 'set_switch_kind', point: p.id, kind: b.kind }, true)}>{t(b.label)}</button>
                  {/each}
                </div>
                <p class="hint">{t('detector.beam.help')}</p>
              </div>
            {/if}
          </div>
        {/if}

      {:else}
        <h3>{t('detail.thisPoint')}</h3>

        {#if p.kind === 'transformer'}
          {@const vin = p.volts_in ?? 230}
          {@const vout = p.volts_out ?? 12}
          {@const pw = p.power_w ?? 60}
          <div class="r" class:flash={isFlashed('tf-in')}
            role="button" tabindex="0"
            onclick={() => { if (editRow !== 'tf-in') startEdit('tf-in', String(vin)); }}
            onkeydown={(e) => onRowKey(e, () => startEdit('tf-in', String(vin)))}>
            <span class="k">{t('detail.transformerIn')}</span>
            <span class="v">
              {#if editRow === 'tf-in'}
                <input class="inline-inp" type="text" inputmode="numeric" maxlength="4" bind:value={editDraft} use:focusSelect
                  onblur={() => commitText('tf-in', (v) => setTransformer(p, 'in', v, 'tf-in'))}
                  onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
                <span class="d">V</span>
              {:else}
                <span class="val"><b>{vin} V</b></span><span class="ic">✎</span>
              {/if}
            </span>
          </div>

          <div class="r" class:open={openRow === 'tf-out'} class:up={openRow === 'tf-out' && popUp} class:flash={isFlashed('tf-out')}
            data-row="tf-out" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('tf-out', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('tf-out', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.transformerOut')}</span>
            <span class="v"><span class="val"><b>{vout} V</b></span><span class="ic">▾</span></span>
            {#if openRow === 'tf-out'}
              <div class="pop">
                <div class="lbl">{t('transformer.out')}</div>
                <div class="seg">
                  {#each VOLTS_OUT as v}
                    <button type="button" class:on={vout === v} onclick={() => { setTransformer(p, 'out', String(v), 'tf-out'); openRow = null; }}>{v} V</button>
                  {/each}
                </div>
                <div class="sub">
                  <div class="lbl">{t('transformer.other')}</div>
                  <div class="unit-row">
                    <input class="pop-inp" type="text" inputmode="numeric" maxlength="4" value={vout}
                      onchange={(e) => setTransformer(p, 'out', e.currentTarget.value, 'tf-out')} />
                    <span>V</span>
                  </div>
                </div>
              </div>
            {/if}
          </div>

          <div class="r" class:flash={isFlashed('tf-pow')}
            role="button" tabindex="0"
            onclick={() => { if (editRow !== 'tf-pow') startEdit('tf-pow', String(pw)); }}
            onkeydown={(e) => onRowKey(e, () => startEdit('tf-pow', String(pw)))}>
            <span class="k">{t('detail.transformerPower')}</span>
            <span class="v">
              {#if editRow === 'tf-pow'}
                <input class="inline-inp" type="text" inputmode="numeric" maxlength="5" bind:value={editDraft} use:focusSelect
                  onblur={() => commitText('tf-pow', (v) => setTransformer(p, 'power', v, 'tf-pow'))}
                  onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
                <span class="d">W</span>
              {:else}
                <span class="val"><b>{pw} W</b></span><span class="ic">✎</span>
              {/if}
            </span>
          </div>
          {#if tfError?.point === p.id}
            <p class="bad-msg" role="alert">{t(tfError.field === 'power' ? 'transformer.badPower' : 'transformer.badVolts', { max: tfError.field === 'power' ? POWER_MAX : VOLTS_MAX })}</p>
          {/if}
        {/if}

        {#if pi > 0 && !k?.socket && !k?.light && kindOf(pb.items[pi - 1].kind)?.socket}
          <div class="r ro">
            <span class="k">{t('detail.pluggedOn')}</span>
            <span class="v"><span class="val">{pointLabel(pb.items[pi - 1].id)}</span><span class="d">{t('detail.calculated')}</span></span>
          </div>
        {/if}

        {#if k?.light}
          <div class="r tog" class:flash={isFlashed('l-water')}
            role="switch" aria-checked={p.waterproof} tabindex="0"
            onclick={() => runAndFlash('l-water', { type: 'set_socket_option', point: p.id, option: 'waterproof', on: !p.waterproof })}
            onkeydown={(e) => onRowKey(e, () => runAndFlash('l-water', { type: 'set_socket_option', point: p.id, option: 'waterproof', on: !p.waterproof }))}>
            <span class="k">{t('detail.waterproof')}</span>
            <span class="v"><span class="val">{t(p.waterproof ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.waterproofSub')}</span><i class="sw" class:on={p.waterproof}></i></span>
          </div>
        {/if}

        {#if !k?.dedicated}
          <div class="r" class:open={openRow === 'p-qty'} class:up={openRow === 'p-qty' && popUp} class:flash={isFlashed('p-qty')}
            data-row="p-qty" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('p-qty', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('p-qty', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.quantity')}</span>
            <span class="v"><span class="val">x{p.quantity}</span><span class="ic">▾</span></span>
            {#if openRow === 'p-qty'}
              <div class="pop">
                <div class="lbl">{t('point.quantity')}</div>
                <div class="seg">
                  {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}
                    <button type="button" class:on={p.quantity === n} onclick={() => runAndFlash('p-qty', { type: 'set_quantity', point: p.id, quantity: n }, true)}>x{n}</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
          {#if p.quantity > 1}
            <div class="r tog indent" class:flash={isFlashed('p-side')}
              role="switch" aria-checked={p.side_by_side} tabindex="0"
              onclick={() => runAndFlash('p-side', { type: 'set_side_by_side', point: p.id, on: !p.side_by_side })}
              onkeydown={(e) => onRowKey(e, () => runAndFlash('p-side', { type: 'set_side_by_side', point: p.id, on: !p.side_by_side }))}>
              <span class="k">{t('detail.sideBySide')}</span>
              <span class="v"><span class="val">{t(p.side_by_side ? 'detail.yes' : 'detail.no')}</span><span class="d">{t(p.side_by_side ? 'detail.sideBySideYes' : 'detail.sideBySideNo')}</span><i class="sw" class:on={p.side_by_side}></i></span>
            </div>
          {/if}
        {/if}
      {/if}

      <!-- Liaison (purement informative, avec lien › vers dérivation et circuit) -->
      <h3>{t('detail.link')}</h3>
      {#if k?.switch}
        <div class="r ro">
          <span class="k">{t('detail.controls')}</span>
          <span class="v">
            <span class="val">{pLabel || t('detail.controlsNothingShort')}</span>
            <span class="d">{t('detail.calculated')}</span>
          </span>
        </div>
      {/if}

      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'branch', id: pb.id })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'branch', id: pb.id }))}>
        <span class="k">{t('target.branch')}</span>
        <span class="v">
          <span class="val">{others.length ? t('detail.withOthers', { others: others.slice(0, 3).join(', ') }) : t('detail.alone')}</span>
          <span class="d">{t('detail.branchNum', { n: pj + 1 })}</span>
          <span class="ic">›</span>
        </span>
      </div>

      {#if pb.items.length > 1}
        <div class="inline-act">
          <button class="act-btn" type="button" onclick={() => ondetach(p.id)}>{t('branch.detach')}</button>
        </div>
      {/if}

      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'circuit', id: pc.id })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'circuit', id: pc.id }))}>
        <span class="k">{t('target.circuit')}</span>
        <span class="v">
          <span class="val">{t('circuit.title', { letter: letterOf(pc.id) })}</span>
          <span class="d">{circuitProtectionBrief(pc)}</span>
          <span class="ic">›</span>
        </span>
      </div>

      <!-- Plus de détails (replié) -->
      <details class="more-sec">
        <summary>
          {t('detail.more')}
          <span class="msum">{k?.socket ? socketMoreParts.join(' · ') : (p.note || t('detail.noNote'))}</span>
        </summary>
        <div class="more-body">
          {#if k?.socket}
            <div class="r" class:open={openRow === 's-qty'} class:up={openRow === 's-qty' && popUp} class:flash={isFlashed('s-qty')}
              data-row="s-qty" role="button" tabindex="0"
              onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('s-qty', e.currentTarget); }}
              onkeydown={(e) => onRowKey(e, () => togglePop('s-qty', e.currentTarget as HTMLElement))}>
              <span class="k">{t('detail.boxes')}</span>
              <span class="v"><span class="val">x{p.quantity}</span><span class="d">{t('detail.identical')}</span><span class="ic">▾</span></span>
              {#if openRow === 's-qty'}
                <div class="pop">
                  <div class="lbl">{t('point.boxes')}</div>
                  <div class="seg">
                    {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}
                      <button type="button" class:on={p.quantity === n} onclick={() => runAndFlash('s-qty', { type: 'set_quantity', point: p.id, quantity: n }, true)}>x{n}</button>
                    {/each}
                  </div>
                </div>
              {/if}
            </div>
            {#if p.quantity > 1}
              <div class="r tog indent" class:flash={isFlashed('s-side')}
                role="switch" aria-checked={p.side_by_side} tabindex="0"
                onclick={() => runAndFlash('s-side', { type: 'set_side_by_side', point: p.id, on: !p.side_by_side })}
                onkeydown={(e) => onRowKey(e, () => runAndFlash('s-side', { type: 'set_side_by_side', point: p.id, on: !p.side_by_side }))}>
                <span class="k">{t('detail.sideBySide')}</span>
                <span class="v"><span class="val">{t(p.side_by_side ? 'detail.yes' : 'detail.no')}</span><span class="d">{t(p.side_by_side ? 'detail.groupYes' : 'detail.groupNo', { n: p.quantity })}</span><i class="sw" class:on={p.side_by_side}></i></span>
              </div>
            {/if}
          {/if}

          <!-- Note -->
          <div class="r" class:empty={!p.note && editRow !== 'p-note'} class:flash={isFlashed('p-note')}
            role="button" tabindex="0"
            onclick={() => { if (editRow !== 'p-note') startEdit('p-note', p.note ?? ''); }}
            onkeydown={(e) => onRowKey(e, () => startEdit('p-note', p.note ?? ''))}>
            <span class="k">{t('detail.note')}</span>
            <span class="v">
              {#if editRow === 'p-note'}
                <input class="inline-inp" type="text" maxlength={MAX_NOTE_CHARS} placeholder={t('note.placeholder')} bind:value={editDraft} use:focusSelect
                  onblur={() => commitText('p-note', (v) => onrun({ type: 'set_note', point: p.id, note: v }))}
                  onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
              {:else}
                <span class="val">{p.note || t('detail.add')}</span><span class="ic">✎</span>
              {/if}
            </span>
          </div>

          {#if k?.official === null || (k?.light && p.waterproof) || (k?.socket && view.scene.legend.includes('socket/1:' + SOCKET_OPTIONS.filter((o) => p[o]).map((o) => SOCKET_LETTER[o]).join('')))}
            <p class="muted-note">{t('point.legend')}</p>
          {/if}
        </div>
      </details>

    <!-- ═══════════════════════ CIRCUIT ═══════════════════════ -->
    {:else if selCircuit}
      {@const c = selCircuit}
      {@const fed = fedBoard(c.id)}
      {@const up = circuitUpstream(c)}
      {@const cFindings = circuitFindings(c.id)}
      {@const brkBad = cFindings.some((f) => f.code === 'breaker_too_high' || f.code === 'breaker_above_feed' || f.code === 'mixed_breaker_advice')}
      {@const cabBad = cFindings.some((f) => f.code === 'socket_section_too_small' || f.code === 'conductors_inconsistent' || f.code === 'wires_need_conduit' || f.code === 'breaker_too_high')}
      {@const peBad = cFindings.some((f) => f.code === 'missing_protective_conductor')}
      {@const fireBad = cFindings.some((f) => f.code === 'fire_class_fca')}
      {@const moreSummary = [
        ka(c.breaking_ka_x10),
        c.three_phase ? t('detail.threePhase') : '',
        c.rcd ? `diff. ${c.rcd.sensitivity_ma} mA` : '',
        c.protective ? t('detail.peYesSum') : t('detail.peNoSum'),
        c.length_m ? `${c.length_m} m` : '',
        c.fire_class ?? '',
        c.old_part ? t('detail.oldPartSum') : '',
      ].filter(Boolean).join(' · ')}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo(up.target)}>{up.label}</button>
        <span>›</span>
        <span class="cur">{t('circuit.title', { letter: letterOf(c.id) })}</span>
      </p>

      <div class="head">
        <span class="badge" class:warn={cFindings.length > 0}>{letterOf(c.id)}</span>
        <div class="t">
          <span class="kind">{t('target.circuit')}</span>
          <h2>{t('circuit.title', { letter: letterOf(c.id) })}</h2>
          <div class="sub">{circuitSubtitle(c)}</div>
        </div>
      </div>

      {@render findingsBanner(cFindings, t('detail.okCircuit'))}

      <h3>{t('detail.thisCircuit')}</h3>

      <!-- Disjoncteur -->
      <div class="r" class:open={openRow === 'c-brk'} class:up={openRow === 'c-brk' && popUp} class:bad={brkBad} class:flash={isFlashed('c-brk')}
        data-row="c-brk" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-brk', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('c-brk', e.currentTarget as HTMLElement), (dir) => stepBreaker(c, dir))}>
        <span class="k">{t('circuit.breaker')}</span>
        <span class="v">
          <span class="val"><b>{c.curve} {c.breaker_a} A</b></span>
          <span class="d">{t('detail.curveShort.' + c.curve)}</span>
          <span class="ic">▾</span>
        </span>
        {#if openRow === 'c-brk'}
          <div class="pop">
            <div class="lbl">{t('circuit.curveShort')}</div>
            <div class="seg">
              {#each CURVES as k}
                <button type="button" class:on={c.curve === k} onclick={() => runAndFlash('c-brk', { type: 'set_curve', circuit: c.id, curve: k })}>{k}</button>
              {/each}
            </div>
            <div class="lbl">{t('detail.diffRating')} <em>A</em></div>
            <div class="seg">
              {#each (moreBreakers || !COMMON_BREAKERS.includes(c.breaker_a) ? BREAKERS : COMMON_BREAKERS) as a}
                <button type="button" class:on={c.breaker_a === a} onclick={() => runAndFlash('c-brk', { type: 'set_breaker', circuit: c.id, amps: a })}>{a}</button>
              {/each}
              {#if !moreBreakers && COMMON_BREAKERS.includes(c.breaker_a)}
                <button type="button" class="more-btn" title={t('detail.moreValues')} onclick={() => (moreBreakers = true)}>…</button>
              {/if}
            </div>
            <p class="hint">{t('circuit.curve.' + c.curve)}</p>
          </div>
        {/if}
      </div>

      <!-- Câble (Type, Conducteurs, Section + Matériau du tube si dans un tube) -->
      <div class="r" class:open={openRow === 'c-cab'} class:up={openRow === 'c-cab' && popUp} class:bad={cabBad} class:flash={isFlashed('c-cab')}
        data-row="c-cab" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-cab', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('c-cab', e.currentTarget as HTMLElement))}>
        <span class="k">{t('circuit.cableTitle')}</span>
        <span class="v"><span class="val"><b>{circuitCableText(c)}</b></span><span class="ic">▾</span></span>
        {#if openRow === 'c-cab'}
          <div class="pop">
            <div class="lbl">{t('differential.type')}</div>
            <div class="seg wrap">
              {#each view.cables as cable}
                <button type="button" class:on={c.cable === cable} onclick={() => runAndFlash('c-cab', { type: 'set_cable', circuit: c.id, cable })}>{cable}</button>
              {/each}
            </div>
            <p class="hint">{t('cable.' + c.cable)}</p>
            <div class="lbl">{t('circuit.conductorsShort')}</div>
            <div class="seg">
              <button type="button" class:on={c.conductors === null} onclick={() => runAndFlash('c-cab', { type: 'set_conductors', circuit: c.id, conductors: null })}>{t('detail.auto', { n: autoConductors(c) })}</button>
              {#each CONDUCTORS as n}
                <button type="button" class:on={c.conductors === n} onclick={() => runAndFlash('c-cab', { type: 'set_conductors', circuit: c.id, conductors: n })}>{n}</button>
              {/each}
            </div>
            <div class="lbl">{t('circuit.sectionShort')} <em>mm²</em></div>
            <div class="seg">
              {#each (moreSections || !COMMON_SECTIONS.includes(c.section_x10) ? SECTIONS : COMMON_SECTIONS) as x}
                <button type="button" class:on={c.section_x10 === x} onclick={() => runAndFlash('c-cab', { type: 'set_section', circuit: c.id, section_x10: x })}>{sectionStr(x)}</button>
              {/each}
              {#if !moreSections && COMMON_SECTIONS.includes(c.section_x10)}
                <button type="button" class="more-btn" title={t('detail.moreValues')} onclick={() => (moreSections = true)}>…</button>
              {/if}
            </div>
            {#if c.in_conduit}
              <div class="sub">
                <div class="lbl">{t('circuit.conduit')}</div>
                <div class="seg wrap">
                  <button type="button" class:on={!c.conduit} onclick={() => runAndFlash('c-cab', { type: 'set_conduit', circuit: c.id, conduit: null })}>{t('conduit.none')}</button>
                  {#each view.conduits as m (m.key)}
                    <button type="button" class:on={c.conduit === m.key} onclick={() => runAndFlash('c-cab', { type: 'set_conduit', circuit: c.id, conduit: m.key })}>{m.text}</button>
                  {/each}
                </div>
                <p class="hint">{conduitHint(c.conduit ?? null)}</p>
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Pose -->
      <div class="r" class:open={openRow === 'c-pose'} class:up={openRow === 'c-pose' && popUp} class:flash={isFlashed('c-pose')}
        data-row="c-pose" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-pose', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('c-pose', e.currentTarget as HTMLElement))}>
        <span class="k">{t('detail.laying')}</span>
        <span class="v">
          <svg class="pose-ic" viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html layingIcon(marksOf(c.laying, c.in_conduit))}</g></svg>
          <span class="val">{layingText(c.laying, c.in_conduit)}</span>
          <span class="ic">▾</span>
        </span>
        {#if openRow === 'c-pose'}
          <div class="pop">
            <div class="list">
              {#each layingChoices as ch}
                <button type="button" class:on={c.laying === ch.laying && !!c.in_conduit === ch.inConduit}
                  onclick={() => setCircuitLayingChoice(c, ch.laying, ch.inConduit)}>
                  <span class="li-sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html layingIcon(marksOf(ch.laying, ch.inConduit))}</g></svg>{ch.label}</span>
                </button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <!-- Nom du circuit -->
      <div class="r" class:empty={!c.name && editRow !== 'c-name'} class:flash={isFlashed('c-name')}
        role="button" tabindex="0"
        onclick={() => { if (editRow !== 'c-name') startEdit('c-name', c.name); }}
        onkeydown={(e) => onRowKey(e, () => startEdit('c-name', c.name))}>
        <span class="k">{t('detail.name')}</span>
        <span class="v">
          {#if editRow === 'c-name'}
            <input class="inline-inp" type="text" maxlength="60" bind:value={editDraft} use:focusSelect
              onblur={() => commitText('c-name', (v) => onrun({ type: 'rename_circuit', circuit: c.id, name: v }))}
              onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
          {:else}
            <span class="val">{c.name || t('detail.add')}</span><span class="ic">✎</span>
          {/if}
        </span>
      </div>

      <!-- Contexte (purement informatif, lien › vers le parent) -->
      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo(up.target)}
        onkeydown={(e) => onRowKey(e, () => jumpTo(up.target))}>
        <span class="k">{t('move.protectedBy')}</span>
        <span class="v">
          <span class="val">{up.label}</span>
          {#if up.sub}<span class="d">{up.sub}</span>{/if}
          <span class="ic">›</span>
        </span>
      </div>

      {#if fed}
        <div class="r nav" role="button" tabindex="0"
          onclick={() => jumpTo({ t: 'board', id: fed.id })}
          onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'board', id: fed.id }))}>
          <span class="k">{t('detail.feedsBoard')}</span>
          <span class="v"><span class="val">{fed.name}</span><span class="ic">›</span></span>
        </div>
      {:else}
        <div class="r ro">
          <span class="k">{t('detail.elements')}</span>
          <span class="v"><span class="val">{circuitElementsRange(c)}</span><span class="d">{t('detail.calculated')}</span></span>
        </div>
      {/if}

      <!-- Plus de détails (replié) -->
      <details class="more-sec">
        <summary>
          {t('detail.more')}
          <span class="msum" class:bad={peBad || fireBad}>{moreSummary}</span>
        </summary>
        <div class="more-body">
          <!-- Pouvoir de coupure -->
          <div class="r" class:open={openRow === 'c-cut'} class:up={openRow === 'c-cut' && popUp} class:flash={isFlashed('c-cut')}
            data-row="c-cut" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-cut', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('c-cut', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.breaking')}</span>
            <span class="v"><span class="val">{ka(c.breaking_ka_x10)}</span><span class="ic">▾</span></span>
            {#if openRow === 'c-cut'}
              <div class="pop">
                <div class="lbl">{t('circuit.breaking')}</div>
                <div class="seg">
                  {#each BREAKING as x}
                    <button type="button" class:on={c.breaking_ka_x10 === x} onclick={() => runAndFlash('c-cut', { type: 'set_breaking_capacity', circuit: c.id, breaking_ka_x10: x }, true)}>{ka(x)}</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <!-- Triphasé (uniquement si le réseau est triphasé) -->
          {#if doc.network !== 'mono230' && doc.network !== 'bi230'}
            <div class="r tog" class:flash={isFlashed('c-tri')}
              role="switch" aria-checked={c.three_phase} tabindex="0"
              onclick={() => runAndFlash('c-tri', { type: 'set_three_phase', circuit: c.id, on: !c.three_phase })}
              onkeydown={(e) => onRowKey(e, () => runAndFlash('c-tri', { type: 'set_three_phase', circuit: c.id, on: !c.three_phase }))}>
              <span class="k">{t('detail.threePhase')}</span>
              <span class="v"><span class="val">{t(c.three_phase ? 'detail.yes' : 'detail.no')}</span><i class="sw" class:on={c.three_phase}></i></span>
            </div>
          {/if}

          <!-- Disjoncteur différentiel -->
          {#if !fed}
            <div class="r tog" class:flash={isFlashed('c-rcbo')}
              role="switch" aria-checked={c.rcd !== null} tabindex="0"
              onclick={() => runAndFlash('c-rcbo', { type: 'set_rcbo', circuit: c.id, rcd: c.rcd ? null : { sensitivity_ma: 30, kind: 'A' } })}
              onkeydown={(e) => onRowKey(e, () => runAndFlash('c-rcbo', { type: 'set_rcbo', circuit: c.id, rcd: c.rcd ? null : { sensitivity_ma: 30, kind: 'A' } }))}>
              <span class="k">{t('detail.rcbo')}</span>
              <span class="v"><span class="val">{t(c.rcd ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.rcboSub')}</span><i class="sw" class:on={c.rcd !== null}></i></span>
            </div>
            {#if c.rcd}
              {@const r = c.rcd}
              <div class="r indent" class:open={openRow === 'c-rcbo-spec'} class:up={openRow === 'c-rcbo-spec' && popUp} class:flash={isFlashed('c-rcbo-spec')}
                data-row="c-rcbo-spec" role="button" tabindex="0"
                onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-rcbo-spec', e.currentTarget); }}
                onkeydown={(e) => onRowKey(e, () => togglePop('c-rcbo-spec', e.currentTarget as HTMLElement))}>
                <span class="k">{t('differential.sensitivity')}</span>
                <span class="v"><span class="val"><b>{r.sensitivity_ma} mA · Type {r.kind}</b></span><span class="ic">▾</span></span>
                {#if openRow === 'c-rcbo-spec'}
                  <div class="pop">
                    <div class="lbl">{t('differential.sensitivity')}</div>
                    <div class="seg">
                      {#each RCBO_SENSITIVITIES as x}
                        <button type="button" class:on={r.sensitivity_ma === x} onclick={() => runAndFlash('c-rcbo-spec', { type: 'set_rcbo', circuit: c.id, rcd: { ...r, sensitivity_ma: x } })}>{x} mA</button>
                      {/each}
                    </div>
                    <div class="lbl">{t('differential.type')}</div>
                    <div class="seg">
                      {#each RCD_TYPES as k}
                        <button type="button" class:on={r.kind === k} onclick={() => runAndFlash('c-rcbo-spec', { type: 'set_rcbo', circuit: c.id, rcd: { ...r, kind: k } })}>{k}</button>
                      {/each}
                    </div>
                  </div>
                {/if}
              </div>
            {/if}
          {/if}

          <!-- Vert-jaune -->
          <div class="r tog" class:bad={peBad} class:flash={isFlashed('c-pe')}
            role="switch" aria-checked={c.protective} tabindex="0"
            onclick={() => runAndFlash('c-pe', { type: 'set_protective_conductor', circuit: c.id, on: !c.protective })}
            onkeydown={(e) => onRowKey(e, () => runAndFlash('c-pe', { type: 'set_protective_conductor', circuit: c.id, on: !c.protective }))}>
            <span class="k">{t('detail.pe')}</span>
            <span class="v"><span class="val">{t(c.protective ? 'detail.yes' : 'detail.no')}</span><i class="sw" class:on={c.protective}></i></span>
          </div>

          <!-- Longueur -->
          <div class="r" class:empty={!c.length_m && editRow !== 'c-len'} class:flash={isFlashed('c-len')}
            role="button" tabindex="0"
            onclick={() => { if (editRow !== 'c-len') startEdit('c-len', c.length_m ? String(c.length_m) : ''); }}
            onkeydown={(e) => onRowKey(e, () => startEdit('c-len', c.length_m ? String(c.length_m) : ''))}>
            <span class="k">{t('detail.length')}</span>
            <span class="v">
              {#if editRow === 'c-len'}
                <input class="inline-inp" type="text" inputmode="numeric" maxlength="4" bind:value={editDraft} use:focusSelect
                  onblur={() => commitText('c-len', (v) => onrun({ type: 'set_length', circuit: c.id, length_m: metres(v) }))}
                  onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
                <span class="d">m</span>
              {:else}
                <span class="val">{c.length_m ? `${c.length_m} m` : t('detail.add')}</span><span class="ic">✎</span>
              {/if}
            </span>
          </div>

          <!-- Aide de calcul : longueur maximale protégée (docs/adr/0051), à l'écran seulement, jamais une règle. -->
          {#each view.protected.filter((x) => x.circuit === c.id) as pl (pl.circuit)}
            <div class="calc" class:over={pl.over} role="note">
              <p>{t(pl.over ? 'calc.length.over' : 'calc.length.max', { max: pl.max_m, length: c.length_m ?? 0 })}</p>
              <details>
                <summary>{t('calc.length.how')}</summary>
                <p>{t('calc.length.hypotheses', { ia: pl.trip_a, curve: c.curve, rating: c.breaker_a })}</p>
              </details>
            </div>
          {/each}

          <!-- Feu -->
          <div class="r" class:empty={!c.fire_class} class:bad={fireBad} class:open={openRow === 'c-fire'} class:up={openRow === 'c-fire' && popUp} class:flash={isFlashed('c-fire')}
            data-row="c-fire" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('c-fire', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('c-fire', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.fire')}</span>
            <span class="v"><span class="val">{c.fire_class || t('circuit.fireUnknown')}</span><span class="ic">▾</span></span>
            {#if openRow === 'c-fire'}
              <div class="pop">
                <div class="list">
                  <button type="button" class:on={!c.fire_class} onclick={() => runAndFlash('c-fire', { type: 'set_fire_class', circuit: c.id, fire_class: null }, true)}>{t('circuit.fireUnknown')}</button>
                  {#each FIRE_CLASSES as f}
                    <button type="button" class:on={c.fire_class === f} onclick={() => runAndFlash('c-fire', { type: 'set_fire_class', circuit: c.id, fire_class: f }, true)}>{f}</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <!-- Partie ancienne -->
          <div class="r tog" class:flash={isFlashed('c-old')}
            role="switch" aria-checked={!!c.old_part} tabindex="0"
            onclick={() => runAndFlash('c-old', { type: 'set_old_part', circuit: c.id, on: !c.old_part })}
            onkeydown={(e) => onRowKey(e, () => runAndFlash('c-old', { type: 'set_old_part', circuit: c.id, on: !c.old_part }))}>
            <span class="k">{t('detail.oldPart')}</span>
            <span class="v"><span class="val">{t(c.old_part ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.oldPartSub')}</span><i class="sw" class:on={!!c.old_part}></i></span>
          </div>

          {#if !fed && c.branches.length === 0}
            <div class="inline-act">
              <button class="act-btn" type="button" onclick={() => onaddboard(c.id)}>{t('board.add')}</button>
            </div>
          {/if}
        </div>
      </details>

    <!-- ═══════════════════════ DIFFÉRENTIEL ═══════════════════════ -->
    {:else if selDiff}
      {@const d = selDiff}
      {@const dNum = diffNumber(d)}
      {@const dFindings = diffFindings(d.id)}
      {@const parentDiff = d.parent !== null ? doc.differentials.find((x) => x.id === d.parent) ?? null : null}
      {@const dCircuitsCount = doc.circuits.filter((c) => c.differential === d.id).length}
      {@const upTarget: Target = parentDiff ? { t: 'differential', id: parentDiff.id } : d.board === doc.boards[0]?.id ? { t: 'meter', id: 0 } : { t: 'board', id: d.board }}
      {@const upLabel = parentDiff ? t('detail.diffTitle', { n: diffNumber(parentDiff) }) : d.board === doc.boards[0]?.id ? t('target.meter') : boardName(d.board)}
      {@const upSub = parentDiff ? `${parentDiff.sensitivity_ma} mA` : ''}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo(upTarget)}>{upLabel}</button>
        <span>›</span>
        <span class="cur">{t('detail.diffTitle', { n: dNum })}</span>
      </p>

      <div class="head">
        <span class="badge" class:warn={dFindings.length > 0}>Δ</span>
        <div class="t">
          <span class="kind">{t('target.differential')}</span>
          <h2>{t('detail.diffTitle', { n: dNum })}</h2>
          <div class="sub">{[d.name, t(dCircuitsCount === 1 ? 'home.circuit' : 'home.circuits', { n: dCircuitsCount })].filter(Boolean).join(' · ')}</div>
        </div>
      </div>

      {@render findingsBanner(dFindings, t('detail.okDiff'))}

      <h3>{t('detail.thisDiff')}</h3>

      <!-- Calibre groupé (Sensibilité · Intensité · Type) -->
      <div class="r" class:open={openRow === 'd-spec'} class:up={openRow === 'd-spec' && popUp} class:bad={dFindings.some((f) => f.code === 'head_rating_too_low' || f.code === 'pv_reinjection_rating')} class:flash={isFlashed('d-spec')}
        data-row="d-spec" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('d-spec', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('d-spec', e.currentTarget as HTMLElement))}>
        <span class="k">{t('detail.diffRating')}</span>
        <span class="v"><span class="val"><b>{d.rating_a} A · {d.sensitivity_ma} mA · Type {d.kind}</b></span><span class="ic">▾</span></span>
        {#if openRow === 'd-spec'}
          <div class="pop">
            <div class="lbl">{t('differential.sensitivity')}</div>
            <div class="seg">
              {#each SENSITIVITIES as s}
                <button type="button" class:on={d.sensitivity_ma === s} onclick={() => runAndFlash('d-spec', { type: 'set_differential', differential: d.id, sensitivity_ma: s, kind: d.kind, rating_a: d.rating_a })}>{s} mA</button>
              {/each}
            </div>
            <div class="lbl">{t('differential.rating')}</div>
            <div class="seg">
              {#each RATINGS as a}
                <button type="button" class:on={d.rating_a === a} onclick={() => runAndFlash('d-spec', { type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: d.kind, rating_a: a })}>{a} A</button>
              {/each}
            </div>
            <div class="lbl">{t('differential.type')}</div>
            <div class="seg">
              {#each ['A', 'B'] as const as k}
                <button type="button" class:on={d.kind === k} onclick={() => runAndFlash('d-spec', { type: 'set_differential', differential: d.id, sensitivity_ma: d.sensitivity_ma, kind: k, rating_a: d.rating_a })}>Type {k}</button>
              {/each}
            </div>
            <p class="hint">{d.kind === 'B' ? t('detail.diffTypeBHint') : t('detail.diffTypeAHint')}</p>
          </div>
        {/if}
      </div>

      <!-- Nom -->
      <div class="r" class:empty={!d.name && editRow !== 'd-name'} class:flash={isFlashed('d-name')}
        role="button" tabindex="0"
        onclick={() => { if (editRow !== 'd-name') startEdit('d-name', d.name ?? ''); }}
        onkeydown={(e) => onRowKey(e, () => startEdit('d-name', d.name ?? ''))}>
        <span class="k">{t('detail.name')}</span>
        <span class="v">
          {#if editRow === 'd-name'}
            <input class="inline-inp" type="text" maxlength={MAX_DIFFERENTIAL_NAME} placeholder={t('differential.namePlaceholder')} bind:value={editDraft} use:focusSelect
              onblur={() => commitText('d-name', (v) => onrun({ type: 'rename_differential', differential: d.id, name: v }))}
              onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
          {:else}
            <span class="val">{d.name || t('detail.add')}</span><span class="ic">✎</span>
          {/if}
        </span>
      </div>

      <!-- Contexte (informatif) -->
      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo(upTarget)}
        onkeydown={(e) => onRowKey(e, () => jumpTo(upTarget))}>
        <span class="k">{t('move.placedUnder')}</span>
        <span class="v">
          <span class="val">{upLabel}</span>
          {#if upSub}<span class="d">{upSub}</span>{/if}
          <span class="ic">›</span>
        </span>
      </div>

      <div class="r ro">
        <span class="k">{t('detail.diffCircuits')}</span>
        <span class="v"><span class="val">{diffCircuitsRange(d)}</span><span class="d">{t('detail.calculated')}</span></span>
      </div>

    <!-- ═══════════════════════ DÉRIVATION ═══════════════════════ -->
    {:else if selBranch}
      {@const { c: bc, b, j } = selBranch}
      {@const bLabels = branchLabels(b)}
      {@const bDevices = view.devices.filter((d) => !d.light_only || d.key === b.device || b.items.some(switchable))}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo({ t: 'circuit', id: bc.id })}>{t('circuit.title', { letter: letterOf(bc.id) })}</button>
        <span>›</span>
        <span class="cur">{t('detail.branchNum', { n: j + 1 })}</span>
      </p>

      <div class="head">
        <span class="badge line">─</span>
        <div class="t">
          <span class="kind">{t('target.branch')}</span>
          <h2>{t('detail.branchHeading', { n: j + 1 })}</h2>
          <div class="sub">{[bLabels, b.items.length === 1 ? t('detail.elementsCountOne') : t('detail.elementsCount', { n: b.items.length })].filter(Boolean).join(' · ')}</div>
        </div>
      </div>

      {@render findingsBanner([], t('detail.ok'))}

      <h3>{t('branch.items')}</h3>
      <ul class="items-list">
        {#each b.items as item (item.id)}
          {@const iLabel = pointLabel(item.id)}
          {@const where = placedWhere({ t: 'point', id: item.id })}
          <li>
            <button type="button" onclick={() => jumpTo({ t: 'point', id: item.id })}>
              {#if iLabel}<span class="ref">{iLabel}</span>{:else}<span class="ref sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg(item.kind, item.per_box)}</g></svg></span>{/if}
              <span class="iname">{t('kind.' + item.kind)}</span>
              <span class="where" class:warn={!where}>{where || t('detail.toPlace')}</span>
              <span class="go">›</span>
            </button>
          </li>
        {/each}
      </ul>

      <h3>{t('detail.thisBranch')}</h3>

      <!-- Câble propre -->
      <div class="r tog" class:flash={isFlashed('br-seg')}
        role="switch" aria-checked={b.segment !== null} tabindex="0"
        onclick={() => setSegment(b, b.segment ? null : {}, bc, 'br-seg')}
        onkeydown={(e) => onRowKey(e, () => setSegment(b, b.segment ? null : {}, bc, 'br-seg'))}>
        <span class="k">{t('detail.ownCable')}</span>
        <span class="v"><span class="val">{t(b.segment ? 'detail.yes' : 'detail.no')}</span>{#if !b.segment}<span class="d">{t('detail.circuitCableSub')}</span>{/if}<i class="sw" class:on={b.segment !== null}></i></span>
      </div>

      {#if b.segment}
        {@const sg = b.segment}
        <div class="r indent" class:open={openRow === 'br-cab'} class:up={openRow === 'br-cab' && popUp} class:flash={isFlashed('br-cab')}
          data-row="br-cab" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('br-cab', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('br-cab', e.currentTarget as HTMLElement))}>
          <span class="k">{t('circuit.cableTitle')}</span>
          <span class="v"><span class="val"><b>{sg.cable} {sectionMm2(sg.section_x10)}</b></span><span class="ic">▾</span></span>
          {#if openRow === 'br-cab'}
            <div class="pop">
              <div class="lbl">{t('differential.type')}</div>
              <div class="seg wrap">
                {#each view.cables as cable}
                  <button type="button" class:on={sg.cable === cable} onclick={() => setSegment(b, { cable }, bc, 'br-cab')}>{cable}</button>
                {/each}
              </div>
              <p class="hint">{t('cable.' + sg.cable)}</p>
              <div class="lbl">{t('circuit.sectionShort')} <em>mm²</em></div>
              <div class="seg wrap">
                {#each SECTIONS as x}
                  <button type="button" class:on={sg.section_x10 === x} onclick={() => setSegment(b, { section_x10: x }, bc, 'br-cab')}>{sectionStr(x)}</button>
                {/each}
              </div>
            </div>
          {/if}
        </div>

        <div class="r indent" class:open={openRow === 'br-pose'} class:up={openRow === 'br-pose' && popUp} class:flash={isFlashed('br-pose')}
          data-row="br-pose" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('br-pose', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('br-pose', e.currentTarget as HTMLElement))}>
          <span class="k">{t('detail.laying')}</span>
          <span class="v"><span class="val">{layingText(sg.laying, sg.in_conduit)}</span><span class="ic">▾</span></span>
          {#if openRow === 'br-pose'}
            <div class="pop">
              <div class="list">
                {#each layingChoices as ch}
                  <button type="button" class:on={sg.laying === ch.laying && !!sg.in_conduit === ch.inConduit}
                    onclick={() => setSegment(b, { laying: ch.laying, in_conduit: ch.inConduit }, bc, 'br-pose', true)}>{ch.label}</button>
                {/each}
              </div>
            </div>
          {/if}
        </div>

        <div class="r indent" class:empty={!sg.length_m && editRow !== 'br-len'} class:flash={isFlashed('br-len')}
          role="button" tabindex="0"
          onclick={() => { if (editRow !== 'br-len') startEdit('br-len', sg.length_m ? String(sg.length_m) : ''); }}
          onkeydown={(e) => onRowKey(e, () => startEdit('br-len', sg.length_m ? String(sg.length_m) : ''))}>
          <span class="k">{t('detail.length')}</span>
          <span class="v">
            {#if editRow === 'br-len'}
              <input class="inline-inp" type="text" inputmode="numeric" maxlength="4" bind:value={editDraft} use:focusSelect
                onblur={() => commitText('br-len', (v) => setSegment(b, { length_m: metres(v) }, bc, 'br-len'))}
                onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
              <span class="d">m</span>
            {:else}
              <span class="val">{sg.length_m ? `${sg.length_m} m` : t('detail.add')}</span><span class="ic">✎</span>
            {/if}
          </span>
        </div>
      {/if}

      <!-- Appareil du tableau -->
      <div class="r" class:empty={!b.device} class:open={openRow === 'br-dev'} class:up={openRow === 'br-dev' && popUp} class:flash={isFlashed('br-dev')}
        data-row="br-dev" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('br-dev', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('br-dev', e.currentTarget as HTMLElement))}>
        <span class="k">{t('detail.device')}</span>
        <span class="v">
          <span class="val">{b.device ? t('kind.device_' + b.device) : t('detail.none')}</span>
          {#if !b.device}<span class="d">{t('detail.deviceSub')}</span>{/if}
          <span class="ic">▾</span>
        </span>
        {#if openRow === 'br-dev'}
          <div class="pop">
            <div class="list">
              <button type="button" class:on={!b.device} onclick={() => runAndFlash('br-dev', { type: 'set_device', branch: b.id, device: null }, true)}>{t('point.noDevice')}</button>
              {#each bDevices as d (d.key)}
                <button type="button" class:on={b.device === d.key} onclick={() => runAndFlash('br-dev', { type: 'set_device', branch: b.id, device: d.key }, true)}>{t('kind.device_' + d.key)}</button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      {#if b.device === 'teleswitch' || b.device === 'timer'}
        <div class="r indent" class:open={openRow === 'br-btns'} class:up={openRow === 'br-btns' && popUp} class:flash={isFlashed('br-btns')}
          data-row="br-btns" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('br-btns', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('br-btns', e.currentTarget as HTMLElement))}>
          <span class="k">{t('detail.buttons')}</span>
          <span class="v"><span class="val">{b.buttons}</span><span class="d">{t('detail.buttonsSub')}</span><span class="ic">▾</span></span>
          {#if openRow === 'br-btns'}
            <div class="pop">
              <div class="lbl">{t('branch.buttons')}</div>
              <div class="seg five">
                {#each (b.device === 'timer' ? [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] : [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]) as n}
                  <button type="button" class:on={b.buttons === n} onclick={() => runAndFlash('br-btns', { type: 'set_buttons', branch: b.id, buttons: n }, true)}>{n}</button>
                {/each}
              </div>
              <p class="hint">{t(b.device === 'timer' ? 'branch.buttonsHelpTimer' : 'branch.buttonsHelp')}</p>
            </div>
          {/if}
        </div>
      {/if}

      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'circuit', id: bc.id })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'circuit', id: bc.id }))}>
        <span class="k">{t('target.circuit')}</span>
        <span class="v">
          <span class="val">{t('circuit.title', { letter: letterOf(bc.id) })}</span>
          <span class="d">{bc.curve} {bc.breaker_a} A · {circuitCableShort(bc)}</span>
          <span class="ic">›</span>
        </span>
      </div>

    <!-- ═══════════════════════ APPAREIL DE TABLEAU ═══════════════════════ -->
    {:else if selDevice}
      {@const { c: dc, b, j } = selDevice}
      {@const bDevices = view.devices.filter((d) => !d.light_only || d.key === b.device || b.items.some(switchable))}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo({ t: 'circuit', id: dc.id })}>{t('circuit.title', { letter: letterOf(dc.id) })}</button>
        <span>›</span>
        <button type="button" onclick={() => jumpTo({ t: 'branch', id: b.id })}>{t('detail.branchNum', { n: j + 1 })}</button>
        <span>›</span>
        <span class="cur">{t('kind.device_' + b.device)}</span>
      </p>

      <div class="head">
        <span class="badge sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg('device_' + b.device)}</g></svg></span>
        <div class="t">
          <span class="kind">{t('target.device')}</span>
          <h2>{t('kind.device_' + b.device)}</h2>
          <div class="sub">{t('device.where', { labels: branchLabels(b), letter: letterOf(dc.id) }).trim()}</div>
        </div>
      </div>

      <h3>{t('detail.thisDevice')}</h3>
      <div class="r" class:open={openRow === 'dev-kind'} class:up={openRow === 'dev-kind' && popUp} class:flash={isFlashed('dev-kind')}
        data-row="dev-kind" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('dev-kind', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('dev-kind', e.currentTarget as HTMLElement))}>
        <span class="k">{t('differential.type')}</span>
        <span class="v"><span class="val">{t('kind.device_' + b.device)}</span><span class="ic">▾</span></span>
        {#if openRow === 'dev-kind'}
          <div class="pop">
            <div class="list">
              {#each bDevices as d (d.key)}
                <button type="button" class:on={b.device === d.key} onclick={() => runAndFlash('dev-kind', { type: 'set_device', branch: b.id, device: d.key }, true)}>{t('kind.device_' + d.key)}</button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      {#if b.device === 'teleswitch' || b.device === 'timer'}
        <div class="r indent" class:open={openRow === 'dev-btns'} class:up={openRow === 'dev-btns' && popUp} class:flash={isFlashed('dev-btns')}
          data-row="dev-btns" role="button" tabindex="0"
          onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('dev-btns', e.currentTarget); }}
          onkeydown={(e) => onRowKey(e, () => togglePop('dev-btns', e.currentTarget as HTMLElement))}>
          <span class="k">{t('detail.buttons')}</span>
          <span class="v"><span class="val">{b.buttons}</span><span class="d">{t('detail.buttonsSub')}</span><span class="ic">▾</span></span>
          {#if openRow === 'dev-btns'}
            <div class="pop">
              <div class="lbl">{t('branch.buttons')}</div>
              <div class="seg five">
                {#each (b.device === 'timer' ? [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] : [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]) as n}
                  <button type="button" class:on={b.buttons === n} onclick={() => runAndFlash('dev-btns', { type: 'set_buttons', branch: b.id, buttons: n }, true)}>{n}</button>
                {/each}
              </div>
              <p class="hint">{t(b.device === 'timer' ? 'branch.buttonsHelpTimer' : 'branch.buttonsHelp')}</p>
            </div>
          {/if}
        </div>
      {/if}

      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'branch', id: b.id })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'branch', id: b.id }))}>
        <span class="k">{t('target.branch')}</span>
        <span class="v"><span class="val">{t('detail.branchHeading', { n: j + 1 })}</span>{#if branchLabels(b)}<span class="d">{branchLabels(b)}</span>{/if}<span class="ic">›</span></span>
      </div>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'circuit', id: dc.id })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'circuit', id: dc.id }))}>
        <span class="k">{t('target.circuit')}</span>
        <span class="v"><span class="val">{t('circuit.title', { letter: letterOf(dc.id) })}</span><span class="d">{dc.curve} {dc.breaker_a} A</span><span class="ic">›</span></span>
      </div>

    <!-- ═══════════════════════ TABLEAU ═══════════════════════ -->
    {:else if selBoard}
      {@const b = selBoard}
      {@const me = { t: 'board', id: b.id } as Target}
      {@const diffCount = doc.differentials.filter((d) => d.board === b.id).length}
      {@const cirCount = doc.circuits.filter((c) => c.differential === b.id || doc.differentials.some((d) => d.id === c.differential && d.board === b.id)).length}

      {#if b.feed !== null}
        <p class="crumbs">
          <button type="button" onclick={() => jumpTo({ t: 'circuit', id: b.feed! })}>{t('circuit.title', { letter: letterOf(b.feed) })}</button>
          <span>›</span>
          <span class="cur">{boardName(b.id)}</span>
        </p>
      {/if}

      <div class="head">
        <span class="badge">T</span>
        <div class="t">
          <span class="kind">{t('target.board')}</span>
          <h2>{boardName(b.id)}</h2>
          <div class="sub">{@render planStatus(me)}</div>
        </div>
      </div>

      <h3>{t('detail.thisBoard')}</h3>
      <div class="r" class:empty={!b.name && editRow !== 'bo-name'} class:flash={isFlashed('bo-name')}
        role="button" tabindex="0"
        onclick={() => { if (editRow !== 'bo-name') startEdit('bo-name', b.name); }}
        onkeydown={(e) => onRowKey(e, () => startEdit('bo-name', b.name))}>
        <span class="k">{t('detail.name')}</span>
        <span class="v">
          {#if editRow === 'bo-name'}
            <input class="inline-inp" type="text" maxlength="40" placeholder={b.feed === null ? t('board.main') : ''} bind:value={editDraft} use:focusSelect
              onblur={() => commitText('bo-name', (v) => onrun({ type: 'rename_board', board: b.id, name: v }))}
              onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
          {:else}
            <span class="val">{b.name || (b.feed === null ? t('board.main') : t('detail.add'))}</span><span class="ic">✎</span>
          {/if}
        </span>
      </div>

      <h3>{t('detail.context')}</h3>
      {#if b.feed !== null}
        {@const feedId = b.feed}
        <div class="r nav" role="button" tabindex="0"
          onclick={() => jumpTo({ t: 'circuit', id: feedId })}
          onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'circuit', id: feedId }))}>
          <span class="k">{t('detail.fedBy')}</span>
          <span class="v"><span class="val">{t('circuit.title', { letter: letterOf(feedId) })}</span><span class="ic">›</span></span>
        </div>
      {:else}
        <div class="r nav" role="button" tabindex="0"
          onclick={() => jumpTo({ t: 'meter', id: 0 })}
          onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'meter', id: 0 }))}>
          <span class="k">{t('supply.title')}</span>
          <span class="v"><span class="val">{t('target.meter')}</span><span class="ic">›</span></span>
        </div>
      {/if}
      <div class="r ro">
        <span class="k">{t('detail.diffCircuits')}</span>
        <span class="v"><span class="val">{t(cirCount === 1 ? 'home.circuit' : 'home.circuits', { n: cirCount })}</span><span class="d">{diffCount} Δ</span></span>
      </div>
      {#if b.feed !== null && (doc.circuits.some((c) => c.differential === b.id) || diffCount > 0)}
        <p class="muted-note">{t('board.removeHelp')}</p>
      {/if}

    <!-- ═══════════════════════ COMPTEUR & ARRIVÉE ═══════════════════════ -->
    {:else if selected.t === 'meter'}
      {@const sp = doc.supply}
      {@const live = supplyLiveConductors()}
      {@const spCond = sp.conductors ?? live}
      {@const supplyFindings = view.findings.filter((f) => f.code === 'supply_fire_class_fca')}
      {@const meterMoreParts = [
        sp.fire_class ?? '',
        sp.meter_a ? `${sp.meter_a} A` : '',
        sp.street ? sp.street.cable : '',
      ].filter(Boolean)}

      <div class="head">
        <span class="badge">kWh</span>
        <div class="t">
          <span class="kind">{t('supply.title')}</span>
          <h2>{t('target.meter')}</h2>
          <div class="sub">{t('network.' + doc.network)}</div>
        </div>
      </div>

      {@render findingsBanner(supplyFindings, t('detail.ok'))}

      <h3>{t('detail.networkSection')}</h3>
      <div class="r" class:open={openRow === 'm-net'} class:up={openRow === 'm-net' && popUp} class:flash={isFlashed('m-net')}
        data-row="m-net" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-net', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('m-net', e.currentTarget as HTMLElement))}>
        <span class="k">{t('network.label')}</span>
        <span class="v"><span class="val"><b>{t('network.short.' + doc.network)}</b></span><span class="ic">▾</span></span>
        {#if openRow === 'm-net'}
          <div class="pop">
            <div class="list">
              {#each NETWORKS as n}
                <button type="button" class:on={doc.network === n} onclick={() => runAndFlash('m-net', { type: 'set_network', network: n }, true)}>{t('network.' + n)}</button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <div class="r tog" class:flash={isFlashed('m-surge')}
        role="switch" aria-checked={doc.surge} tabindex="0"
        onclick={() => runAndFlash('m-surge', { type: 'set_surge', on: !doc.surge })}
        onkeydown={(e) => onRowKey(e, () => runAndFlash('m-surge', { type: 'set_surge', on: !doc.surge }))}>
        <span class="k">{t('detail.surge')}</span>
        <span class="v"><span class="val">{t(doc.surge ? 'detail.yes' : 'detail.no')}</span><i class="sw" class:on={doc.surge}></i></span>
      </div>

      <h3>{t('detail.supplySection')}</h3>
      <div class="r" class:open={openRow === 'm-cab'} class:up={openRow === 'm-cab' && popUp} class:flash={isFlashed('m-cab')}
        data-row="m-cab" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-cab', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('m-cab', e.currentTarget as HTMLElement))}>
        <span class="k">{t('circuit.cableTitle')}</span>
        <span class="v"><span class="val"><b>{sp.cable} {spCond}×{sectionStr(sp.section_x10)}</b></span><span class="ic">▾</span></span>
        {#if openRow === 'm-cab'}
          <div class="pop">
            <div class="lbl">{t('differential.type')}</div>
            <div class="seg wrap">
              {#each view.cables as cable}
                <button type="button" class:on={sp.cable === cable} onclick={() => setSupply({ cable }, 'm-cab')}>{cable}</button>
              {/each}
            </div>
            <p class="hint">{t('cable.' + sp.cable)}</p>
            <div class="lbl">{t('circuit.conductorsShort')}</div>
            <div class="seg">
              <button type="button" class:on={sp.conductors === null} onclick={() => setSupply({ conductors: null }, 'm-cab')}>{t('detail.auto', { n: live })}</button>
              {#each CONDUCTORS.filter((n) => n >= live) as n}
                <button type="button" class:on={sp.conductors === n} onclick={() => setSupply({ conductors: n }, 'm-cab')}>{n}</button>
              {/each}
            </div>
            <div class="lbl">{t('circuit.sectionShort')} <em>mm²</em></div>
            <div class="seg">
              {#each SUPPLY_SECTIONS as x}
                <button type="button" class:on={sp.section_x10 === x} onclick={() => setSupply({ section_x10: x }, 'm-cab')}>{sectionStr(x)}</button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <div class="r" class:open={openRow === 'm-pose'} class:up={openRow === 'm-pose' && popUp} class:flash={isFlashed('m-pose')}
        data-row="m-pose" role="button" tabindex="0"
        onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-pose', e.currentTarget); }}
        onkeydown={(e) => onRowKey(e, () => togglePop('m-pose', e.currentTarget as HTMLElement))}>
        <span class="k">{t('detail.laying')}</span>
        <span class="v"><span class="val">{layingText(sp.laying, sp.in_conduit)}</span><span class="ic">▾</span></span>
        {#if openRow === 'm-pose'}
          <div class="pop">
            <div class="list">
              {#each layingChoices as ch}
                <button type="button" class:on={sp.laying === ch.laying && !!sp.in_conduit === ch.inConduit}
                  onclick={() => setSupply({ laying: ch.laying, in_conduit: ch.inConduit }, 'm-pose', true)}>{ch.label}</button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'earth', id: 0 })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'earth', id: 0 }))}>
        <span class="k">{t('target.earth')}</span>
        <span class="v">
          <span class="val">{sp.earth_ohm_x10 !== null ? `R = ${earthTextValue(sp.earth_ohm_x10)} Ω` : t('supply.earthUnknown')}</span>
          <span class="ic">›</span>
        </span>
      </div>

      <details class="more-sec">
        <summary>
          {t('detail.more')}
          <span class="msum" class:bad={supplyFindings.length > 0}>{meterMoreParts.join(' · ') || t('supply.operator')}</span>
        </summary>
        <div class="more-body">
          <div class="r" class:empty={!sp.fire_class} class:bad={supplyFindings.length > 0} class:open={openRow === 'm-fire'} class:up={openRow === 'm-fire' && popUp} class:flash={isFlashed('m-fire')}
            data-row="m-fire" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-fire', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('m-fire', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.fire')}</span>
            <span class="v"><span class="val">{sp.fire_class || t('circuit.fireUnknown')}</span><span class="ic">▾</span></span>
            {#if openRow === 'm-fire'}
              <div class="pop">
                <div class="list">
                  <button type="button" class:on={!sp.fire_class} onclick={() => setSupply({ fire_class: null }, 'm-fire', true)}>{t('circuit.fireUnknown')}</button>
                  {#each FIRE_CLASSES as f}
                    <button type="button" class:on={sp.fire_class === f} onclick={() => setSupply({ fire_class: f }, 'm-fire', true)}>{f}</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <div class="r" class:empty={!sp.meter_a} class:open={openRow === 'm-ma'} class:up={openRow === 'm-ma' && popUp} class:flash={isFlashed('m-ma')}
            data-row="m-ma" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-ma', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('m-ma', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.meterBreaker')}</span>
            <span class="v"><span class="val">{sp.meter_a ? `${sp.meter_a} A` : t('supply.meterUnknown')}</span><span class="ic">▾</span></span>
            {#if openRow === 'm-ma'}
              <div class="pop">
                <div class="lbl">{t('supply.meter')}</div>
                <div class="seg wrap">
                  <button type="button" class:on={!sp.meter_a} onclick={() => setSupply({ meter_a: null }, 'm-ma', true)}>—</button>
                  {#each METER_A as a}
                    <button type="button" class:on={sp.meter_a === a} onclick={() => setSupply({ meter_a: a }, 'm-ma', true)}>{a} A</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <div class="r" class:empty={!sp.meter_breaking_ka_x10} class:open={openRow === 'm-mk'} class:up={openRow === 'm-mk' && popUp} class:flash={isFlashed('m-mk')}
            data-row="m-mk" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-mk', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('m-mk', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.meterBreaking')}</span>
            <span class="v"><span class="val">{sp.meter_breaking_ka_x10 ? `${sp.meter_breaking_ka_x10 * 100} A` : t('supply.meterUnknown')}</span><span class="ic">▾</span></span>
            {#if openRow === 'm-mk'}
              <div class="pop">
                <div class="lbl">{t('supply.breaking')}</div>
                <div class="seg">
                  <button type="button" class:on={!sp.meter_breaking_ka_x10} onclick={() => setSupply({ meter_breaking_ka_x10: null }, 'm-mk', true)}>—</button>
                  {#each METER_BREAKING as k}
                    <button type="button" class:on={sp.meter_breaking_ka_x10 === k} onclick={() => setSupply({ meter_breaking_ka_x10: k }, 'm-mk', true)}>{k * 100} A</button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>

          <div class="r" class:empty={!sp.street} class:open={openRow === 'm-st'} class:up={openRow === 'm-st' && popUp} class:flash={isFlashed('m-st')}
            data-row="m-st" role="button" tabindex="0"
            onclick={(e) => { if (!(e.target as Element).closest('.pop')) togglePop('m-st', e.currentTarget); }}
            onkeydown={(e) => onRowKey(e, () => togglePop('m-st', e.currentTarget as HTMLElement))}>
            <span class="k">{t('detail.streetCable')}</span>
            <span class="v"><span class="val">{sp.street ? `${sp.street.cable} ${(sp.street.conductors ?? live)}×${sectionStr(sp.street.section_x10)}` : t('supply.meterUnknown')}</span><span class="ic">▾</span></span>
            {#if openRow === 'm-st'}
              <div class="pop">
                <div class="lbl">{t('supply.street')}</div>
                <div class="seg wrap">
                  <button type="button" class:on={!sp.street} onclick={() => setSupply({ street: null }, 'm-st', true)}>—</button>
                  {#each view.cables as cable}
                    <button type="button" class:on={sp.street?.cable === cable}
                      onclick={() => setSupply({ street: { cable, section_x10: sp.street?.section_x10 ?? sp.section_x10, conductors: sp.street?.conductors ?? null, laying: sp.street?.laying ?? 'buried', in_conduit: !!sp.street?.in_conduit } }, 'm-st')}>{cable}</button>
                  {/each}
                </div>
                {#if sp.street}
                  {@const st = sp.street}
                  <div class="lbl">{t('circuit.sectionShort')} <em>mm²</em></div>
                  <div class="seg">
                    {#each SUPPLY_SECTIONS as x}
                      <button type="button" class:on={st.section_x10 === x} onclick={() => setSupply({ street: { ...st, section_x10: x } }, 'm-st')}>{sectionStr(x)}</button>
                    {/each}
                  </div>
                  <div class="lbl">{t('detail.laying')}</div>
                  <div class="list compact">
                    {#each layingChoices as ch}
                      <button type="button" class:on={st.laying === ch.laying && !!st.in_conduit === ch.inConduit}
                        onclick={() => setSupply({ street: { ...st, laying: ch.laying, in_conduit: ch.inConduit } }, 'm-st')}>{ch.label}</button>
                    {/each}
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        </div>
      </details>

    <!-- ═══════════════════════ PRISE DE TERRE ═══════════════════════ -->
    {:else if selected.t === 'earth'}
      {@const eFindings = earthFindings()}

      <p class="crumbs">
        <button type="button" onclick={() => jumpTo({ t: 'meter', id: 0 })}>{t('target.meter')}</button>
        <span>›</span>
        <span class="cur">{t('target.earth')}</span>
      </p>

      <div class="head">
        <span class="badge">⏚</span>
        <div class="t">
          <span class="kind">{t('supply.earthTitle')}</span>
          <h2>{t('target.earth')}</h2>
          <div class="sub">{doc.supply.earth_ohm_x10 !== null ? `R = ${earthTextValue(doc.supply.earth_ohm_x10)} Ω` : t('supply.earthUnknown')}</div>
        </div>
      </div>

      {@render findingsBanner(eFindings, t('detail.ok'))}

      <h3>{t('supply.earthTitle')}</h3>
      <!-- Champ immédiatement présent et focalisé à l'ouverture depuis la barrette de terre (parcours rapide & e2e). -->
      <div class="r editing" class:bad={earthError || eFindings.length > 0} class:flash={isFlashed('e-ohm')}>
        <span class="k">{t('detail.earthMeasured')}</span>
        <span class="v">
          <input class="inline-inp num" type="text" inputmode="decimal" maxlength="6" use:focusSelect={true}
            placeholder={t('supply.earthUnknown')}
            value={earthTextValue(doc.supply.earth_ohm_x10)}
            aria-label={t('supply.earth')}
            aria-invalid={earthError}
            oninput={() => { if (earthError) earthError = false; }}
            onchange={(e) => setEarth(e.currentTarget.value, e.currentTarget)}
            onkeydown={(e) => {
              if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); }
              else if (e.key === 'Escape') { e.preventDefault(); e.currentTarget.value = earthTextValue(doc.supply.earth_ohm_x10); earthError = false; e.currentTarget.blur(); onclose(); }
            }} />
          <span class="d">Ω</span>
        </span>
      </div>
      {#if earthError}<p class="bad-msg" role="alert">{t('supply.earthBad')}</p>{/if}

      <div class="r tog" class:flash={isFlashed('e-com')}
        role="switch" aria-checked={doc.supply.common_earth} tabindex="0"
        onclick={() => setSupply({ common_earth: !doc.supply.common_earth, common_earth_switch: '' }, 'e-com')}
        onkeydown={(e) => onRowKey(e, () => setSupply({ common_earth: !doc.supply.common_earth, common_earth_switch: '' }, 'e-com'))}>
        <span class="k">{t('detail.earthCommon')}</span>
        <span class="v"><span class="val">{t(doc.supply.common_earth ? 'detail.yes' : 'detail.no')}</span><span class="d">{t('detail.earthCommonSub')}</span><i class="sw" class:on={doc.supply.common_earth}></i></span>
      </div>

      {#if doc.supply.common_earth}
        <div class="r indent" class:empty={!doc.supply.common_earth_switch && editRow !== 'e-sw'} class:flash={isFlashed('e-sw')}
          role="button" tabindex="0"
          onclick={() => { if (editRow !== 'e-sw') startEdit('e-sw', doc.supply.common_earth_switch ?? ''); }}
          onkeydown={(e) => onRowKey(e, () => startEdit('e-sw', doc.supply.common_earth_switch ?? ''))}>
          <span class="k">{t('detail.earthSwitch')}</span>
          <span class="v">
            {#if editRow === 'e-sw'}
              <input class="inline-inp" type="text" maxlength={MAX_NOTE_CHARS} placeholder={t('supply.commonEarthSwitchPlaceholder')} bind:value={editDraft} use:focusSelect
                onblur={() => commitText('e-sw', (v) => setSupply({ common_earth_switch: v.trim() }, 'e-sw'))}
                onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } else if (e.key === 'Escape') { e.stopPropagation(); cancelEdit(); } }} />
            {:else}
              <span class="val">{doc.supply.common_earth_switch || t('detail.add')}</span><span class="ic">✎</span>
            {/if}
          </span>
        </div>
      {/if}

      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'meter', id: 0 })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'meter', id: 0 }))}>
        <span class="k">{t('supply.title')}</span>
        <span class="v"><span class="val">{t('target.meter')}</span><span class="ic">›</span></span>
      </div>

    <!-- ═══════════════════════ PARAFOUDRE ═══════════════════════ -->
    {:else if selected.t === 'surge' && doc.surge}
      <p class="crumbs">
        <button type="button" onclick={() => jumpTo({ t: 'meter', id: 0 })}>{t('target.meter')}</button>
        <span>›</span>
        <span class="cur">{t('target.surge')}</span>
      </p>

      <div class="head">
        <span class="badge sym"><svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">{@html symbolSvg('surge_arrester')}</g></svg></span>
        <div class="t">
          <span class="kind">{t('circuit.protection')}</span>
          <h2>{t('target.surge')}</h2>
          <div class="sub">{t('surge.where')}</div>
        </div>
      </div>

      <h3>{t('detail.context')}</h3>
      <div class="r nav" role="button" tabindex="0"
        onclick={() => jumpTo({ t: 'meter', id: 0 })}
        onkeydown={(e) => onRowKey(e, () => jumpTo({ t: 'meter', id: 0 }))}>
        <span class="k">{t('detail.placedOn')}</span>
        <span class="v"><span class="val">{t('target.meter')}</span><span class="ic">›</span></span>
      </div>
      <p class="muted-note">{t('point.legend')}</p>
    {/if}
  </div>

  {#if canRemove}
    <div class="pfoot">
      <button class="danger" type="button" onclick={onremove}>{t('action.remove')}</button>
    </div>
  {/if}
</aside>
{/key}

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
    padding: 0;
    border: 0;
    border-radius: var(--radius-lg);
    overflow: hidden;
    background: rgba(255, 255, 255, .97);
    backdrop-filter: blur(24px) saturate(1.7);
    -webkit-backdrop-filter: blur(24px) saturate(1.7);
    box-shadow: var(--glass-shadow);
    animation: slidein .2s var(--ease);
  }
  aside.panel.pulse {
    animation: panelPulse .75s ease-out;
  }
  @keyframes slidein { from { transform: translateX(20px); opacity: 0; } }
  @keyframes panelPulse {
    0% { box-shadow: 0 0 0 3px var(--volt), 0 12px 32px -16px rgba(20, 22, 40, .26); }
    100% { box-shadow: var(--glass-shadow); }
  }
  @media (prefers-reduced-motion: reduce) {
    aside.panel, aside.panel.pulse { animation: none; }
  }

  .close {
    position: absolute;
    z-index: 2;
    top: 8px;
    right: 8px;
    display: grid;
    place-items: center;
    width: 34px;
    min-height: 34px;
    height: 34px;
    padding: 0;
    border-radius: 9px;
    background: rgba(255, 255, 255, .85);
  }
  .close:hover { background: var(--hover); }
  .close svg { width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }

  .pbody {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 16px 18px 20px;
  }
  .pfoot {
    flex: none;
    padding: 8px 16px;
    border-top: 1px solid var(--line);
    display: flex;
    justify-content: flex-end;
  }
  .pfoot .danger {
    min-height: 34px;
    padding: 0 12px;
    margin: 0;
    border-color: transparent;
    background: transparent;
    color: var(--err);
    font-size: 14px;
    font-weight: 500;
  }
  .pfoot .danger:hover { background: var(--err-bg); }

  /* Fil d'Ariane */
  .crumbs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    margin: 0 32px 10px 0;
    font-size: 14px;
    color: var(--muted);
  }
  .crumbs button {
    min-height: 0;
    padding: 1px 4px;
    margin: 0 -4px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    font-size: 14px;
    font-weight: 500;
    color: var(--text-2);
  }
  .crumbs button:hover { background: var(--hover); color: var(--text); }
  .crumbs .cur { color: var(--muted); }

  /* En-tête de la fiche */
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 28px 10px 0;
  }
  .badge {
    flex: none;
    width: 34px;
    height: 34px;
    border-radius: 9px;
    background: var(--text);
    color: #fff;
    display: grid;
    place-items: center;
    font-weight: 700;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  .badge.warn { background: var(--warn); }
  .badge.sym, .badge.line {
    background: #fff;
    color: var(--text);
    box-shadow: inset 0 0 0 1px var(--line-strong);
  }
  .badge.sym svg { width: 26px; height: 26px; display: block; }
  .head .t { min-width: 0; flex: 1; }
  .head .kind {
    display: block;
    font-size: var(--label);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: .06em;
    color: var(--muted);
    line-height: 1.15;
    margin-bottom: 1px;
  }
  .head h2 {
    margin: 0;
    font-size: 15.5px;
    font-weight: 650;
    letter-spacing: -0.015em;
    line-height: 1.25;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .head .sub {
    margin-top: 2px;
    font-size: 14px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .plan-link {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-height: 0;
    padding: 1px 4px;
    margin: 0 -4px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-2);
    font-size: 14px;
    font-weight: 450;
    max-width: 100%;
    text-align: left;
    white-space: normal;
  }
  .plan-link:hover { background: var(--hover); color: var(--text); }
  .plan-link.warn { color: var(--warn); font-weight: 550; }
  .plan-link.warn::before {
    content: "";
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--warn);
  }

  /* Bandeau de vérification en tête */
  .ok-line {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    color: var(--ok);
    margin: 8px 0 0;
  }
  .ok-line::before {
    content: "";
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
  }
  .warn-stack { display: grid; gap: 6px; margin-top: 8px; }
  .calc { margin: 2px 0 6px; padding: 8px 10px; border-radius: 8px; background: var(--panel, rgba(127, 127, 127, .08)); font-size: 14px; line-height: 1.4; color: var(--text-2, inherit); }
  .calc.over { box-shadow: inset 3px 0 0 var(--warn); }
  .calc p { margin: 0; }
  .calc details { margin-top: 4px; }
  .calc summary { cursor: pointer; color: var(--muted); font-size: 14px; }
  .calc details p { margin-top: 4px; color: var(--muted); font-size: 14px; }
  .warn-line {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 14px;
    line-height: 1.4;
    color: var(--warn);
    background: #fef6e4;
    border-radius: 8px;
    padding: 8px 10px;
  }
  .warn-line.err {
    color: var(--err);
    background: var(--err-bg);
  }
  .warn-line b { flex: none; font-weight: 700; }
  .fix-link {
    display: inline;
    min-height: 0;
    padding: 0 2px;
    margin-left: 4px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: inherit;
    font-size: 14px;
    font-weight: 650;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .fix-link:hover { background: rgba(12, 13, 16, .06); }

  /* Titres de sections */
  h3 {
    margin: 14px 0 4px;
    font-size: var(--label);
    font-weight: 650;
    letter-spacing: .06em;
    text-transform: uppercase;
    color: var(--muted);
  }

  /* Lignes de la fiche technique (piste B) */
  .r {
    display: grid;
    grid-template-columns: 98px minmax(0, 1fr);
    align-items: center;
    min-height: 38px;
    padding: 0 8px;
    margin: 0 -8px;
    border-radius: 8px;
    cursor: pointer;
    position: relative;
    outline: none;
  }
  .r::before {
    content: "";
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: 0;
    border-bottom: 1px solid var(--line);
    pointer-events: none;
  }
  .r .k {
    font-size: 14px;
    color: var(--muted);
    padding-right: 6px;
    line-height: 1.25;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  .r .v {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    min-height: 28px;
    padding: 3px 8px;
    border-radius: 6px;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
    transition: background .12s, box-shadow .12s;
  }
  .r .v .val {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .r .v b { font-weight: 600; }
  .r .v .d {
    color: var(--muted);
    font-size: 14px;
    margin-left: auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    /* La précision cède sa place avant la valeur. */
    flex: 0 1000 auto;
  }
  .r .v .ic {
    flex: none;
    width: 14px;
    text-align: center;
    color: var(--line-strong);
    font-size: var(--label);
    transition: color .12s;
    margin-left: auto;
  }
  .r .v .d + .ic { margin-left: 0; }
  .r.nav .v .ic { font-size: 14px; }

  .r:hover { background: var(--hover); }
  .r:hover .v { background: #fff; box-shadow: inset 0 0 0 1px var(--line-strong); }
  .r:hover .ic { color: var(--text-2); }
  .r:focus-visible { box-shadow: 0 0 0 2px var(--volt); }
  .r.open { background: var(--hover); z-index: 6; }
  .r.open .v { background: #fff; box-shadow: inset 0 0 0 1.5px var(--volt); }
  .r.open .ic { color: var(--volt); }

  .r.ro { cursor: default; }
  .r.ro:hover { background: none; }
  .r.ro:hover .v { background: none; box-shadow: none; }

  .r.empty .v .val { color: var(--muted); }
  .r.bad .v .val { color: var(--warn); font-weight: 600; }
  .r.bad .v .val::before {
    content: "";
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--warn);
    margin-right: 6px;
    vertical-align: 1px;
  }

  .r.flash .v { animation: rowflash .95s ease-out; }
  @keyframes rowflash { 0% { background: #cfe3ff; } 100% { background: transparent; } }

  .r.indent .k { padding-left: 10px; }
  .r.indent::after {
    content: "";
    position: absolute;
    left: 8px;
    top: 8px;
    bottom: 8px;
    width: 2px;
    border-radius: 2px;
    background: var(--line-strong);
  }

  /* Interrupteur oui / non */
  .sw {
    flex: none;
    width: 30px;
    height: 18px;
    border-radius: 99px;
    background: var(--node);
    position: relative;
    transition: background .15s;
    margin-left: auto;
  }
  .sw::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, .25);
    transition: transform .15s;
  }
  .sw.on { background: var(--text); }
  .sw.on::after { transform: translateX(12px); }
  .r.tog:hover .v { box-shadow: none; background: none; }
  .r.tog .v .d + .sw { margin-left: 0; }

  /* Saisie texte en place */
  .inline-inp {
    flex: 1;
    min-width: 0;
    width: 100%;
    min-height: 26px;
    height: 26px;
    padding: 0 6px;
    margin: -2px -4px;
    border: 1.5px solid var(--volt);
    border-radius: 6px;
    background: #fff;
    font-size: 14px;
    color: var(--text);
    outline: none;
  }
  .inline-inp.num { text-align: right; font-variant-numeric: tabular-nums; }
  .r.editing { cursor: default; }
  .r.editing:hover { background: transparent; }
  .r.editing:hover .v { background: transparent; box-shadow: none; }

  /* Bulles de choix */
  .pop {
    position: absolute;
    left: 0;
    right: 0;
    top: calc(100% + 4px);
    z-index: 8;
    background: #fff;
    border-radius: 12px;
    padding: 10px 12px 12px;
    cursor: default;
    box-shadow: 0 0 0 1px rgba(12, 13, 16, .1), 0 16px 36px -12px rgba(20, 22, 40, .35);
    max-height: 320px;
    overflow-y: auto;
  }
  .r.up .pop {
    top: auto;
    bottom: calc(100% + 4px);
    box-shadow: 0 0 0 1px rgba(12, 13, 16, .1), 0 -16px 36px -12px rgba(20, 22, 40, .32);
  }
  .pop .lbl {
    font-size: var(--label);
    font-weight: 550;
    color: var(--muted);
    margin: 8px 0 5px;
  }
  .pop .lbl:first-child { margin-top: 0; }
  .pop .lbl em { font-style: normal; font-weight: 400; }
  .pop .seg {
    display: flex;
    gap: 4px;
    flex-wrap: nowrap;
  }
  .pop .seg.wrap { flex-wrap: wrap; }
  .pop .seg.five {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
  }
  .pop .seg button {
    flex: 1 0 auto;
    min-width: 0;
    min-height: 30px;
    height: 30px;
    padding: 0 8px;
    border: 0;
    border-radius: 7px;
    background: var(--paper);
    box-shadow: inset 0 0 0 1px var(--line);
    font-size: 14px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    white-space: nowrap;
  }
  .pop .seg.wrap button { flex: 0 1 auto; }
  .pop .seg button:hover { background: var(--hover); }
  .pop .seg button.on {
    background: var(--text);
    color: #fff;
    box-shadow: none;
    font-weight: 600;
  }
  .pop .seg button.more-btn { flex: 0 0 30px; color: var(--muted); }

  .pop .list { display: grid; gap: 2px; }
  .pop .list button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    min-height: 32px;
    padding: 5px 9px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    font-size: 14px;
    font-weight: 450;
    text-align: left;
    color: var(--text);
  }
  .pop .list.compact button { min-height: 28px; padding: 4px 8px; font-size: 14px; }
  .pop .list button:hover { background: var(--hover); }
  .pop .list button.on { background: var(--accent-bg); color: #1c5fb8; font-weight: 600; }
  .pop .list button.on::after { content: "✓"; flex: none; }
  .pop .hint { font-size: 14px; color: var(--muted); margin: 8px 0 0; line-height: 1.35; }
  .pop .sub { margin-top: 10px; padding-top: 8px; border-top: 1px solid var(--line); }

  .unit-row { display: flex; align-items: center; gap: 6px; }
  .pop-inp { flex: 1; min-width: 0; min-height: 32px; height: 32px; padding: 0 8px; font-size: 14px; text-align: right; font-variant-numeric: tabular-nums; }

  .li-sym { display: inline-flex; align-items: center; gap: 8px; min-width: 0; }
  .li-sym svg, .pose-ic { width: 22px; height: 22px; flex: none; color: var(--text); }
  .sy { fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .sy :global(.fill) { fill: currentColor; }
  .sy :global(text) { fill: currentColor; stroke: none; font-family: var(--font); }

  /* Liste des éléments d'une dérivation */
  .items-list { list-style: none; padding: 0; margin: 4px 0 6px; }
  .items-list li { position: relative; }
  .items-list li::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    border-bottom: 1px solid var(--line);
    pointer-events: none;
  }
  .items-list button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: calc(100% + 16px);
    min-height: 36px;
    padding: 4px 8px;
    margin: 0 -8px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    font-size: 14px;
    font-weight: 450;
    text-align: left;
    color: var(--text);
  }
  .items-list button:hover { background: var(--hover); }
  .items-list .ref {
    flex: none;
    font-weight: 700;
    font-size: var(--label);
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--paper);
    box-shadow: inset 0 0 0 1px var(--line);
    font-variant-numeric: tabular-nums;
  }
  .items-list .ref.sym { padding: 2px 4px; display: grid; place-items: center; }
  .items-list .ref.sym svg { width: 18px; height: 18px; display: block; }
  .items-list .iname { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .items-list .where { margin-left: auto; font-size: 14px; color: var(--muted); white-space: nowrap; }
  .items-list .where.warn { color: var(--warn); font-weight: 500; }
  .items-list .go { color: var(--line-strong); font-size: 14px; flex: none; }
  .items-list button:hover .go { color: var(--text-2); }

  /* Bouton d'action contextuel discret (ex. Mettre sur sa propre dérivation) */
  .inline-act { margin: 8px 0 4px; display: flex; align-items: center; gap: 8px; }
  .act-btn {
    min-height: 32px;
    height: 32px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line-strong);
    background: #fff;
    color: var(--text);
    font-size: 14px;
    font-weight: 500;
  }
  .act-btn:hover { background: var(--hover); }

  /* Section repliée « Plus de détails » */
  details.more-sec {
    margin-top: 12px;
    border-top: 1px solid var(--line);
  }
  details.more-sec > summary {
    list-style: none;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 8px;
    margin: 0 -8px;
    border-radius: 8px;
    font-size: 14px;
    font-weight: 500;
    color: var(--text-2);
    user-select: none;
  }
  details.more-sec > summary::-webkit-details-marker { display: none; }
  details.more-sec > summary:hover { background: var(--hover); color: var(--text); }
  details.more-sec > summary .msum {
    margin-left: auto;
    font-size: 14px;
    font-weight: 400;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  details.more-sec > summary .msum.bad { color: var(--warn); font-weight: 600; }
  details.more-sec > summary::after {
    content: "›";
    color: var(--line-strong);
    font-size: 15px;
    line-height: 1;
    transition: transform .15s, color .12s;
    flex: none;
  }
  details.more-sec > summary:hover::after { color: var(--text-2); }
  details.more-sec[open] > summary::after { transform: rotate(90deg); }
  details.more-sec[open] > summary .msum { visibility: hidden; }
  details.more-sec .more-body { padding-top: 2px; }

  .muted-note { margin: 8px 0 0; font-size: 14px; color: var(--muted); line-height: 1.4; }
  .bad-msg { margin: 6px 0 4px; padding: 7px 10px; border-radius: 8px; background: var(--err-bg); color: var(--err); font-size: 14px; }
</style>
