<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { ask } from "@tauri-apps/plugin-dialog";
  import { attachPrompt } from "./syncConfig.svelte";
  import { tr } from "./i18n.svelte";
  import type { GoogleDriveSyncStatus } from "./types";

  let dialog = $state<HTMLDialogElement>();
  let pending = $state(false);
  let attaching = $state(false);
  let error = $state("");

  function update(status: GoogleDriveSyncStatus) {
    if (status.attachPending && !pending) attachPrompt.dismissed = false;
    pending = status.attachPending;
  }

  $effect(() => {
    invoke<GoogleDriveSyncStatus>("gdrive_sync_state").then(update);
    const unlisten = listen<GoogleDriveSyncStatus>("sync://status", ({ payload }) => update(payload));
    return () => {
      unlisten.then((fn) => fn());
    };
  });

  $effect(() => {
    if (!dialog) return;
    if (pending && !attachPrompt.dismissed) {
      if (!dialog.open) dialog.showModal();
    } else if (dialog.open && !attaching) {
      dialog.close();
    }
  });

  async function attach(choice: "merge" | "device" | "cloud") {
    if (choice === "device") {
      const confirmed = await ask(
        tr(
          "这将会永久删除 Google Drive 上的书库，并用当前设备的书库替换。仅存在于云端的内容将会丢失。",
          "This permanently deletes the library on Google Drive and replaces it with this device. Anything only on Google Drive will be lost.",
        ),
        {
          title: tr("确定上传到 Google Drive？", "Upload to Google Drive?"),
          kind: "warning",
          okLabel: tr("替换", "Replace"),
          cancelLabel: tr("取消", "Cancel"),
        },
      );
      if (!confirmed) return;
    } else if (choice === "cloud") {
      const confirmed = await ask(
        tr(
          "这将会永久删除当前设备的书库，并用 Google Drive 上的书库替换。仅存在于本机的内容将会丢失。",
          "This permanently deletes the library on this device and replaces it with Google Drive. Anything only on this device will be lost.",
        ),
        {
          title: tr("确定从 Google Drive 下载？", "Download from Google Drive?"),
          kind: "warning",
          okLabel: tr("替换", "Replace"),
          cancelLabel: tr("取消", "Cancel"),
        },
      );
      if (!confirmed) return;
    }
    attaching = true;
    error = "";
    try {
      await invoke("gdrive_attach", { choice });
      dialog?.close();
    } catch (e) {
      error = String(e);
    } finally {
      attaching = false;
    }
  }
</script>

<dialog class="modal" bind:this={dialog} oncancel={() => (attachPrompt.dismissed = true)}>
  <div class="modal-box max-w-sm">
    <h3 class="mb-2 text-base font-semibold">{tr("合并书库？", "Merge Libraries?")}</h3>
    <p class="text-sm text-base-content/70">{tr("Google Drive 上已存在书库。合并操作将整合两边的变更。", "Google Drive already has a library. Merging combines changes from both.")}</p>
    {#if error}
      <p class="mt-3 select-text whitespace-pre-line text-sm text-error">{error}</p>
    {/if}
    <div class="mt-5 flex flex-col gap-2">
      <button class="btn btn-neutral btn-sm" disabled={attaching} onclick={() => attach("merge")}>{tr("合并", "Merge")}</button>
      <button class="btn btn-outline btn-error btn-sm" disabled={attaching} onclick={() => attach("cloud")}>
        {tr("从 Google Drive 下载覆盖", "Download from Google Drive")}
      </button>
      <button class="btn btn-outline btn-error btn-sm" disabled={attaching} onclick={() => attach("device")}>
        {tr("上传到 Google Drive 覆盖", "Upload to Google Drive")}
      </button>
      <button class="btn btn-sm" disabled={attaching} onclick={() => (attachPrompt.dismissed = true)}>{tr("取消", "Cancel")}</button>
    </div>
  </div>
</dialog>
