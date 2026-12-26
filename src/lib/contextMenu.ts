import { invoke } from "@tauri-apps/api/core";
import type { Menu } from "@tauri-apps/api/menu";
import { isLinux } from "./platform";

/**
 * Show a native Tauri menu with Linux GTK stuck-menu watchdog protection.
 * No-op wrapper on macOS and Windows.
 */
export async function showContextMenu(menu: Menu): Promise<void> {
  if (!isLinux) {
    await menu.popup();
    return;
  }
  await invoke("begin_context_menu");
  try {
    await menu.popup();
  } finally {
    await invoke("end_context_menu");
  }
}
