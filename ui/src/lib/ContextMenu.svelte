<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from './i18n';
  import { pop } from './motion';
  import type { Target } from './types';

  let {
    target,
    x,
    y,
    canCopy,
    canPaste,
    canDuplicateCircuit,
    canDetach,
    canMoveUp,
    canMoveDown,
    onCopy,
    onCut,
    onPaste,
    onDuplicateCircuit,
    onDuplicateBranch,
    onNudge,
    onDetach,
    onRemove,
    many = 0,
  }: {
    target: Target;
    x: number;
    y: number;
    canCopy: boolean;
    canPaste: boolean;
    canDuplicateCircuit: boolean;
    canDetach: boolean;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onCopy: () => void;
    onCut: () => void;
    onPaste: () => void;
    onDuplicateCircuit: () => void;
    onDuplicateBranch: () => void;
    onNudge: (direction: -1 | 1) => void;
    onDetach: () => void;
    onRemove: () => void;
    /** Plusieurs éléments choisis ensemble (Ctrl ou Cmd + clic) : seul « Supprimer » vaut pour eux tous. */
    many?: number;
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

<div class="ctx" role="menu" tabindex="-1" aria-label={t('ctx.label')} bind:this={menu} style="left: {x}px; top: {y}px" {onkeydown} in:pop={{ y: -4, duration: 140 }} out:pop={{ y: -2, scale: 0.98, duration: 90, exit: true }}>
  {#if many > 1}
    <p class="many">{t('ctx.many', { n: many })}</p>
  {:else}
  {#if canCopy}
    <button role="menuitem" onclick={onCopy}>{t('ctx.copy')}<kbd>Ctrl C</kbd></button>
    <button role="menuitem" onclick={onCut}>{t('ctx.cut')}<kbd>Ctrl X</kbd></button>
  {/if}
  {#if canPaste}
    <button role="menuitem" onclick={onPaste}>{t('ctx.paste')}<kbd>Ctrl V</kbd></button>
  {/if}
  {#if target.t === 'circuit' && canDuplicateCircuit}<button role="menuitem" onclick={onDuplicateCircuit}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
  {#if target.t === 'branch'}<button role="menuitem" onclick={onDuplicateBranch}>{t('circuit.duplicate')}<kbd>Ctrl D</kbd></button>{/if}
  {#if canCopy || canPaste || (target.t === 'circuit' && canDuplicateCircuit) || target.t === 'branch'}<hr />{/if}
  {#if target.t === 'point'}
    <button role="menuitem" disabled={!canMoveUp} onclick={() => onNudge(-1)}>{t('move.before')}<kbd>Alt ←</kbd></button>
    <button role="menuitem" disabled={!canMoveDown} onclick={() => onNudge(1)}>{t('move.after')}<kbd>Alt →</kbd></button>
    {#if canDetach}<button role="menuitem" onclick={onDetach}>{t('branch.detach')}</button>{/if}
  {:else if target.t !== 'device'}
    <button role="menuitem" disabled={!canMoveUp} onclick={() => onNudge(-1)}>{t('move.up')}<kbd>Alt ↑</kbd></button>
    <button role="menuitem" disabled={!canMoveDown} onclick={() => onNudge(1)}>{t('move.down')}<kbd>Alt ↓</kbd></button>
  {/if}
  <hr />
  {/if}
  <button role="menuitem" class="danger" onclick={onRemove}>{t('action.remove')}<kbd>Suppr</kbd></button>
</div>

<style>
  .ctx { position: fixed; z-index: 40; width: 224px; padding: 4px; border: 0; border-radius: var(--radius-lg); background: rgba(255, 255, 255, .96); box-shadow: var(--glass-shadow); outline: none; transform-origin: top left; }
  .ctx hr { border: 0; border-top: 1px solid var(--line); margin: 4px 6px; }
  .ctx button { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 36px; margin: 0; padding: 0 10px; border: 0; background: transparent; font-size: 14px; font-weight: 500; text-align: left; color: var(--text); transition: background-color .1s var(--ease); }
  .ctx button:hover:not(:disabled), .ctx button:focus-visible { background: var(--hover); }
  .ctx button.danger { color: var(--err); }
  .ctx .many { margin: 0; padding: 8px 10px 6px; font-size: 14px; color: var(--muted); }
  .ctx kbd { font: inherit; font-size: var(--label); font-weight: 400; color: var(--muted); }
</style>