import { invoke } from "@tauri-apps/api/core";

export const bookmarkImage = $state<{ src: string | null; loaded: boolean }>({
  src: null,
  loaded: false,
});

export async function loadBookmarkImage(): Promise<void> {
  if (bookmarkImage.loaded) return;
  bookmarkImage.loaded = true;
  try {
    bookmarkImage.src = await invoke<string | null>("load_bookmark_image");
  } catch {
    bookmarkImage.src = null;
  }
}

export async function importBookmarkImage(path: string): Promise<string> {
  const dataUrl = await invoke<string>("set_bookmark_image", { path });
  bookmarkImage.src = dataUrl;
  bookmarkImage.loaded = true;
  return dataUrl;
}

export async function clearBookmarkImage(): Promise<void> {
  await invoke("clear_bookmark_image");
  bookmarkImage.src = null;
}
