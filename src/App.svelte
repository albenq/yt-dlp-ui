<script>
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { detectTools, getConfig, getTasks, downloadTool } from './lib/tauri.js';
  import { _, setLang } from './lib/i18n.js';
  import SimpleMode from './lib/SimpleMode.svelte';
  import AdvancedMode from './lib/AdvancedMode.svelte';
  import DownloadQueue from './lib/DownloadQueue.svelte';
  import Settings from './lib/Settings.svelte';

  let activeView = 'simple';
  let config = null;
  let tasks = [];
  let toolInfo = { yt_dlp: null, ffmpeg: null, yt_dlp_version: null, ffmpeg_version: null };
  let downloadCount = 0;

  // Apply theme & language from config
  function applyConfig(cfg) {
    if (cfg?.general?.theme) {
      document.documentElement.dataset.theme = cfg.general.theme;
    }
    if (cfg?.general?.language) {
      setLang(cfg.general.language);
    }
  }

  // First-launch state
  let showSetupWizard = false;
  let isDownloading = { 'yt-dlp': false, 'ffmpeg': false };
  let dlStatus = { 'yt-dlp': '', 'ffmpeg': '' };

  onMount(async () => {
    try {
      config = await getConfig();
      applyConfig(config);
      toolInfo = await detectTools();

      // Show setup wizard if tools are missing
      if (!toolInfo.yt_dlp || !toolInfo.ffmpeg) {
        showSetupWizard = true;
      }
    } catch (e) {
      console.warn('Running outside Tauri or backend not ready:', e);
    }

    // Listen for download progress events
    listen('tool-download-progress', (event) => {
      const { tool, status, message } = event.payload;
      if (status === 'completed') {
        isDownloading[tool] = false;
        dlStatus[tool] = '✅ ' + message;
        // Re-detect tools after download completes
        setTimeout(async () => {
          try {
            toolInfo = await detectTools();
          } catch (_) {}
        }, 1000);
      } else if (status === 'error') {
        isDownloading[tool] = false;
        dlStatus[tool] = '❌ ' + message;
      } else {
        isDownloading[tool] = true;
        dlStatus[tool] = message;
      }
      isDownloading = isDownloading;
      dlStatus = dlStatus;
    });

    // Poll for task updates
    setInterval(async () => {
      try {
        tasks = await getTasks();
        downloadCount = tasks.filter(t => t.status === 'Running' || t.status === 'Pending').length;
      } catch (_) {}
    }, 2000);
  });

  async function handleAutoDownload(tool) {
    try {
      await downloadTool(tool);
    } catch (e) {
      dlStatus[tool] = '❌ ' + e;
      dlStatus = dlStatus;
    }
  }

  async function handleDismissSetup() {
    showSetupWizard = false;
  }

  const views = {
    simple: { component: SimpleMode, labelKey: 'nav.simple', icon: '⚡' },
    advanced: { component: AdvancedMode, labelKey: 'nav.advanced', icon: '🛠' },
    queue: { component: DownloadQueue, labelKey: 'nav.queue', icon: '📥' },
    settings: { component: Settings, labelKey: 'nav.settings', icon: '⚙' },
  };
</script>

