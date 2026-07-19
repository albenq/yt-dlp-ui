<script>
  import { onMount, onDestroy } from 'svelte';
  import { getTasks, cancelDownload, removeDownload, openOutputDir, clearHistory, playVideo } from './tauri.js';

  import { _ } from './i18n.js';
  export let config = null;
  export let ffplayAvailable = false;

  let tasks = [];
  let intervalId = null;

  onMount(() => {
    loadTasks();
    intervalId = setInterval(loadTasks, 2000);
  });

  onDestroy(() => {
    if (intervalId) clearInterval(intervalId);
  });

  async function loadTasks() {
    try {
      tasks = await getTasks();
    } catch (_) {}
  }

  async function handleCancel(id) {
    try { await cancelDownload(id); } catch (e) { console.error(e); }
  }

  async function handleRemove(id) {
    try { await removeDownload(id); } catch (e) { console.error(e); }
  }

  async function handleOpenDir(path) {
    try {
      await openOutputDir(path);
    } catch (e) {
      console.error('Failed to open directory:', e);
    }
  }

  let playError = '';
  async function handlePlay(filePath) {
    playError = '';
    try {
      await playVideo(filePath);
    } catch (e) {
      playError = `播放失败: ${e}`;
    }
  }

  async function handleClearHistory() {
    try {
      await clearHistory();
      tasks = [];
    } catch (e) {
      console.error('Failed to clear history:', e);
    }
  }

  function formatSize(bytes) {
    if (!bytes) return '';
    if (bytes >= 1073741824) return (bytes / 1073741824).toFixed(1) + ' GiB';
    if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + ' MiB';
    if (bytes >= 1024) return (bytes / 1024).toFixed(1) + ' KiB';
    return bytes + ' B';
  }

  $: activeTasks = tasks.filter(t => t.status === 'Running' || t.status === 'Pending');
  $: completedTasks = tasks.filter(t =>
    t.status === 'Completed' || t.status === 'Failed' || t.status === 'Cancelled'
  );

  function getStatusClass(status) {
    if (status === 'Running') return 'status-downloading';
    if (status === 'Pending') return 'status-pending';
    if (status === 'Completed') return 'status-done';
    if (status === 'Failed') return 'status-error';
    return 'status-pending';
  }

  function getStatusLabel(status) {
    if (status.startsWith('Failed')) return '失败';
    if (status === 'Running') return '下载中';
    if (status === 'Pending') return '等待中';
    if (status === 'Completed') return '完成';
    if (status === 'Cancelled') return '已取消';
    return status;
  }
</script>

<div class="page-header">
  <h1 class="page-title">{$_('queue.title')}</h1>
  <p class="page-desc">{$_('queue.desc')}</p>
</div>

