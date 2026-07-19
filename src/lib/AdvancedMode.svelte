<script>
  import { savePreset, addDownload, startDownload, getConfig } from './tauri.js';
  import { _ } from './i18n.js';

  export let config = null;

  let url = '';
  let activeTab = 'general';
  let isDownloading = false;
  let statusMsg = '';
  let presets = [];
  $: urls = url.split('\n').map(u => u.trim()).filter(u => u.length > 0);
  $: urlCount = urls.length;

  // Form state
  let form = {
    format: 'mp4',
    outTmpl: '%(title)s.%(ext)s',
    rateLimit: '无限制',
    concurrent: '3',
    vidFormat: 'bestvideo',
    vidCodec: '自动',
    audFormat: 'bestaudio',
    audQuality: '自动',
    extractAudio: false,
    subs: '不下载',
    subEmbed: '软字幕 (srt/vtt)',
    autoSubs: false,
    proxy: '',
    cookies: '',
    geoBypass: false,
    embedThumb: true,
    writeMeta: true,
    sponsorBlock: false,
  };

  $: if (config?.presets) {
    presets = config.presets;
  }

  let cmdPreview = '';
  $: if (urlCount > 0 || form) {
    cmdPreview = buildArgs();
  }

  const tabs = [
    { id: 'general', labelKey: 'adv.tab.general' },
    { id: 'video', labelKey: 'adv.tab.video' },
    { id: 'audio', labelKey: 'adv.tab.audio' },
    { id: 'subs', labelKey: 'adv.tab.subs' },
    { id: 'network', labelKey: 'adv.tab.network' },
    { id: 'post', labelKey: 'adv.tab.post' },
  ];

  function buildArgs() {
    const args = [];
    args.push('-f');
    if (form.extractAudio) {
      args.push('bestaudio');
    } else if (form.vidFormat === 'bestvideo') {
      args.push('bestvideo*+bestaudio/best');
    } else {
      args.push(`${form.vidFormat}+bestaudio/best`);
    }
    if (form.format !== '默认') {
      args.push('--merge-output-format', form.format);
    }
    args.push('-o', `"${form.outTmpl}"`);
    if (form.embedThumb) args.push('--embed-thumbnail');
    if (form.writeMeta) args.push('--embed-metadata');
    if (form.extractAudio) {
      args.push('--extract-audio');
      if (form.audFormat !== '自动') args.push('--audio-format', form.audFormat);
      if (form.audQuality !== '自动') args.push('--audio-quality', form.audQuality);
    }
    if (form.subs !== '不下载') {
      args.push('--write-subs');
      if (form.subs !== '所有可用字幕') args.push('--sub-langs', `"${form.subs === '仅中文' ? 'zh-CN' : form.subs === '仅英文' ? 'en' : 'zh-CN,en'}"`);
      if (form.subEmbed === '软字幕 (srt/vtt)') args.push('--embed-subs');
    }
    if (form.autoSubs) args.push('--write-auto-subs');
    if (form.proxy) args.push('--proxy', `"${form.proxy}"`);
    if (form.geoBypass) args.push('--geo-bypass');
    if (form.sponsorBlock) args.push('--sponsorblock-remove', 'all');
    if (urlCount > 0) args.push(urls[0]);
    return args.join(' ');
  }

  async function handleDownload() {
    const list = urls;
    if (list.length === 0) return;
    isDownloading = true;
    // Save current params as a temporary preset so startDownload uses these args
    const tempPresetName = '__temp_adv__';
    try {
      await savePreset({ name: tempPresetName, description: '', args: buildArgs(), icon: '⚙' });
    } catch (_) {}
    let ok = 0, fail = 0;
    for (let i = 0; i < list.length; i++) {
      statusMsg = `[${i + 1}/${list.length}] 正在添加...`;
      try {
        const id = await addDownload(list[i], tempPresetName, './downloads');
        await startDownload(id);
        ok++;
      } catch (e) {
        fail++;
        statusMsg = `[${i + 1}/${list.length}] 失败: ${e}`;
      }
    }
    const parts = [];
    if (ok > 0) parts.push(`${ok} 个成功`);
    if (fail > 0) parts.push(`${fail} 个失败`);
    statusMsg = `批量下载完成: ${parts.join('，')}`;
    isDownloading = false;
  }

  async function handleSavePreset() {
    const name = prompt('输入预设名称:');
    if (!name) return;
    try {
      await savePreset({
        name,
        description: '自定义预设',
        args: buildArgs(),
        icon: '🛠',
      });
      alert('预设已保存');
    } catch (e) {
      alert(`保存失败: ${e}`);
    }
  }

  function handleTabClick(tabId) {
    activeTab = tabId;
  }
