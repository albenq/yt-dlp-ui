<script>
  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { open } from '@tauri-apps/plugin-dialog';
  import { _, setLang } from './i18n.js';
  import { getConfig, saveConfig, updatePaths, updateNetwork, getConfigPath, detectTools, downloadTool, cancelToolDownload } from './tauri.js';

  export let config = null;
  const dispatch = createEventDispatcher();

  let cfg = {
    general: { theme: 'dark', language: 'zh-CN', max_concurrent_downloads: 3, check_updates: true, auto_detect_tools: false, keep_history: true },
    paths: { yt_dlp: '', ffmpeg: '', ffprobe: '', output_dir: './downloads' },
    network: { proxy: '', cookies_file: '' },
  };
  let configPath = '';
  let saveMsg = '';
  let isSaving = false;

  // Tool download state
  let dlProgress = {
    'yt-dlp': { progress: 0, status: '', message: '', active: false },
    'ffmpeg': { progress: 0, status: '', message: '', active: false },
  };
  let unlisten = null;

  onMount(() => {
    listen('tool-download-progress', (event) => {
      const { tool, progress, status, message } = event.payload;
      dlProgress[tool] = {
        progress: Math.round(progress),
        status,
        message,
        active: status === 'downloading' || status === 'extracting',
      };
      // Force re-render
      dlProgress = dlProgress;
    }).then(fn => unlisten = fn);
  });

  onDestroy(() => {
    if (unlisten) unlisten();
  });

  $: if (config) {
    cfg = JSON.parse(JSON.stringify(config));
  }

  async function loadConfigPath() {
    try { configPath = await getConfigPath(); } catch (_) {}
  }
  loadConfigPath();

  async function handleDetectTools() {
    try {
      const tools = await detectTools();
      if (tools.yt_dlp) cfg.paths.yt_dlp = tools.yt_dlp;
      if (tools.ffmpeg) cfg.paths.ffmpeg = tools.ffmpeg;
      if (tools.ffprobe) cfg.paths.ffprobe = tools.ffprobe;
      saveMsg = '工具检测完成';
    } catch (e) {
      saveMsg = `检测失败: ${e}`;
    }
  }

  async function handleDownloadTool(tool) {
    try {
      await downloadTool(tool);
    } catch (e) {
      saveMsg = `下载失败: ${e}`;
    }
  }

  async function handleCancelDownload(tool) {
    try {
      await cancelToolDownload(tool);
    } catch (_) {}
  }

  async function handleSave() {
    isSaving = true;
    saveMsg = '';
    try {
      await saveConfig(cfg);
      saveMsg = '设置已保存到 portable-config.json';
      dispatch('saved', cfg);
    } catch (e) {
      saveMsg = `保存失败: ${e}`;
    }
    isSaving = false;
  }

  async function handleBrowse(targetField) {
    try {
      const selected = await open({ directory: true, multiple: false, title: '选择下载目录' });
      if (selected) {
        if (targetField === 'yt_dlp') cfg.paths.yt_dlp = selected;
        else if (targetField === 'ffmpeg') cfg.paths.ffmpeg = selected;
        else if (targetField === 'ffprobe') cfg.paths.ffprobe = selected;
        else if (targetField === 'cookies') cfg.network.cookies_file = selected;
        else cfg.paths.output_dir = selected;
      }
    } catch (e) {
      saveMsg = `选择失败: ${e}`;
    }
  }

  function handleReset() {
    if (confirm('确认重置所有设置为默认值？')) {
      cfg = {
        general: { theme: 'dark', language: 'zh-CN', max_concurrent_downloads: 3, check_updates: true, auto_detect_tools: false, keep_history: true },
        paths: { yt_dlp: '', ffmpeg: '', ffprobe: '', output_dir: './downloads' },
        network: { proxy: '', cookies_file: '' },
      };
    }
  }

  function handleExport() {
    alert('导出功能将在桌面版本中可用');
  }
</script>

<div class="page-header">
  <h1 class="page-title">{$_('settings.title')}</h1>
  <p class="page-desc">{$_('settings.desc')}</p>
</div>