{#if showSetupWizard}
  <div style="position: fixed; inset: 0; background: rgba(0,0,0,0.7); backdrop-filter: blur(8px); display: flex; align-items: center; justify-content: center; z-index: 1000;">
    <div class="card" style="max-width: 480px; width: 90%; padding: 32px; text-align: center;">
      <div style="font-size: 40px; margin-bottom: 16px;">🛠</div>
      <h2 style="font-family: 'Bebas Neue', sans-serif; font-size: 28px; letter-spacing: 1px; margin-bottom: 8px; color: var(--text-primary);">{$_('setup.title')}</h2>
      <p style="color: var(--text-secondary); font-size: 14px; margin-bottom: 24px; line-height: 1.6;">
        {$_('setup.desc')}
      </p>

      <div style="display: flex; flex-direction: column; gap: 12px; margin-bottom: 24px;">
        <!-- yt-dlp -->
        <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px; background: var(--bg-tertiary); border-radius: var(--radius-md); border: 1px solid var(--border);">
          <div style="text-align: left;">
            <div style="font-size: 14px; font-weight: 600; color: var(--text-primary);">yt-dlp</div>
            <div style="font-size: 11px; color: var(--text-muted);">{toolInfo?.yt_dlp_version || $_('setup.not_installed')}</div>
          </div>
          <button class="btn btn-primary" style="padding: 10px 20px; font-size: 13px;"
            on:click={() => handleAutoDownload('yt-dlp')}
            disabled={isDownloading['yt-dlp']}>
            {isDownloading['yt-dlp'] ? $_('settings.downloading') : $_('setup.auto_download')}
          </button>
        </div>
        {#if dlStatus['yt-dlp']}
          <div style="font-size: 12px; color: var(--text-secondary);">{dlStatus['yt-dlp']}</div>
        {/if}

        <!-- ffmpeg -->
        <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px; background: var(--bg-tertiary); border-radius: var(--radius-md); border: 1px solid var(--border);">
          <div style="text-align: left;">
            <div style="font-size: 14px; font-weight: 600; color: var(--text-primary);">ffmpeg</div>
            <div style="font-size: 11px; color: var(--text-muted);">{toolInfo?.ffmpeg ? $_('setup.ready') : $_('setup.not_installed')}</div>
          </div>
          <button class="btn btn-primary" style="padding: 10px 20px; font-size: 13px;"
            on:click={() => handleAutoDownload('ffmpeg')}
            disabled={isDownloading['ffmpeg']}>
            {isDownloading['ffmpeg'] ? $_('settings.downloading') : $_('setup.auto_download')}
          </button>
        </div>
        {#if dlStatus['ffmpeg']}
          <div style="font-size: 12px; color: var(--text-secondary);">{dlStatus['ffmpeg']}</div>
        {/if}
      </div>

      <div style="display: flex; gap: 10px; justify-content: center;">
        <button class="btn btn-secondary" on:click={handleDismissSetup}>{$_('setup.dismiss')}</button>
        <button class="btn btn-ghost" on:click={() => { handleDismissSetup(); activeView = 'settings'; }}>{$_('setup.manual')}</button>
      </div>
    </div>
  </div>
{/if}

<div class="app-container">
  <div class="titlebar">
    <div class="titlebar-left">
      <div class="app-icon">YD</div>
      <span class="app-title">{$_('app.title')}</span>
      <span class="app-subtitle">{$_('app.subtitle')}</span>
    </div>
    <div class="window-controls">
      <span class="btn btn-ghost" style="padding: 4px 10px; font-size: 11px;">
        {config?.general?.language === 'en' ? 'EN' : '中'}
      </span>
    </div>
  </div>

  <div class="app-body">
    <aside class="sidebar">
      {#each Object.entries(views) as [key, view]}
        <button
          class="nav-item"
          class:active={activeView === key}
          on:click={() => activeView = key}
        >
          <span class="nav-icon">{view.icon}</span>
          <span>{$_(view.labelKey)}</span>
          {#if key === 'queue' && downloadCount > 0}
            <span class="badge badge-primary" style="margin-left: auto; padding: 2px 8px; font-size: 10px;">
              {downloadCount}
            </span>
          {/if}
        </button>
      {/each}

      <div class="sidebar-footer">
        <div class="status-row">
          <span>yt-dlp</span>
          <span style="color: {toolInfo?.yt_dlp ? 'var(--success)' : 'var(--text-muted)'}; font-weight: 500;">
            {toolInfo?.yt_dlp_version || $_('status.not_detected')}
          </span>
        </div>
        <div class="status-row">
          <span>ffmpeg</span>
          <span style="color: {toolInfo?.ffmpeg ? 'var(--success)' : 'var(--text-muted)'}; font-weight: 500;">
            {toolInfo?.ffmpeg ? $_('setup.ready') : $_('status.not_detected')}
          </span>
        </div>
        <div class="status-row">
          <span>ffplay</span>
          <span style="color: {toolInfo?.ffplay ? 'var(--success)' : 'var(--text-muted)'}; font-weight: 500;">
            {toolInfo?.ffplay ? $_('setup.ready') : $_('status.not_detected')}
          </span>
        </div>
        <div class="status-row" style="margin-top: 10px;">
          <span>{$_('status.engine')}</span>
          <span class="status-dot"></span>
        </div>
      </div>
    </aside>

    <main class="main-content">
      {#if activeView === 'simple'}
        <div class="view-animate"><SimpleMode {config} /></div>
      {:else if activeView === 'advanced'}
        <div class="view-animate"><AdvancedMode {config} /></div>
      {:else if activeView === 'queue'}
        <div class="view-animate"><DownloadQueue {config} ffplayAvailable={!!toolInfo?.ffplay} /></div>
      {:else if activeView === 'settings'}
        <div class="view-animate">
          <Settings {config} on:saved={(e) => {
            config = e.detail;
            applyConfig(config);
          }} />
        </div>
      {/if}
    </main>
  </div>
</div>