{#if tasks.length === 0}
  <div class="card" style="text-align: center; padding: 60px 20px;">
    <div style="font-size: 48px; margin-bottom: 16px; opacity: 0.5;">📥</div>
    <div style="font-size: 18px; font-weight: 600; color: var(--text-secondary); margin-bottom: 8px;">暂无下载任务</div>
    <div style="font-size: 13px; color: var(--text-muted);">在简单模式或高级模式中添加下载任务</div>
  </div>
{:else}
  <div class="card">
    <div class="card-header">
      <div class="card-title">进行中</div>
      <span class="badge badge-primary">{activeTasks.length} 个任务</span>
    </div>

    {#if activeTasks.length === 0}
      <div style="padding: 20px; text-align: center; color: var(--text-muted); font-size: 13px;">暂无活动任务</div>
    {:else}
      {#each activeTasks as task}
        <div class="queue-item" style="background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); padding: 16px; margin-bottom: 12px;">
          <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 12px;">
            <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); display: flex; align-items: center; gap: 8px; flex: 1; min-width: 0;">
              <span>{task.format_name === '仅音频 MP3' ? '🎵' : '🎬'}</span>
              <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{task.url}</span>
            </div>
            <span style="font-size: 11px; font-weight: 600; padding: 4px 10px; border-radius: 20px; text-transform: uppercase; letter-spacing: 0.5px; background: {task.status === 'Running' ? 'rgba(245,158,11,0.12)' : 'rgba(161,161,170,0.12)'}; color: {task.status === 'Running' ? 'var(--accent-primary)' : 'var(--text-secondary)'}; flex-shrink: 0;">
              {getStatusLabel(task.status)}
            </span>
          </div>

          <div style="height: 6px; background: var(--bg-secondary); border-radius: 3px; overflow: hidden; margin-bottom: 8px;">
            <div style="height: 100%; width: {task.progress}%; background: linear-gradient(90deg, var(--accent-primary), var(--accent-primary-hover)); border-radius: 3px; transition: width 0.3s ease;"></div>
          </div>

          <div style="display: flex; justify-content: space-between; font-size: 11px; color: var(--text-muted); font-family: 'JetBrains Mono', monospace;">
            <span>{task.progress.toFixed(1)}%</span>
            <span>{task.speed}</span>
            <span>{task.eta ? `剩余 ${task.eta}` : ''}</span>
          </div>

          <div style="display: flex; gap: 8px; margin-top: 12px;">
            {#if task.status === 'Running'}
              <button class="btn btn-secondary" disabled>⏸ 暂停</button>
              <button class="btn btn-danger" on:click={() => handleCancel(task.id)}>✕ 取消</button>
            {:else if task.status === 'Pending'}
              <button class="btn btn-danger" on:click={() => handleCancel(task.id)}>✕ 移除</button>
            {/if}
          </div>
        </div>
      {/each}
    {/if}
  </div>

  {#if completedTasks.length > 0}
    <div class="card">
      <div class="card-header">
        <div class="card-title">{$_('queue.completed')}</div>
        <div style="display: flex; align-items: center; gap: 8px;">
          <span class="badge">{completedTasks.length} {$_('queue.tasks')}</span>
          {#if completedTasks.length > 0}
            <button class="btn btn-ghost" style="padding: 4px 12px; font-size: 11px;" on:click={handleClearHistory}>{$_('queue.clear_all')}</button>
          {/if}
        </div>
      </div>

      {#each completedTasks as task}
        <div class="queue-item" style="background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius-md); padding: 16px; margin-bottom: 12px; opacity: 0.7;">
          <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px;">
            <div style="font-size: 14px; font-weight: 600; color: var(--text-primary); display: flex; align-items: center; gap: 8px; flex: 1; min-width: 0;">
              <span>{task.status === 'Completed' ? '✅' : '❌'}</span>
              <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{task.url}</span>
            </div>
            <span style="font-size: 11px; font-weight: 600; padding: 4px 10px; border-radius: 20px; text-transform: uppercase; letter-spacing: 0.5px; background: {task.status === 'Completed' ? 'rgba(34,197,94,0.12)' : task.status.startsWith('Failed') ? 'rgba(239,68,68,0.12)' : 'rgba(161,161,170,0.12)'}; color: {task.status === 'Completed' ? 'var(--success)' : task.status.startsWith('Failed') ? 'var(--error)' : 'var(--text-secondary)'}; flex-shrink: 0;">
              {getStatusLabel(task.status)}
            </span>
          </div>
          <div style="display: flex; justify-content: space-between; font-size: 11px; color: var(--text-muted); font-family: 'JetBrains Mono', monospace;">
            <span>格式: {task.format_name}</span>
            <span>{task.total_bytes ? formatSize(task.total_bytes) : ''}</span>
            <span>{task.completed_at ? task.completed_at : ''}</span>
          </div>
          <div style="display: flex; gap: 8px; margin-top: 8px;">
            <button class="btn btn-secondary" on:click={() => handleOpenDir(task.output_path)}>📂 打开目录</button>
            {#if ffplayAvailable && task.file_path}
              <button class="btn btn-primary" style="padding: 8px 16px; font-size: 12px;" on:click={() => handlePlay(task.file_path)}>▶ 播放</button>
            {/if}
            <button class="btn btn-ghost" on:click={() => handleRemove(task.id)}>🗑 删除记录</button>
          </div>
          {#if playError}
            <div style="margin-top: 6px; font-size: 12px; color: var(--error);">{playError}</div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
{/if}
