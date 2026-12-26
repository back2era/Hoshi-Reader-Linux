import { invoke } from "@tauri-apps/api/core";
import type { Menu } from "@tauri-apps/api/menu";
import { isLinux } from "./platform";

/**
 * Show a native Tauri context menu. On Linux (Wayland/X11) a position-less popup
 * has no parent window and lands in the center/wrong spot, so anchor it at the
 * pointer inside our window with stuck-menu watchdog protection (0007 & 0022).
 */
export function showContextMenu(menu: Menu): Promise<void> {
  return isLinux ? invoke("popup_menu_at_pointer", { rid: menu.rid }) : menu.popup();
}
