/**
 * Tauri IPC bridge utilities
 */
import { invoke } from '@tauri-apps/api/core';

// ─── Config ───────────────────────────────────────────────────────────

export async function getConfig() {
  return await invoke('get_config');
}

export async function saveConfig(config) {
  return await invoke('save_config', { config });
}

export async function updatePaths(paths) {
  return await invoke('update_paths', { paths });
}

export async function updateNetwork(network) {
  return await invoke('update_network', { network });
}

export async function savePreset(preset) {
  return await invoke('save_preset', { preset });
}

export async function deletePreset(name) {
  return await invoke('delete_preset', { name });
}

export async function detectTools() {
  return await invoke('detect_tools');
}

export async function getConfigPath() {
  return await invoke('get_config_path');
}

// ─── Downloads ──────────────────────────────────────────────────────────

export async function addDownload(url, formatName, outputPath) {
  return await invoke('add_download', { url, formatName, outputPath });
}

export async function startDownload(id) {
  return await invoke('start_download', { id });
}

export async function cancelDownload(id) {
  return await invoke('cancel_download', { id });
}

export async function removeDownload(id) {
  return await invoke('remove_download', { id });
}

export async function getTasks() {
  return await invoke('get_tasks');
}

export async function getActiveTasks() {
  return await invoke('get_active_tasks');
}

// ─── Open Directory ───────────────────────────────────────────────────────

export async function openOutputDir(path) {
  return await invoke('open_output_dir', { path });
}

// ─── Play Video ─────────────────────────────────────────────────────────────

export async function playVideo(filePath) {
  return await invoke('play_with_ffplay', { filePath });
}

// ─── History ───────────────────────────────────────────────────────────────

export async function clearHistory() {
  return await invoke('clear_history');
}

// ─── Formats ────────────────────────────────────────────────────────────

export async function listFormats(url) {
  return await invoke('list_formats', { url });
}

// ─── Tool Auto-Download ───────────────────────────────────────────────────

export async function downloadTool(tool) {
  return await invoke('download_tool', { tool });
}

export async function cancelToolDownload(tool) {
  return await invoke('cancel_tool_download', { tool });
}
