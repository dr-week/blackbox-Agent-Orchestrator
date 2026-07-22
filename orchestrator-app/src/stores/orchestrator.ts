import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'

export const useOrchestratorStore = defineStore('orchestrator', () => {
  /**
   * Initialize the Stitch/Gemini API key.
   * The key is passed to the Rust backend via Tauri invoke
   * and stored securely in AppState — never exposed to the frontend bundle.
   */
  const initStitchKey = async (key: string) => {
    await invoke('set_stitch_key', { key })
  }

  /**
   * Run the full Blackbox pipeline:
   * 1. Gemini generates a plan (via Rust backend)
   * 2. Output formatted as unified diff / patch schema
   * 3. Dispatched over WebSocket to VS Code Bridge
   */
  const runPipeline = async (userPrompt: string): Promise<string> => {
    return await invoke('dispatch_plan_to_blackbox', { prompt: userPrompt })
  }

  return { initStitchKey, runPipeline }
})