<!-- Environment Paths -->
<div class="card">
  <div class="card-header">
    <div class="card-title">{$_('settings.env')}</div>
    <button class="btn btn-secondary" on:click={handleDetectTools}>{$_('settings.detect')}</button>
  </div>

    <div style="display: flex; align-items: flex-start; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">yt-dlp 路径</div>
      <div style="font-size: 12px; color: var(--text-muted);">应用会自动检测，也可手动指定</div>
    </div>
    <div style="display: flex; flex-direction: column; align-items: stretch; gap: 8px; min-width: 300px;">
      <div style="display: flex; align-items: center; gap: 10px;">
        <input type="text" bind:value={cfg.paths.yt_dlp} placeholder="自动检测中..." />
        <button class="btn btn-secondary" on:click={() => handleBrowse('yt_dlp')}>浏览</button>
      </div>
      {#if dlProgress['yt-dlp'].active}
        <div style="display: flex; align-items: center; gap: 8px;">
          <div style="flex: 1; height: 6px; background: var(--bg-tertiary); border-radius: 3px; overflow: hidden;">
            <div style="width: {dlProgress['yt-dlp'].progress}%; height: 100%; background: linear-gradient(90deg, var(--accent-primary), var(--accent-secondary)); border-radius: 3px; transition: width 0.3s ease;"></div>
          </div>
          <span style="font-size: 11px; color: var(--text-secondary); min-width: 35px; text-align: right;">{dlProgress['yt-dlp'].progress}%</span>
          <button class="btn btn-ghost" style="padding: 2px 8px; font-size: 11px;" on:click={() => handleCancelDownload('yt-dlp')}>取消</button>
        </div>
      {:else if !cfg.paths.yt_dlp}
        <button class="btn btn-primary" style="padding: 8px 14px; font-size: 12px;" on:click={() => handleDownloadTool('yt-dlp')}>
          ⬇ 自动下载 yt-dlp
        </button>
      {/if}
      {#if dlProgress['yt-dlp'].message}
        <div style="font-size: 11px; color: {dlProgress['yt-dlp'].status === 'error' ? 'var(--error)' : 'var(--success)'};">{dlProgress['yt-dlp'].message}</div>
      {/if}
    </div>
  </div>

  <div style="display: flex; align-items: flex-start; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">ffmpeg 路径</div>
      <div style="font-size: 12px; color: var(--text-muted);">用于合并视频/音频流、嵌入字幕。可手动指定。</div>
    </div>
    <div style="display: flex; flex-direction: column; align-items: stretch; gap: 8px; min-width: 300px;">
      <div style="display: flex; align-items: center; gap: 10px;">
        <input type="text" bind:value={cfg.paths.ffmpeg} placeholder="未设置" />
        <button class="btn btn-secondary" on:click={() => handleBrowse('ffmpeg')}>浏览</button>
      </div>
      {#if dlProgress['ffmpeg'].active}
        <div style="display: flex; align-items: center; gap: 8px;">
          <div style="flex: 1; height: 6px; background: var(--bg-tertiary); border-radius: 3px; overflow: hidden;">
            <div style="width: {dlProgress['ffmpeg'].progress}%; height: 100%; background: linear-gradient(90deg, var(--accent-primary), var(--accent-secondary)); border-radius: 3px; transition: width 0.3s ease;"></div>
          </div>
          <span style="font-size: 11px; color: var(--text-secondary); min-width: 35px; text-align: right;">{dlProgress['ffmpeg'].progress}%</span>
          <button class="btn btn-ghost" style="padding: 2px 8px; font-size: 11px;" on:click={() => handleCancelDownload('ffmpeg')}>取消</button>
        </div>
      {:else if !cfg.paths.ffmpeg}
        <button class="btn btn-primary" style="padding: 8px 14px; font-size: 12px;" on:click={() => handleDownloadTool('ffmpeg')}>
          ⬇ 自动下载 ffmpeg
        </button>
      {/if}
      {#if dlProgress['ffmpeg'].message}
        <div style="font-size: 11px; color: {dlProgress['ffmpeg'].status === 'error' ? 'var(--error)' : 'var(--success)'};">{dlProgress['ffmpeg'].message}</div>
      {/if}
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">ffprobe 路径</div>
      <div style="font-size: 12px; color: var(--text-muted);">媒体信息探针，通常与 ffmpeg 同目录</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px;">
      <input type="text" bind:value={cfg.paths.ffprobe} placeholder="自动检测中..." />
      <button class="btn btn-secondary" on:click={() => handleBrowse('ffprobe')}>浏览</button>
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0;">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">{$_('settings.output_dir')}</div>
      <div style="font-size: 12px; color: var(--text-muted);">{$_('settings.output_dir.desc')}</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px;">
      <input type="text" bind:value={cfg.paths.output_dir} />
      <button class="btn btn-secondary" on:click={() => handleBrowse('output_dir')}>浏览</button>
    </div>
  </div>
</div>

<!-- Network -->
<div class="card">
  <div class="card-header">
    <div class="card-title">网络与下载</div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">代理</div>
      <div style="font-size: 12px; color: var(--text-muted);">HTTP/HTTPS/SOCKS 代理地址</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px;">
      <input type="text" bind:value={cfg.network.proxy} placeholder="http://127.0.0.1:7890" />
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">Cookie 文件</div>
      <div style="font-size: 12px; color: var(--text-muted);">用于下载需要登录的内容</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px;">
      <input type="text" bind:value={cfg.network.cookies_file} placeholder="未选择" />
      <button class="btn btn-secondary" on:click={() => handleBrowse('cookies')}>浏览</button>
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0;">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">最大并行下载数</div>
      <div style="font-size: 12px; color: var(--text-muted);">同时进行的下载任务数量</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <select bind:value={cfg.general.max_concurrent_downloads} style="width: 120px;">
        <option value={1}>1</option>
        <option value={3}>3</option>
        <option value={5}>5</option>
        <option value={10}>10</option>
      </select>
    </div>
  </div>
</div>

<!-- Application -->
<div class="card">
  <div class="card-header">
    <div class="card-title">应用与界面</div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">语言</div>
      <div style="font-size: 12px; color: var(--text-muted);">界面语言</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <select bind:value={cfg.general.language} style="width: 120px;">
        <option value="zh-CN">简体中文</option>
        <option value="en">English</option>
      </select>
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">主题</div>
      <div style="font-size: 12px; color: var(--text-muted);">界面主题</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <select bind:value={cfg.general.theme} style="width: 120px;">
        <option value="dark">深色</option>
        <option value="light">浅色</option>
      </select>
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">{$_('settings.auto_detect')}</div>
      <div style="font-size: 12px; color: var(--text-muted);">{$_('settings.auto_detect.desc')}</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <input type="checkbox" bind:checked={cfg.general.auto_detect_tools} style="width: 18px; height: 18px; accent-color: var(--accent-primary);" />
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0; border-bottom: 1px solid var(--border-subtle);">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">{$_('settings.keep_history')}</div>
      <div style="font-size: 12px; color: var(--text-muted);">{$_('settings.keep_history.desc')}</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <input type="checkbox" bind:checked={cfg.general.keep_history} style="width: 18px; height: 18px; accent-color: var(--accent-primary);" />
    </div>
  </div>

  <div style="display: flex; align-items: center; justify-content: space-between; padding: 16px 0;">
    <div style="flex: 1;">
      <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); margin-bottom: 4px;">{$_('settings.update_check')}</div>
      <div style="font-size: 12px; color: var(--text-muted);">{$_('settings.update_check.desc')}</div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; min-width: 300px; justify-content: flex-end;">
      <input type="checkbox" bind:checked={cfg.general.check_updates} style="width: 18px; height: 18px; accent-color: var(--accent-primary);" />
    </div>
  </div>
</div>

<!-- Config Management -->
<div class="card">
  <div class="card-header">
    <div class="card-title">配置管理</div>
  </div>
  <div style="display: flex; gap: 12px; align-items: center;">
    <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: var(--text-muted); flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
      {configPath || 'portable-config.json'}
    </span>
    <button class="btn btn-secondary" disabled>打开文件</button>
    <button class="btn btn-secondary" on:click={handleExport}>导出</button>
    <button class="btn btn-ghost" on:click={handleReset}>重置默认</button>
  </div>
</div>

<!-- Save Button -->
<div style="display: flex; justify-content: flex-end; gap: 12px; margin-top: 12px;">
  {#if saveMsg}
    <div style="display: flex; align-items: center; font-size: 13px; color: {saveMsg.includes('失败') ? 'var(--error)' : 'var(--success)'};">
      {saveMsg}
    </div>
  {/if}
  <button class="btn btn-primary" on:click={handleSave} disabled={isSaving} style="min-width: 140px;">
    {isSaving ? '⏳ 保存中...' : '💾 保存设置'}
  </button>
</div>
