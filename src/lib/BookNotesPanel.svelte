<script lang="ts">
  import { tick } from "svelte";
  import { BookText, Pencil, Plus, Search, Trash2, X } from "@lucide/svelte";
  import { relativeDate } from "./relativeDate";
  import { tr } from "./i18n.svelte";
  import type { BookNote } from "./types";

  const WIDTH_STORAGE_KEY = "bookNotesPanelWidth";
  const MIN_WIDTH = 240;
  const MAX_WIDTH = 520;
  const DEFAULT_WIDTH = 320;

  let {
    notes,
    macChrome = false,
    draftRequest = null,
    onSave,
    onClose,
    onResizeStart,
    onResizeEnd,
  }: {
    notes: BookNote[];
    macChrome?: boolean;
    draftRequest?: { seq: number; term: string; reading: string } | null;
    onSave: (notes: BookNote[]) => void;
    onClose: () => void;
    onResizeStart?: () => void;
    onResizeEnd?: () => void;
  } = $props();

  function loadStoredWidth(): number {
    try {
      const raw = Number(localStorage.getItem(WIDTH_STORAGE_KEY));
      if (Number.isFinite(raw) && raw >= MIN_WIDTH && raw <= MAX_WIDTH) return raw;
    } catch {
      // ignore storage errors
    }
    return DEFAULT_WIDTH;
  }

  let width = $state(loadStoredWidth());
  let resizing = $state(false);
  let search = $state("");
  let composerOpen = $state(false);
  let editingId = $state<string | null>(null);
  let draftTerm = $state("");
  let draftReading = $state("");
  let draftComment = $state("");
  let lastHandledSeq = 0;

  let termInputEl = $state<HTMLInputElement>();
  let commentInputEl = $state<HTMLTextAreaElement>();

  $effect(() => {
    if (!draftRequest || draftRequest.seq === lastHandledSeq) return;
    lastHandledSeq = draftRequest.seq;

    const cleanTerm = draftRequest.term.trim();
    const cleanReading = draftRequest.reading.trim();
    const existing = notes.find((n) => n.term.trim().toLowerCase() === cleanTerm.toLowerCase());

    search = "";
    composerOpen = true;
    if (existing) {
      editingId = existing.id;
      draftTerm = existing.term;
      draftReading = existing.reading || cleanReading;
      draftComment = existing.comment;
    } else {
      editingId = null;
      draftTerm = cleanTerm;
      draftReading = cleanReading;
      draftComment = "";
    }

    tick().then(() => {
      if (cleanTerm || existing) {
        commentInputEl?.focus();
      } else {
        termInputEl?.focus();
      }
    });
  });

  const sortedNotes = $derived(
    [...notes].sort((a, b) => b.updatedAt - a.updatedAt || b.createdAt - a.createdAt),
  );

  const filteredNotes = $derived.by(() => {
    const q = search.trim().toLowerCase();
    if (!q) return sortedNotes;
    return sortedNotes.filter((note) =>
      note.term.toLowerCase().includes(q) ||
      note.reading.toLowerCase().includes(q) ||
      note.comment.toLowerCase().includes(q),
    );
  });

  function openNewComposer() {
    editingId = null;
    draftTerm = "";
    draftReading = "";
    draftComment = "";
    composerOpen = true;
    tick().then(() => termInputEl?.focus());
  }

  function openEditComposer(note: BookNote) {
    editingId = note.id;
    draftTerm = note.term;
    draftReading = note.reading;
    draftComment = note.comment;
    composerOpen = true;
    tick().then(() => commentInputEl?.focus());
  }

  function cancelComposer() {
    composerOpen = false;
    editingId = null;
    draftTerm = "";
    draftReading = "";
    draftComment = "";
  }

  function saveDraft() {
    const term = draftTerm.trim();
    if (!term) {
      termInputEl?.focus();
      return;
    }
    const reading = draftReading.trim();
    const comment = draftComment.trim();
    const now = Date.now();

    let nextNotes: BookNote[];
    if (editingId) {
      nextNotes = notes.map((note) =>
        note.id === editingId
          ? { ...note, term, reading, comment, updatedAt: now }
          : note,
      );
    } else {
      const created: BookNote = {
        id: crypto.randomUUID(),
        term,
        reading,
        comment,
        createdAt: now,
        updatedAt: now,
      };
      nextNotes = [created, ...notes];
    }

    onSave(nextNotes);
    cancelComposer();
  }

  function deleteNote(id: string) {
    const nextNotes = notes.filter((n) => n.id !== id);
    if (editingId === id) cancelComposer();
    onSave(nextNotes);
  }

  function handleComposerKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      cancelComposer();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      saveDraft();
    }
  }

  function startResize(e: PointerEvent) {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = width;
    resizing = true;
    onResizeStart?.();

    const onMove = (moveEvent: PointerEvent) => {
      const delta = startX - moveEvent.clientX;
      width = Math.max(MIN_WIDTH, Math.min(MAX_WIDTH, Math.round(startWidth + delta)));
    };

    const onUp = () => {
      resizing = false;
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onUp);
      try {
        localStorage.setItem(WIDTH_STORAGE_KEY, String(width));
      } catch {
        // ignore storage errors
      }
      onResizeEnd?.();
    };

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onUp);
  }
