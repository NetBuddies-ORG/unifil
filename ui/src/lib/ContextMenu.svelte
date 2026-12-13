<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from './i18n';
  import type { Target } from './types';

  let {
    target,
    x,
    y,
    canDuplicateCircuit,
    canDetach,
    canMoveUp,
    canMoveDown,
    onDuplicateCircuit,
    onDuplicateBranch,
    onNudge,
    onDetach,
    onRemove,
  }: {
    target: Target;
    x: number;
    y: number;
    canDuplicateCircuit: boolean;
    canDetach: boolean;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onDuplicateCircuit: () => void;
    onDuplicateBranch: () => void;
    onNudge: (direction: -1 | 1) => void;
    onDetach: () => void;
    onRemove: () => void;
  } = $props();

  let menu: HTMLDivElement;
  onMount(() => menu.focus({ preventScroll: true }));

  function onkeydown(e: KeyboardEvent) {
    const items = [...menu.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      items[(index + (e.key === 'ArrowDown' ? 1 : items.length - 1)) % items.length]?.focus();
    }
  }
</script>

<div class="ctx" role="menu" tabindex="-1" aria-label={t('ctx.label')} bind:this={menu} style="left: {x}px; top: {y}px" {onkeydown}>
  {#if target.t === 'circuit' && canDuplicateCircuit}<button role="menuitem" onclick={onDuplicateCircuit}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
  {#if target.t === 'branch'}<button role="menuitem" onclick={onDuplicateBranch}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
  {#if target.t === 'point'}
    <button role="menuitem" disabled={!canMoveUp} onclick={() => onNudge(-1)}>{t('move.before')}<kbd>Alt ←</kbd></button>
    <button role="menuitem" disabled={!canMoveDown} onclick={() => onNudge(1)}>{t('move.after')}<kbd>Alt →</kbd></button>
    {#if canDetach}<button role="menuitem" onclick={onDetach}>{t('branch.detach')}</button>{/if}
  {:else}
    <button role="menuitem" disabled={!canMoveUp} onclick={() => onNudge(-1)}>{t('move.up')}<kbd>Alt ↑</kbd></button>
    <button role="menuitem" disabled={!canMoveDown} onclick={() => onNudge(1)}>{t('move.down')}<kbd>Alt ↓</kbd></button>
  {/if}
  <button role="menuitem" class="danger" onclick={onRemove}>{t('action.remove')}<kbd>Suppr</kbd></button>
</div>

<style>
  .ctx { position: fixed; z-index: 40; width: 220px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .86); backdrop-filter: blur(24px) saturate(1.7); -webkit-backdrop-filter: blur(24px) saturate(1.7); box-shadow: var(--glass-shadow); outline: none; }
  .ctx button { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 36px; margin: 0; padding: 0 10px; border: 0; background: transparent; font-size: 14px; font-weight: 500; text-align: left; color: var(--text); }
  .ctx button:hover:not(:disabled), .ctx button:focus-visible { background: var(--hover); }
  .ctx button.danger { color: var(--err); }
  .ctx kbd { font: inherit; font-size: 12px; font-weight: 400; color: var(--muted); }
</style>