</script>

<div class="page-header">
  <h1 class="page-title">{$_('adv.title')}</h1>
  <p class="page-desc">{$_('adv.desc')}</p>
</div>

<div class="card">
  <div class="input-group">
    <label class="input-label">视频链接 {#if urlCount > 1}<span class="badge badge-primary" style="margin-left: 8px;">{urlCount} 个链接</span>{/if}</label>
    <textarea
      bind:value={url}
      placeholder="https://..."
      rows={Math.max(3, Math.min(urlCount + 1, 8))}
      style="width: 100%; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); padding: 12px 14px; color: var(--text-primary); font-family: 'Outfit', sans-serif; font-size: 14px; outline: none; transition: var(--transition); resize: vertical;"
    ></textarea>
  </div>

  <div style="display: flex; gap: 4px; margin-bottom: 20px; border-bottom: 1px solid var(--border); padding-bottom: 4px;">
    {#each tabs as tab}
      <button
        class="section-tab"
        class:active={activeTab === tab.id}
        on:click={() => handleTabClick(tab.id)}
        style="padding: 8px 16px; font-size: 12px; font-weight: 600; color: {activeTab === tab.id ? 'var(--accent-primary)' : 'var(--text-muted)'}; cursor: pointer; background: none; border: none; border-bottom: 2px solid {activeTab === tab.id ? 'var(--accent-primary)' : 'transparent'}; margin-bottom: -5px; transition: var(--transition);"
      >{$_(tab.labelKey)}</button>
    {/each}
  </div>

  {#if activeTab === 'general'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">输出格式</label>
        <select bind:value={form.format}>
          <option value="mp4">mp4</option>
          <option value="mkv">mkv</option>
          <option value="webm">webm</option>
          <option value="mp3">mp3</option>
          <option value="flac">flac</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">文件名模板</label>
        <input type="text" bind:value={form.outTmpl} />
      </div>
      <div class="input-group">
        <label class="input-label">下载限速</label>
        <select bind:value={form.rateLimit}>
          <option value="无限制">无限制</option>
          <option value="1M">1 MB/s</option>
          <option value="5M">5 MB/s</option>
          <option value="10M">10 MB/s</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">最大并行数</label>
        <select bind:value={form.concurrent}>
          <option value="1">1</option>
          <option value="3">3</option>
          <option value="5">5</option>
          <option value="10">10</option>
        </select>
      </div>
    </div>
  {:else if activeTab === 'video'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">视频格式选择</label>
        <select bind:value={form.vidFormat}>
          <option value="bestvideo">bestvideo</option>
          <option value="bestvideo[height<=1080]">{'bestvideo[height<=1080]'}</option>
          <option value="bestvideo[height<=720]">{'bestvideo[height<=720]'}</option>
          <option value="bestvideo[height<=480]">{'bestvideo[height<=480]'}</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">视频编码</label>
        <select bind:value={form.vidCodec}>
          <option value="自动">自动</option>
          <option value="h264">h264</option>
          <option value="av1">av1</option>
          <option value="vp9">vp9</option>
        </select>
      </div>
    </div>
    <div class="highlight-box">
      <span>ℹ</span>
      <span>点击下方按钮可列出该链接的可用格式，方便精确选择。</span>
    </div>
    <button class="btn btn-secondary" disabled>🔍 列出可用格式</button>
  {:else if activeTab === 'audio'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">音频格式</label>
        <select bind:value={form.audFormat}>
          <option value="bestaudio">bestaudio</option>
          <option value="bestaudio/best">bestaudio/best</option>
          <option value="mp3">mp3</option>
          <option value="m4a">m4a</option>
          <option value="flac">flac</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">音频质量</label>
        <select bind:value={form.audQuality}>
          <option value="自动">自动</option>
          <option value="320k">320k</option>
          <option value="256k">256k</option>
          <option value="128k">128k</option>
        </select>
      </div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; padding: 12px 14px; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); cursor: pointer; margin-top: 18px;" on:click={() => form.extractAudio = !form.extractAudio}>
      <input type="checkbox" bind:checked={form.extractAudio} on:click={(e) => e.stopPropagation()} />
      <label style="font-size: 13px; color: var(--text-secondary); cursor: pointer; flex: 1;">仅下载音频（跳过视频）</label>
    </div>
  {:else if activeTab === 'subs'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">下载字幕</label>
        <select bind:value={form.subs}>
          <option value="不下载">不下载</option>
          <option value="所有可用字幕">所有可用字幕</option>
          <option value="仅中文">仅中文</option>
          <option value="仅英文">仅英文</option>
          <option value="中文+英文">中文+英文</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">字幕嵌入方式</label>
        <select bind:value={form.subEmbed}>
          <option value="软字幕 (srt/vtt)">软字幕 (srt/vtt)</option>
          <option value="硬编码字幕">硬编码字幕</option>
          <option value="内嵌 + 外部文件">内嵌 + 外部文件</option>
        </select>
      </div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; padding: 12px 14px; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); cursor: pointer; margin-top: 18px;" on:click={() => form.autoSubs = !form.autoSubs}>
      <input type="checkbox" bind:checked={form.autoSubs} />
      <label style="font-size: 13px; color: var(--text-secondary); cursor: pointer; flex: 1;">同时下载自动生成的字幕</label>
    </div>
  {:else if activeTab === 'network'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">代理地址</label>
        <input type="text" bind:value={form.proxy} placeholder="http://127.0.0.1:7890" />
      </div>
      <div class="input-group">
        <label class="input-label">Cookie 文件</label>
        <input type="text" bind:value={form.cookies} placeholder="未选择" disabled />
      </div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; padding: 12px 14px; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); cursor: pointer; margin-top: 18px;" on:click={() => form.geoBypass = !form.geoBypass}>
      <input type="checkbox" bind:checked={form.geoBypass} />
      <label style="font-size: 13px; color: var(--text-secondary); cursor: pointer; flex: 1;">模拟特定地区 (--geo-bypass)</label>
    </div>
  {:else if activeTab === 'post'}
    <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px;">
      <div class="input-group">
        <label class="input-label">嵌入缩略图</label>
        <select bind:value={form.embedThumb}>
          <option value={true}>是</option>
          <option value={false}>否</option>
        </select>
      </div>
      <div class="input-group">
        <label class="input-label">写入元数据</label>
        <select bind:value={form.writeMeta}>
          <option value={true}>是</option>
          <option value={false}>否</option>
        </select>
      </div>
    </div>
    <div style="display: flex; align-items: center; gap: 10px; padding: 12px 14px; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); cursor: pointer; margin-top: 18px;" on:click={() => form.sponsorBlock = !form.sponsorBlock}>
      <input type="checkbox" bind:checked={form.sponsorBlock} />
      <label style="font-size: 13px; color: var(--text-secondary); cursor: pointer; flex: 1;">移除 SponsorBlock 片段（广告/开场）</label>
    </div>
  {/if}
</div>

<div class="card">
  <div class="card-header">
    <div class="card-title">预设</div>
    <div style="display: flex; gap: 8px;">
      <button class="btn btn-secondary" on:click={handleSavePreset}>💾 保存当前为预设</button>
      <button class="btn btn-ghost" disabled>导入</button>
      <button class="btn btn-ghost" disabled>导出</button>
    </div>
  </div>
  <div style="display: flex; gap: 10px; flex-wrap: wrap;">
    {#each presets as p}
      <span class="badge badge-primary">{p.icon || '🛠'} {p.name}</span>
    {/each}
  </div>
</div>

<div class="card">
  <div class="card-header">
    <div class="card-title">完整命令</div>
    <span class="badge">可编辑</span>
  </div>
  <div style="background: #000; border: 1px solid var(--border); border-radius: var(--radius-md); padding: 16px; font-family: 'JetBrains Mono', monospace; font-size: 12px; line-height: 1.6; color: #22c55e; overflow-x: auto; white-space: pre-wrap; word-break: break-all; min-height: 60px;">
    yt-dlp {cmdPreview}
    {#if urlCount > 1}
      <div style="color: var(--accent-primary); margin-top: 4px;">... 共 {urlCount} 个链接，将依次添加到队列</div>
    {/if}
  </div>
  <button class="btn btn-primary" style="margin-top: 16px; width: 100%;" on:click={handleDownload} disabled={isDownloading || urlCount === 0}>
    {isDownloading ? '⏳ 处理中...' : urlCount > 1 ? `⬇ 批量下载 (${urlCount})` : '▶ 执行下载'}
  </button>
  {#if statusMsg}
    <div style="margin-top: 12px; font-size: 13px; color: var(--text-secondary); text-align: center;">{statusMsg}</div>
  {/if}
</div>