</script>

<aside
  aria-label={tr("本书注释", "Book Notes")}
  class="relative flex h-full shrink-0 flex-col border-l border-base-content/10 bg-base-100"
  class:pt-9={macChrome}
  style="width: {width}px"
>
  <div
    role="separator"
    aria-orientation="vertical"
    aria-label={tr("调整注释窗宽度", "Resize notes panel")}
    class="absolute inset-y-0 -left-1 z-20 w-2 cursor-col-resize transition-colors hover:bg-primary/30 {resizing ? 'bg-primary/40' : ''}"
    onpointerdown={startResize}
  ></div>

  <div class="flex shrink-0 items-center justify-between gap-2 border-b border-base-content/10 px-3 py-2.5">
    <div class="flex items-center gap-1.5">
      <BookText class="size-4 text-primary" />
      <h2 class="text-sm font-semibold">{tr("本书注释", "Book Notes")}</h2>
      {#if notes.length > 0}
        <span class="badge badge-xs badge-ghost font-mono tabular-nums">{notes.length}</span>
      {/if}
    </div>
    <div class="flex items-center gap-1">
      <button
        type="button"
        class="btn btn-ghost btn-xs gap-1"
        title={tr("新增注释", "Add Note")}
        onclick={openNewComposer}
      >
        <Plus class="size-3.5" />
        <span>{tr("新增", "Add")}</span>
      </button>
      <button
        type="button"
        class="btn btn-ghost btn-xs btn-square text-base-content/60"
        title={tr("关闭", "Close")}
        onclick={onClose}
      >
        <X class="size-3.5" />
      </button>
    </div>
  </div>

  <div class="shrink-0 border-b border-base-content/10 px-3 py-2">
    <label class="input input-sm flex w-full items-center gap-1.5 bg-base-200/70">
      <Search class="size-3.5 shrink-0 text-base-content/50" />
      <input
        type="text"
        class="min-w-0 grow text-xs"
        placeholder={tr("搜索词条、读音或注释...", "Search term, reading, or note...")}
        bind:value={search}
      />
      {#if search}
        <button
          type="button"
          class="btn btn-ghost btn-xs btn-square -mr-1.5 size-5 min-h-0 text-base-content/50"
          title={tr("清空搜索", "Clear search")}
          onclick={() => (search = "")}
        >
          <X class="size-3" />
        </button>
      {/if}
    </label>
  </div>

  {#if composerOpen}
    <div
      class="shrink-0 space-y-2 border-b border-base-content/10 bg-base-200/50 p-3"
      onkeydown={handleComposerKeydown}
      role="region"
      aria-label={editingId ? tr("编辑注释", "Edit Note") : tr("新建注释", "New Note")}
    >
      <div class="flex items-center justify-between text-xs font-medium text-base-content/70">
        <span>{editingId ? tr("编辑注释", "Edit Note") : tr("新增词条注释", "New Glossary Note")}</span>
        <span class="text-[11px] text-base-content/45">{tr("Ctrl+Enter 保存", "Ctrl+Enter to save")}</span>
      </div>
      <input
        bind:this={termInputEl}
        type="text"
        class="input input-sm input-bordered w-full bg-base-100 text-sm font-medium select-text"
        placeholder={tr("名称 / 词条（如：饕餮、景麒）", "Term / Name")}
        bind:value={draftTerm}
      />
      <input
        type="text"
        class="input input-xs input-bordered w-full bg-base-100 text-xs select-text"
        placeholder={tr("读音 / 假名（可选，如：とうてつ）", "Reading / Kana (optional)")}
        bind:value={draftReading}
      />
      <textarea
        bind:this={commentInputEl}
        rows={3}
        class="textarea textarea-bordered textarea-sm w-full resize-y bg-base-100 text-xs leading-relaxed select-text"
        placeholder={tr("在这里填写人物关系、妖怪设定或自定义解释...", "Add character info, lore, or custom gloss...")}
        bind:value={draftComment}
      ></textarea>
      <div class="flex justify-end gap-1.5">
        <button type="button" class="btn btn-ghost btn-xs" onclick={cancelComposer}>{tr("取消", "Cancel")}</button>
        <button
          type="button"
          class="btn btn-primary btn-xs"
          disabled={!draftTerm.trim()}
          onclick={saveDraft}
        >
          {tr("保存", "Save")}
        </button>
      </div>
    </div>
  {/if}

  <div class="min-h-0 flex-1 overflow-y-auto px-3 py-2.5">
    {#if notes.length === 0 && !composerOpen}
      <div class="flex flex-col items-center gap-2 py-10 text-center text-base-content/50">
        <BookText class="size-8 stroke-[1.5]" />
        <p class="text-sm font-medium text-base-content/70">{tr("还没有本书注释", "No notes for this book yet")}</p>
        <p class="max-w-52 text-xs leading-relaxed">
          {tr(
            "阅读时鼠标选中人物或妖怪名称，右键选择「添加到本书注释」，即可记录并与本书绑定保存。",
            "Select a name or term while reading, right-click and choose “Add to Book Notes” to save it with this book.",
          )}
        </p>
      </div>
    {:else if filteredNotes.length === 0}
      <div class="py-8 text-center text-xs text-base-content/50">
        {tr("没有找到匹配的注释", "No matching notes")}
      </div>
    {:else}
      <ul class="space-y-2">
        {#each filteredNotes as note (note.id)}
          <li class="group rounded-lg border border-base-content/10 bg-base-200/40 p-2.5 transition-colors hover:border-base-content/20 hover:bg-base-200/70">
            <div class="flex items-start justify-between gap-2">
              <div class="min-w-0 flex-1 select-text">
                <div class="flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5">
                  <span class="break-words text-sm font-semibold text-base-content">{note.term}</span>
                  {#if note.reading}
                    <span class="rounded bg-base-300/70 px-1.5 py-0.5 text-[11px] text-base-content/70">
                      {note.reading}
                    </span>
                  {/if}
                </div>
              </div>
              <div class="flex shrink-0 items-center gap-0.5 opacity-60 transition-opacity group-hover:opacity-100">
                <button
                  type="button"
                  class="btn btn-ghost btn-xs btn-square size-6 min-h-0"
                  title={tr("编辑", "Edit")}
                  onclick={() => openEditComposer(note)}
                >
                  <Pencil class="size-3" />
                </button>
                <button
                  type="button"
                  class="btn btn-ghost btn-xs btn-square size-6 min-h-0 text-error/70 hover:text-error"
                  title={tr("删除", "Delete")}
                  onclick={() => deleteNote(note.id)}
                >
                  <Trash2 class="size-3" />
                </button>
              </div>
            </div>

            {#if note.comment}
              <p class="mt-1.5 whitespace-pre-wrap break-words text-xs leading-relaxed text-base-content/85 select-text">
                {note.comment}
              </p>
            {:else}
              <p class="mt-1 text-[11px] italic text-base-content/40">{tr("暂无解释（点击铅笔补充）", "No note yet (click pencil to edit)")}</p>
            {/if}

            <div class="mt-1.5 text-[10px] text-base-content/40">
              {relativeDate(note.updatedAt / 1000 - 978307200)}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</aside>
