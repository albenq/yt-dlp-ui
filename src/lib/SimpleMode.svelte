<script>
  import { addDownload, startDownload } from './tauri.js';
  import { open } from '@tauri-apps/plugin-dialog';
  import { _ } from './i18n.js';

  export let config = null;

  let url = '';
  let selectedPreset = '最佳画质';
  let outputDir = './downloads';
  let isDownloading = false;
  let statusMsg = '';
  let successCount = 0;
  let failCount = 0;

  const presets = [
    { name: $_('preset.best'), icon: '🎬', desc: $_('preset.best.desc') },
    { name: $_('preset.audio'), icon: '🎵', desc: $_('preset.audio.desc') },
    { name: $_('preset.hd'), icon: '📺', desc: $_('preset.hd.desc') },
    { name: $_('preset.subs'), icon: '📝', desc: $_('preset.subs.desc') },
  ];

  $: availablePresets = config?.presets?.length ? config.presets : presets;

  // Parse URLs: one per line, ignore empty lines
  $: urls = url.split('\n').map(u => u.trim()).filter(u => u.length > 0);
  $: urlCount = urls.length;

  let commandPreview = '';

  function updatePreview() {
    const preset = availablePresets.find(p => p.name === selectedPreset);
    const args = preset?.args || '';
    const out = outputDir || './downloads';
    if (urls.length === 0) {
      commandPreview = '';
    } else if (urls.length === 1) {
      commandPreview = `yt-dlp ${args} -o "${out}/%(title)s.%(ext)s" "${urls[0]}"`;
    } else {
      commandPreview = `yt-dlp ${args} -o "${out}/%(title)s.%(ext)s" "${urls[0]}"\n  ... 共 ${urls.length} 个链接，将依次添加到队列`;
    }
  }

  $: if (url || outputDir || selectedPreset || availablePresets) {
    updatePreview();
  }

  async function handleBrowse() {
    try {
      const selected = await open({ directory: true, multiple: false, title: '选择下载目录' });
      if (selected) outputDir = selected;
    } catch (_) {}
  }

  async function handleDownload() {
    const validUrls = urls;
    if (validUrls.length === 0) return;
    isDownloading = true;
    successCount = 0;
    failCount = 0;
    statusMsg = `正在添加 ${validUrls.length} 个下载任务...`;
    for (let i = 0; i < validUrls.length; i++) {
      const u = validUrls[i];
      statusMsg = `[${i + 1}/${validUrls.length}] 正在添加...`;
      try {
        const id = await addDownload(u, selectedPreset, outputDir);
        await startDownload(id);
        successCount++;
      } catch (e) {
        failCount++;
        console.error(`Download failed for ${u}: ${e}`);
      }
    }
    const parts = [];
    if (successCount > 0) parts.push(`${successCount} 个成功`);
    if (failCount > 0) parts.push(`${failCount} 个失败`);
    statusMsg = `批量下载完成: ${parts.join('，')}`;
    isDownloading = false;
  }

</script>

<div class="page-header">
  <h1 class="page-title">{$_('simple.title')}</h1>
  <p class="page-desc">{$_('simple.desc')}</p>
</div>

<div class="card">
  <div class="input-group">
    <label class="input-label" for="simple-url">{$_('simple.url')} {#if urlCount > 1}<span class="badge badge-primary" style="margin-left: 8px;">{urlCount} 个链接</span>{/if}</label>
    <textarea
      id="simple-url"
      bind:value={url}
      placeholder={$_('simple.url.placeholder')}
      rows={Math.max(3, Math.min(urlCount + 1, 8))}
      style="width: 100%; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); padding: 12px 14px; color: var(--text-primary); font-family: 'Outfit', sans-serif; font-size: 14px; outline: none; transition: var(--transition); resize: vertical;"
    ></textarea>
    <div class="input-hint">{$_('simple.url.hint')} — 每行一个链接，支持批量下载</div>
  </div>

  <div class="input-group">
    <label class="input-label">{$_('simple.preset')}</label>
    <div style="display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; margin-bottom: 20px;">
      {#each availablePresets as preset}
        <div
          class="preset-card"
          class:selected={selectedPreset === preset.name}
          on:click={() => selectedPreset = preset.name}
          role="button"
          tabindex="0"
          style="background: var(--bg-tertiary); border: 1px solid {selectedPreset === preset.name ? 'var(--accent-primary)' : 'var(--border)'}; border-radius: var(--radius-md); padding: 18px 14px; text-align: center; cursor: pointer; transition: var(--transition); {selectedPreset === preset.name ? 'box-shadow: 0 0 0 1px var(--accent-primary); background: rgba(245,158,11,0.08);' : ''}"
          on:mouseenter={(e) => { if (selectedPreset !== preset.name) e.currentTarget.style.borderColor = 'var(--accent-secondary)'; }}
          on:mouseleave={(e) => { if (selectedPreset !== preset.name) e.currentTarget.style.borderColor = 'var(--border)'; }}
        >
          <div style="font-size: 28px; margin-bottom: 10px;">{preset.icon || '🎬'}</div>
          <div style="font-size: 13px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">{preset.name}</div>
          <div style="font-size: 11px; color: var(--text-muted);">{preset.description || preset.desc}</div>
        </div>
      {/each}
    </div>
  </div>

  <div style="display: flex; gap: 12px;">
    <div class="input-group" style="flex: 1;">
      <label class="input-label">{$_('simple.output_dir')}</label>
      <input type="text" bind:value={outputDir} />
    </div>
    <div class="input-group" style="flex: 0 0 120px;">
      <label class="input-label" style="visibility: hidden;">&nbsp;</label>
      <button class="btn btn-secondary" style="width: 100%;" on:click={handleBrowse}>{$_('simple.browse')}</button>
    </div>
  </div>

  <button class="btn btn-primary" style="width: 100%; margin-top: 8px; padding: 16px; font-size: 16px;" on:click={handleDownload} disabled={isDownloading || urlCount === 0}>
    {isDownloading ? $_('simple.downloading') : urlCount > 1 ? `⬇ 批量下载 (${urlCount})` : $_('simple.download')}
  </button>

  {#if statusMsg}
    <div style="margin-top: 12px; font-size: 13px; color: var(--text-secondary); text-align: center;">{statusMsg}</div>
  {/if}
</div>

<div class="card">
  <div class="card-header">
    <div class="card-title">{$_('simple.command_preview')}</div>
    <span class="badge badge-primary">{$_('simple.readonly')}</span>
  </div>
  <div class="command-preview" style="background: #000; border: 1px solid var(--border); border-radius: var(--radius-md); padding: 16px; font-family: 'JetBrains Mono', monospace; font-size: 12px; line-height: 1.6; color: #22c55e; overflow-x: auto; position: relative;">
    <div style="position: absolute; top: 8px; right: 12px; font-size: 9px; color: var(--text-muted); letter-spacing: 1px;">COMMAND PREVIEW</div>
     {commandPreview}
  </div>
</div>

<style>
  .preset-card:hover {
    transform: translateY(-2px);
  }
</style>
