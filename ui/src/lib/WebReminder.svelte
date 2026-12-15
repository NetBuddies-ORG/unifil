<script lang="ts">
  import { t } from './i18n';
  import { pop } from './motion';

  let { style = '', ondownload, onlater }: { style?: string; ondownload: () => void; onlater: () => void } = $props();
</script>

<div class="remind" role="status" {style} in:pop={{ y: -6, scale: 0.98, duration: 180 }} out:pop={{ y: -4, scale: 0.98, duration: 110, exit: true }}>
  <span>{t('web.reminder')}</span>
  <button onclick={(e) => { e.stopPropagation(); ondownload(); }}>{t('file.download')}</button>
  <button class="quiet" onclick={(e) => { e.stopPropagation(); onlater(); }}>{t('web.later')}</button>
</div>

<style>
  .remind { position: absolute; z-index: 7; top: 8px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 12px; padding: 4px 4px 4px 14px; border: 1px solid #ecd9a8; border-radius: var(--radius); background: #fdf6e3; color: #5c3d00; font-size: 13px; width: max-content; max-width: min(640px, calc(100vw - 32px)); flex-wrap: wrap; row-gap: 4px; }
  .remind span { flex: 1 1 16em; min-width: 0; }
  .remind button { flex: none; min-height: 28px; padding: 0 10px; font-size: 13px; }
  .remind button.quiet { color: #5c3d00; }
</style>