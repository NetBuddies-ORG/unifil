<script module lang="ts">
  let count = 0;
</script>

<script lang="ts">
  // Une case qui propose pendant la frappe. Les flèches choisissent, Entrée ou un clic prend, Échap ferme ; sans choix,
  // ce qui est écrit reste tel quel. Entrée continue ensuite son chemin : c'est l'écran qui passe à la case suivante.
  import { t } from './i18n';
  import type { Offer } from './suggest';

  let { value, label, need = false, required = false, placeholder, offer, onvalue }: {
    value: string;
    /** Le nom de la case, dit seul : le `<label>` autour contient aussi la liste. */
    label: string;
    /** Obligatoire et vide. */
    need?: boolean;
    required?: boolean;
    placeholder: string;
    offer: (typed: string) => Offer;
    /** La valeur gardée ; renvoie ce que la case doit montrer. */
    onvalue: (text: string) => string;
  } = $props();

  const id = `suggest-${++count}`;
  let input = $state<HTMLInputElement>();
  let found = $state.raw<Offer>({ list: [], sure: false });
  let at = $state(-1);
  const open = $derived(found.list.length > 0);

  let menu = $state<HTMLElement>();
  $effect(() => { if (found.list.length) menu?.scrollIntoView({ block: 'nearest' }); });

  // La dernière valeur envoyée : prendre une proposition puis quitter la case n'envoie pas deux commandes.
  let sent: string | null = null;
  $effect(() => { void value; sent = null; });

  function look(typed: string) {
    found = offer(typed);
    at = found.sure ? 0 : -1;
  }
  function close() { found = { list: [], sure: false }; at = -1; }
  function keep(text: string) {
    close();
    if (text === (sent ?? value)) return;
    const shown = onvalue(text);
    sent = shown;
    if (input) input.value = shown;
  }
  function take(i: number) { keep(found.list[i].text); }
  function onkey(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      if (!open) look(input!.value);
      const n = found.list.length;
      if (!n) return;
      e.preventDefault();
      at = e.key === 'ArrowDown' ? (at + 1) % n : (at <= 0 ? n : at) - 1;
    } else if (e.key === 'Enter' && open && at >= 0) take(at);
    else if (e.key === 'Escape' && open) { e.stopPropagation(); close(); }
  }
</script>

<span class="wrap">
  <input class="value" class:need type="text" {value} maxlength="120" autocomplete="off" aria-required={required || undefined} {placeholder}
    aria-label={label} role="combobox" aria-autocomplete="list" aria-expanded={open} aria-controls={id} aria-activedescendant={at >= 0 ? `${id}-${at}` : undefined}
    bind:this={input}
    onfocus={() => { if (!input!.value) look(''); }}
    oninput={() => look(input!.value)}
    onkeydown={onkey}
    onblur={close}
    onchange={() => keep(input!.value)} />
  <!-- `mousedown` retenu : la case garde le focus, donc le clic arrive avant qu'elle se ferme. -->
  <span class="list" bind:this={menu} {id} role="listbox" tabindex="-1" aria-label={t('project.suggestions')} hidden={!open}>
    {#each found.list as s, i (s.text)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <span class="option" class:on={i === at} id={`${id}-${i}`} role="option" tabindex="-1" aria-selected={i === at} onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.preventDefault(); take(i); }}>
        <span>{s.text}</span>{#if s.also}<small>{s.also}</small>{/if}
      </span>
    {/each}
  </span>
</span>

<style>
  .wrap { position: relative; display: block; min-width: 0; }
  .list { position: absolute; z-index: 6; top: calc(100% + 4px); left: 0; min-width: 100%; width: max-content; max-width: min(420px, 80vw); padding: 4px; border-radius: var(--radius); background: var(--panel); box-shadow: 0 0 0 1px var(--line), 0 16px 40px -10px rgba(20, 22, 40, .35); }
  .list[hidden] { display: none; }
  .option { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 40px; padding: 4px 10px; border-radius: 6px; color: var(--text); cursor: pointer; }
  .option:hover { background: var(--hover); }
  /* Le choix en cours porte aussi un trait : la couleur n'est jamais seule. */
  .option.on { background: var(--hover); box-shadow: inset 3px 0 0 var(--accent); }
  small { font-size: 14px; color: var(--muted); }
</style>
