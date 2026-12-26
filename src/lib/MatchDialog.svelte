<script lang="ts">
  import { Channel, invoke } from "@tauri-apps/api/core";
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { isLinux, isWindows } from "./platform";
  import { tr } from "./i18n.svelte";
  import { sasayakiConfig, saveSasayakiConfig } from "./sasayakiConfig.svelte";
  import type { BookInfo, SasayakiMatchData, SasayakiPlayback } from "./types";

  type Progress =
    | { state: "downloading"; fraction: number }
    | { state: "transcribing"; through: number; duration: number; remaining: number | null }
    | { state: "rechecking"; done: number; total: number; remaining: number | null }
    | { state: "aligning" };
  type Transcript = { through: number; duration: number; model?: string };

  let { onMatched }: { onMatched: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let bookId = $state("");
  let transcriberStatus = $state("");
  let useAudio = $state(false);
  let subtitleFile = $state<string | null>(null);
  let audioFile = $state<string | null>(null);
  let isMatching = $state(false);
  let progress = $state<Progress | null>(null);
  let characterCount = $state(0);
  let matchData = $state<SasayakiMatchData | null>(null);
  let transcript = $state<Transcript | null>(null);
  let matchError = $state("");

  const canTranscribe = $derived(transcriberStatus === "available");
  const file = $derived(useAudio ? audioFile : subtitleFile);
  const MODELS = $derived([
    {
      id: "parakeet" as const,
      label: "parakeet",
      description: tr(
        "NVIDIA parakeet-tdt_ctc-0.6b-ja（首次下载约 630 MB）。识别更全、汉字写法更贴合原书，对齐覆盖率更高。",
        "NVIDIA parakeet-tdt_ctc-0.6b-ja (~630 MB download). Better recall and kanji matching against book text.",
      ),
    },
    {
      id: "reazonspeech" as const,
      label: "ReazonSpeech",
      description: tr(
        "ReazonSpeech k2 v2（首次下载约 160 MB，Hoshi Android 同款）。体积更小、速度约快一倍，但部分专有名词或汉字可能转为假名。",
        "ReazonSpeech k2 v2 (~160 MB download, same as Hoshi Android). Smaller and ~2x faster, though some names/kanji may be output in kana.",
      ),
    },
  ]);
  const model = $derived(MODELS.find((entry) => entry.id === sasayakiConfig.sasayakiTranscriptionModel) ?? MODELS[0]);
  const transcriptModel = $derived(
    isLinux && transcript ? (MODELS.find((entry) => entry.id === (transcript?.model ?? "reazonspeech")) ?? null) : null,
  );
  const otherModel = $derived(transcriptModel !== null && transcriptModel.id !== model.id);
  function setModel(id: "parakeet" | "reazonspeech") {
    sasayakiConfig.sasayakiTranscriptionModel = id;
    saveSasayakiConfig();
  }
  const resumable = $derived(
    useAudio &&
      !otherModel &&
      transcript !== null &&
      transcript.through > 0 &&
      !(transcript.duration > 0 && transcript.through + 1.5 >= transcript.duration),
  );

  export async function show(id: string) {
    bookId = id;
    if (!isMatching) {
      useAudio = false;
      subtitleFile = null;
      matchError = "";
    }
    transcriberStatus = await invoke<string>("sasayaki_transcriber_status");
    if (canTranscribe) {
      const playback = await invoke<SasayakiPlayback | null>("sasayaki_load_playback", { id });
      audioFile = playback?.audioPath ?? null;
    }
    await reload();
    dialog?.showModal();
  }

  async function reload() {
    [matchData, transcript, characterCount] = await Promise.all([
      invoke<SasayakiMatchData | null>("sasayaki_load_match", { id: bookId }),
      canTranscribe ? invoke<Transcript | null>("sasayaki_load_transcript", { id: bookId }) : null,
      invoke<BookInfo>("load_book_info", { id: bookId }).then((info) => info.characterCount),
    ]);
  }

  async function pickFile() {
    const extensions = useAudio ? ["mp3", "m4b", "m4a", "mp4"] : ["srt", "txt"];
    const result = await open({ filters: [{ name: useAudio ? tr("音频", "Audio") : tr("字幕", "Subtitles"), extensions }] });
    if (!result) return;
    if (useAudio) audioFile = result;
    else subtitleFile = result;
  }

  async function start() {
    isMatching = true;
    matchError = "";
    const onProgress = new Channel<Progress>((message) => (progress = message));
    try {
      if (useAudio)
        await invoke("sasayaki_transcribe", {
          id: bookId,
          path: file,
          performance: sasayakiConfig.sasayakiTranscriptionPerformance,
          model: isLinux ? model.id : null,
          onProgress,
        });
      else await invoke("sasayaki_match", { id: bookId, path: file });
      onMatched();
    } catch (e) {
      matchError = String(e);
    } finally {
      isMatching = false;
      progress = null;
    }
    await reload();
  }

  function pause() {
    if (isMatching && useAudio) invoke("sasayaki_pause_transcription");
  }

  async function clearTranscript() {
    if (
      !(await ask(tr("仅清除转录数据，保留对齐匹配结果。", "This removes the transcript while keeping the match."), {
        title: tr("确定清除转录？", "Clear Transcript?"),
        kind: "warning",
        okLabel: tr("清除", "Clear"),
        cancelLabel: tr("取消", "Cancel"),
      }))
    )
      return;
    await invoke("sasayaki_clear_transcript", { id: bookId });
    transcript = null;
    matchError = "";
  }

  function progressLabel(progress: Progress | null): string {
    switch (progress?.state) {
      case "downloading":
        return tr(`正在下载模型… ${Math.floor(progress.fraction * 100)}%`, `Downloading model… ${Math.floor(progress.fraction * 100)}%`);
      case "transcribing":
        return tr(`正在转录 ${timeString(progress.through)} / ${timeString(progress.duration)}`, `Transcribing ${timeString(progress.through)} / ${timeString(progress.duration)}`);
      case "rechecking":
        return tr(`正在复核空缺 ${progress.done} / ${progress.total}`, `Rechecking gaps ${progress.done} / ${progress.total}`);
      case "aligning":
        return tr("正在对齐…", "Aligning…");
      default:
        return tr("正在匹配…", "Matching…");
    }
  }

  function timeString(seconds: number): string {
    const total = Math.round(seconds);
    const minutes = String(Math.floor((total % 3600) / 60)).padStart(2, "0");
    return `${Math.floor(total / 3600)}:${minutes}:${String(total % 60).padStart(2, "0")}`;
  }

  function coverage(data: SasayakiMatchData): string {
    const matched = data.matches.reduce((sum, match) => sum + match.length, 0);
    return `${matched}/${characterCount} (${((matched / characterCount) * 100).toFixed(1)}%)`;
  }

  function fileName(path: string): string {
    return path.split(/[\\/]/).pop() ?? path;
  }
</script>

<dialog class="modal" bind:this={dialog} onclose={pause}>
  <div class="modal-box">
    <h3 class="mb-4 text-base font-semibold">{tr("音频对齐匹配", "Match Audio")}</h3>
    <div class="flex flex-col gap-4">
      <div class="join w-full">
        <button
          class="btn join-item btn-sm flex-1 {useAudio ? '' : 'btn-active'}"
          disabled={isMatching}
          onclick={() => (useAudio = false)}
        >
          {tr("字幕", "Subtitles")}
        </button>
        <button
          class="btn join-item btn-sm flex-1 {useAudio ? 'btn-active' : ''}"
          disabled={!canTranscribe || isMatching}
          onclick={() => (useAudio = true)}
        >
          {tr("语音转录", "Transcribe")}
        </button>
      </div>

      {#if transcriberStatus === "unsupportedCpu"}
        <span class="text-sm text-base-content/60">{tr("语音转录需要支持 AVX2 和 FMA 指令集的 CPU。", "Transcription requires a CPU with AVX2 and FMA support.")}</span>
      {/if}

      {#if isWindows && useAudio}
        <div class="flex items-center justify-between gap-3">
          <span class="text-sm">{tr("性能模式", "Performance")}</span>
          <div class="join">
            {#each [tr("低", "Low"), tr("均衡", "Balanced"), tr("最高", "Maximum")] as label, index (index)}
              <button
                class="btn join-item btn-sm {sasayakiConfig.sasayakiTranscriptionPerformance === index ? 'btn-active' : ''}"
                disabled={isMatching}
                onclick={() => {
                  sasayakiConfig.sasayakiTranscriptionPerformance = index;
                  saveSasayakiConfig();
                }}
              >
                {label}
              </button>
            {/each}
          </div>
        </div>
      {/if}

      {#if isLinux && useAudio}
        <div class="flex flex-col gap-1.5">
          <div class="flex items-center justify-between gap-3">
            <span class="text-sm">{tr("识别模型", "Model")}</span>
            <div class="join">
              {#each MODELS as entry (entry.id)}
                <button
                  class="btn join-item btn-sm {model.id === entry.id ? 'btn-active' : ''}"
                  disabled={isMatching}
                  onclick={() => setModel(entry.id)}
                >
                  {entry.label}
                </button>
              {/each}
            </div>
          </div>
          <span class="text-xs text-base-content/60">{model.description}</span>
          {#if otherModel && transcriptModel}
            <span class="text-xs text-warning">
              {tr(
                `已保存的转录来自 ${transcriptModel.label}，继续匹配将使用 ${model.label} 重新转录。`,
                `The saved transcript was made with ${transcriptModel.label}. Match will transcribe again with ${model.label}.`,
              )}
            </span>
          {/if}
        </div>
      {/if}

      <div class="flex items-center justify-between gap-3">
        <span class="min-w-0 truncate text-sm">{file ? fileName(file) : tr("未选择文件", "No file selected")}</span>
        <button class="btn btn-outline btn-sm" onclick={pickFile} disabled={isMatching}>{tr("选择文件", "Select File")}</button>
      </div>

      {#if isMatching}
        <div class="flex items-center gap-3">
          <span class="loading loading-spinner loading-sm"></span>
          <div class="flex flex-col">
            <span class="text-sm tabular-nums">{progressLabel(progress)}</span>
            {#if (progress?.state === "transcribing" || progress?.state === "rechecking") && progress.remaining !== null}
              <span class="text-xs text-base-content/60">
                {progress.remaining < 60
                  ? tr("剩余不到 1 分钟", "Less than a minute left")
                  : tr(`预计剩余 ${Math.ceil(progress.remaining / 60)} 分钟`, `About ${Math.ceil(progress.remaining / 60)} min left`)}
              </span>
            {/if}
          </div>
        </div>
        {#if useAudio}
          <button class="btn btn-sm" onclick={pause}>{tr("暂停", "Pause")}</button>
        {/if}
      {:else}
        <button class="btn btn-neutral btn-sm" onclick={start} disabled={!file}>
          {resumable ? tr("继续", "Resume") : tr("开始匹配", "Match")}
        </button>
      {/if}

      {#if matchError}
        <span class="select-text text-sm text-error">{matchError}</span>
      {/if}

      {#if matchData || transcript}
        <div class="flex flex-col gap-2 border-t border-base-300 pt-3">
          <span class="text-xs text-base-content/60">{tr("当前匹配", "Current Match")}</span>
          {#if matchData && characterCount > 0}
            <div class="flex items-center justify-between gap-2 text-sm">
              <span>{tr("覆盖率", "Coverage")}</span>
              <span class="font-semibold tabular-nums">{coverage(matchData)}</span>
            </div>
          {/if}
          {#if transcript && transcript.duration > 0}
            <div class="flex items-center justify-between gap-2 text-sm">
              <span>{tr("已转录", "Transcribed")}</span>
              <span class="font-semibold tabular-nums">
                {timeString(transcript.through)} / {timeString(transcript.duration)}
              </span>
            </div>
          {/if}
          {#if transcript}
            <button class="btn btn-ghost btn-sm text-error" onclick={clearTranscript} disabled={isMatching}>
              {tr("清除转录数据", "Clear Transcript")}
            </button>
          {/if}
        </div>
      {/if}
    </div>
    <div class="modal-action">
      <form method="dialog">
        <button class="btn btn-sm">{tr("完成", "Done")}</button>
      </form>
    </div>
  </div>
  <form method="dialog" class="modal-backdrop">
    <button>close</button>
  </form>
</dialog>
