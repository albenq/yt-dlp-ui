<script>
  import { addDownload, startDownload } from './tauri.js';
  import { _ } from './i18n.js';

  export let config = null;

  let url = '';
  let selectedPreset = '最佳画质';
  let outputDir = '../downloads';
  let isDownloading = false;
  let statusMsg = '';

  const presets = [
    { name: $_('preset.best'), icon: '🎬', desc: $_('preset.best.desc') },
    { name: $_('preset.audio'), icon: '🎵', desc: $_('preset.audio.desc') },
    { name: $_('preset.hd'), icon: '📺', desc: $_('preset.hd.desc') },
    { name: $_('preset.subs'), icon: '📝', desc: $_('preset.subs.desc') },
  ];

  $: availablePresets = config?.presets?.length ? config.presets : presets;
  let commandPreview = '';

  function updatePreview() {
    const preset = availablePresets.find(p => p.name === selectedPreset);
    const args = preset?.args || '';
    const out = outputDir || './downloads';
    commandPreview = `yt-dlp ${args} -o "${out}/%(title)s.%(ext)s" --ffmpeg-location "./ffmpeg/ffmpeg.exe" "${url}"`;
  }

  $: if (url || outputDir || selectedPreset || availablePresets) {
    updatePreview();
  }

  async function handleDownload() {
    if (!url) return;
    isDownloading = true;
    statusMsg = '正在添加下载...';
    try {
      const id = await addDownload(url, selectedPreset, outputDir);
      statusMsg = '正在启动下载...';
      await startDownload(id);
      statusMsg = '下载已添加到队列';
    } catch (e) {
      statusMsg = `下载失败: ${e}`;
    }
    isDownloading = false;
  }

</script>

<div class="page-header">
  <h1 class="page-title">{$_('simple.title')}</h1>
  <p class="page-desc">{$_('simple.desc')}</p>
</div>

<div class="card">
  <div class="input-group">
    <label class="input-label" for="simple-url">{$_('simple.url')}</label>
    <input type="url" id="simple-url" placeholder={$_('simple.url.placeholder')} bind:value={url} />
    <div class="input-hint">{$_('simple.url.hint')}</div>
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
      <button class="btn btn-secondary" style="width: 100%;" disabled>{$_('simple.browse')}</button>
    </div>
  </div>

  <button class="btn btn-primary" style="width: 100%; margin-top: 8px; padding: 16px; font-size: 16px;" on:click={handleDownload} disabled={isDownloading || !url}>
    {isDownloading ? $_('simple.downloading') : $_('simple.download')}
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
