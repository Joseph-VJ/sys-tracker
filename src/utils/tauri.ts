/**
 * Tauri utility functions for frontend-backend communication
 */
import { invoke } from '@tauri-apps/api/core';

/**
 * Check if running inside Tauri environment
 */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI__' in window;
}

/**
 * Invoke a Tauri command with type safety
 */
export async function invokeCommand<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new Error(`Cannot invoke '${cmd}' - not running in Tauri environment`);
  }
  return invoke<T>(cmd, args);
}

/**
 * Safe invoke that returns null on error (for optional features)
 */
export async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  try {
    return await invokeCommand<T>(cmd, args);
  } catch (error) {
    console.warn(`Command '${cmd}' failed:`, error);
    return null;
  }
}
