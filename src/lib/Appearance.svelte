<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { Plus, Trash2 } from "@lucide/svelte";
  import { READING_THEME_PRESETS, defaultFonts, readerConfig, saveReaderConfig } from "./readerConfig.svelte";
  import type { BookmarkStyle, ProgressCount } from "./readerConfig.svelte";
  import { bookmarkImage, clearBookmarkImage, importBookmarkImage, loadBookmarkImage } from "./bookmarkImage.svelte";
  import SettingGroup from "./SettingGroup.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import SettingRow from "./SettingRow.svelte";
  import SettingToggle from "./SettingToggle.svelte";
  import SettingStepper from "./SettingStepper.svelte";
  import SettingSlider from "./SettingSlider.svelte";
  import { languageConfig, setLanguage, tr } from "./i18n.svelte";
  import type { FontInfo } from "./types";

  let { compact = false, fonts = $bindable([]), onRestyle, onReload, onPopupResize }: {
    compact?: boolean;
    fonts?: FontInfo[];
    onRestyle?: () => void;
    onReload?: () => void;
    onPopupResize?: () => void;
  } = $props();

  const screenWidth = screen.width;
  const screenHeight = screen.height;
  const minWidth = 200 + ((screenWidth - 200) % 50);
  const minHeight = 200 + ((screenHeight - 200) % 50);

  let tab = $state<"Layout" | "Display" | "Popup">("Layout");
  const progressCounts = $derived<ProgressCount[]>(
    readerConfig.continuousMode ? ["Off", "Characters"] : ["Off", "Characters", "Pages"],
  );
  const themeLabels = $derived({ System: tr("跟随系统", "System"), Light: tr("浅色", "Light"), Dark: tr("深色", "Dark"), Sepia: tr("护眼", "Sepia"), Custom: tr("自定义", "Custom") } as const);
  const uiThemeLabels = $derived({ System: tr("跟随系统", "System"), Light: tr("浅色", "Light"), Dark: tr("深色", "Dark") } as const);
  const furiganaLabels = $derived({ Off: tr("显示", "Off"), Dimmed: tr("淡化", "Dimmed"), Toggle: tr("点击显示", "Toggle"), Hidden: tr("隐藏", "Hidden") } as const);
  const progressCountLabels = $derived({ Off: tr("关闭", "Off"), Characters: tr("字数", "Characters"), Pages: tr("页数", "Pages") } as const);
  const bookmarkStyles: BookmarkStyle[] = ["Floating", "Classic"];
  const bookmarkStyleLabels = $derived({ Floating: tr("浮层挂签", "Floating"), Classic: tr("经典图标", "Classic") } as const);
  const bookmarkAccents = ["#9E7BB5", "#B8443A", "#C1912E", "#4E8C88", "#6B7280"];
  let bookmarkError = $state("");
  loadBookmarkImage();

  async function pickBookmarkImage() {
    bookmarkError = "";
    const selected = await open({
      multiple: false,
      filters: [{ name: tr("图片", "Images"), extensions: ["png", "gif", "webp", "jpg", "jpeg", "svg"] }],
    });
    if (typeof selected !== "string") return;
    try {
      await importBookmarkImage(selected);
    } catch (error) {
      bookmarkError = String(error);
    }
  }
  const tabLabels = $derived({ Layout: tr("排版", "Layout"), Display: tr("显示", "Display"), Popup: tr("弹窗", "Popup") } as const);
  const languageLabels = [
    ["system", () => tr("跟随系统", "System")],
    ["zh", () => "简体中文"],
    ["en", () => "English"],
  ] as const;

  function save(update?: () => void) {
    saveReaderConfig();
    update?.();
  }

  function restyleLive() {
    save(readerConfig.continuousMode ? undefined : onRestyle);
  }

  function restyleReleased() {
    if (readerConfig.continuousMode) onRestyle?.();
  }

  async function refreshFonts() {
    fonts = await invoke("list_fonts");
  }

  refreshFonts();

  const fontWeights = $derived(invoke<Record<string, string>>("font_weights", {
    name: readerConfig.selectedFont,
    fileName: readerConfig.selectedFontFile,
  }));

  function regularWeight(weights: number[]) {
    return weights.find((weight) => weight >= 400 && weight <= 500)
      ?? weights.findLast((weight) => weight < 400)
      ?? weights[0];
  }

  function pickFont(name: string) {
    if (readerConfig.selectedFont === name) return;
    readerConfig.selectedFont = name;
    readerConfig.selectedFontFile = fonts.find((font) => font.name === name)?.fileName ?? "";
    save(onReload);
  }

  async function importFont() {
    const path = await open({
      filters: [{ name: tr("字体", "Fonts"), extensions: ["ttf", "otf", "ttc", "woff", "woff2"] }],
    });
    if (!path) return;
    await invoke("import_fonts", { paths: [path] });
    await refreshFonts();
  }

  async function deleteSelectedFont() {
    if (!(await ask(tr(`确定删除字体“${readerConfig.selectedFont}”吗？`, `Delete font “${readerConfig.selectedFont}”?`), { kind: "warning", okLabel: tr("删除", "Delete"), cancelLabel: tr("取消", "Cancel") }))) return;
    await invoke("delete_font", { fileName: readerConfig.selectedFontFile });
    readerConfig.selectedFont = defaultFonts[0];
    readerConfig.selectedFontFile = "";
    saveReaderConfig();
    await refreshFonts();
  }

  const customTheme = $derived(readerConfig.customThemes[readerConfig.customTheme]);
  let themeDialog = $state<HTMLDialogElement>();
  let themeName = $state("");

  function openThemeDialog() {
    themeName = tr(`主题 ${readerConfig.customThemes.length + 1}`, `Theme ${readerConfig.customThemes.length + 1}`);
    themeDialog?.showModal();
  }

  function createTheme() {
    readerConfig.customThemes.push({ ...customTheme, name: themeName.trim() });
    readerConfig.customTheme = readerConfig.customThemes.length - 1;
    saveReaderConfig();
  }

  function deleteCustomTheme() {
    readerConfig.customThemes.splice(readerConfig.customTheme, 1);
    readerConfig.customTheme = Math.min(readerConfig.customTheme, readerConfig.customThemes.length - 1);
    saveReaderConfig();
  }
</script>

{#snippet languagePicker()}
  <SettingRow label={tr("语言 / Language", "Language / 语言")} {compact}>
    <div class="join">
      {#each languageLabels as [code, label] (code)}
        <button
          class="btn join-item btn-sm {languageConfig.language === code ? 'btn-active' : ''}"
          onclick={() => setLanguage(code)}
        >
          {label()}
        </button>
      {/each}
    </div>
  </SettingRow>
{/snippet}

{#snippet themePicker()}
  <div class="flex w-full flex-col gap-2">
    <div class={compact ? "grid w-full grid-cols-5 gap-1" : "join w-full"}>
      {#each ["System", "Light", "Dark", "Sepia", "Custom"] as const as theme (theme)}
        <button
          class="btn btn-sm {compact ? 'px-0.5 text-xs' : 'join-item flex-1 px-0'} {readerConfig.theme === theme ? 'btn-active' : ''}"
          onclick={() => {
            readerConfig.theme = theme;
            saveReaderConfig();
          }}
        >
          {themeLabels[theme]}
        </button>
      {/each}
    </div>
    <div class="grid {compact ? 'grid-cols-2' : 'grid-cols-2 sm:grid-cols-4'} gap-1.5">
      {#each READING_THEME_PRESETS as preset (preset.id)}
        <button
          class="flex items-center gap-2 rounded-box border px-2 py-1.5 text-left text-xs transition-colors {readerConfig.theme === preset.id
            ? 'border-primary bg-primary/10 font-medium'
            : 'border-base-300 hover:bg-base-200'}"
          onclick={() => {
            readerConfig.theme = preset.id;
            saveReaderConfig();
          }}
        >
          <span
            class="flex size-5 shrink-0 items-center justify-center rounded-full border border-black/15 text-[10px] font-semibold"
            style="background-color: {preset.backgroundColor}; color: {preset.textColor}"
          >あ</span>
          <span class="truncate">{tr(preset.zh, preset.en)}</span>
        </button>
      {/each}
    </div>
  </div>
{/snippet}

{#snippet themeOptions()}
  {#if readerConfig.theme === "System"}
    <SettingToggle
      label={tr("浅色模式使用护眼色调", "Use Sepia in Light Mode")}
      {compact}
      bind:checked={readerConfig.systemLightSepia}
      onchange={saveReaderConfig}
    />
  {/if}
  {#if readerConfig.theme === "Sepia"}
    <SettingToggle
      label={tr("系统深色模式下反色", "Invert in Dark Mode")}
      {compact}
      bind:checked={readerConfig.sepiaInvertInDark}
      onchange={saveReaderConfig}
    />
  {/if}
  {#if readerConfig.theme === "Custom"}
    <SettingRow label={tr("主题", "Theme")} {compact}>
      <div class="flex items-center gap-2">
        <select
          class="select select-sm w-36"
          value={readerConfig.customTheme}
          onchange={(e) => {
            readerConfig.customTheme = Number(e.currentTarget.value);
            saveReaderConfig();
          }}
        >
          {#each readerConfig.customThemes as theme, index (index)}
            <option value={index}>{theme.name}</option>
          {/each}
        </select>
        <button class="btn btn-sm btn-square" onclick={openThemeDialog}>
          <Plus class="size-4" />
        </button>
        <button
          class="btn btn-ghost btn-sm btn-square text-base-content/60 hover:text-error"
          disabled={readerConfig.customThemes.length === 1}
          onclick={deleteCustomTheme}
        >
          <Trash2 class="size-4" />
        </button>
      </div>
    </SettingRow>
    <SettingRow label={tr("界面风格", "UI Theme")} {compact}>
      <div class="join">
        {#each ["System", "Light", "Dark"] as const as theme (theme)}
          <button
            class="btn join-item btn-sm {customTheme.uiTheme === theme ? 'btn-active' : ''}"
            onclick={() => {
              customTheme.uiTheme = theme;
              saveReaderConfig();
            }}
          >
            {uiThemeLabels[theme]}
          </button>
        {/each}
      </div>
    </SettingRow>
    {#each [[tr("背景色", "Background"), "backgroundColor"], [tr("文字色", "Text"), "textColor"], [tr("信息色", "Info"), "infoColor"]] as const as [label, key] (key)}
      <SettingRow {label} {compact}>
        <input
          type="color"
          class="size-5 cursor-pointer appearance-none rounded-full bg-transparent p-0 ring-1 ring-base-content/30 ring-offset-2 ring-offset-base-100 [&::-webkit-color-swatch-wrapper]:p-0 [&::-webkit-color-swatch]:rounded-full [&::-webkit-color-swatch]:border-0"
          value={customTheme[key]}
          oninput={(e) => {
            customTheme[key] = e.currentTarget.value;
            saveReaderConfig();
          }}
        />
      </SettingRow>
    {/each}
  {/if}
{/snippet}

{#snippet text()}
  <SettingRow label={compact ? tr("排版方向", "Direction") : tr("文字方向", "Text Direction")} {compact}>
    <div class="join">
      {#each [[tr("竖排", "Vertical"), true], [tr("横排", "Horizontal"), false]] as const as [label, vertical] (vertical)}
        <button
          class="btn join-item btn-sm {readerConfig.verticalWriting === vertical ? 'btn-active' : ''}"
          onclick={() => {
            if (readerConfig.verticalWriting === vertical) return;
            readerConfig.verticalWriting = vertical;
            save(onReload);
          }}
        >
          {label}
        </button>
      {/each}
    </div>
  </SettingRow>
  <SettingRow label={tr("字体", "Font")} {compact}>
    <div class="flex min-w-0 flex-1 items-center justify-end gap-2">
      {#if !compact && readerConfig.selectedFontFile}
        <button class="btn btn-ghost btn-sm btn-square text-base-content/60 hover:text-error" onclick={deleteSelectedFont}>
          <Trash2 class="size-4" />
        </button>
      {/if}
      <div class="relative min-w-0 {compact ? 'w-48' : 'w-56'}">
        <select
          class="select select-sm w-full text-transparent [&>option]:text-base-content"
          value={readerConfig.selectedFont}
          onchange={(e) => pickFont(e.currentTarget.value)}
        >
          {#each defaultFonts as font (font)}
            <option value={font}>{font}</option>
          {/each}
          {#each fonts as font (font.fileName)}
            <option value={font.name}>{font.name}</option>
          {/each}
        </select>
        <span class="pointer-events-none absolute inset-y-0 right-3 left-3 truncate text-xs leading-8">{readerConfig.selectedFont}</span>
      </div>
      <button class="btn btn-sm btn-square shrink-0" onclick={importFont}>
        <Plus class="size-4" />
      </button>
    </div>
  </SettingRow>
  {#await fontWeights then faces}
    {@const weights = Object.keys(faces).map(Number)}
    {#if weights.length > 1}
      <SettingRow label={tr("字重", "Weight")} {compact}>
        <select
          class="select select-sm w-36"
          value={readerConfig.fontWeights[readerConfig.selectedFont] ?? regularWeight(weights)}
          onchange={(e) => {
            readerConfig.fontWeights[readerConfig.selectedFont] = Number(e.currentTarget.value);
            save(onReload);
          }}
        >
          {#each weights as weight (weight)}
            <option value={weight}>{faces[weight]}</option>
          {/each}
        </select>
      </SettingRow>
    {/if}
  {/await}
  <SettingStepper
    label={tr("字号", "Font Size")}
    {compact}
    bind:value={readerConfig.fontSize}
    min={16}
    max={40}
    onchange={() => save(onRestyle)}
  />
  <SettingRow label={tr("振假名显示", "Furigana")} {compact}>
    <select
      class="select select-sm w-36"
      bind:value={readerConfig.furiganaMode}
      onchange={() => save(onReload)}
    >
      {#each ["Off", "Dimmed", "Toggle", "Hidden"] as const as mode (mode)}
        <option value={mode}>{furiganaLabels[mode]}</option>
      {/each}
    </select>
  </SettingRow>
{/snippet}

{#snippet paragraph()}
  <SettingToggle
    label={tr("段落模式", "Paragraph Mode")}
    {compact}
    bind:checked={readerConfig.paragraphMode}
    onchange={() => save(onReload)}
  />
  {#if readerConfig.paragraphMode}
    <SettingSlider
      label={tr("每页最多句数", "Max Sentences per Page")}
      {compact}
      bind:value={readerConfig.maxSentencesPerPage}
      display={readerConfig.maxSentencesPerPage === 0 ? tr("关闭", "Off") : `${readerConfig.maxSentencesPerPage}`}
      min={0}
      max={5}
      step={1}
      onchange={() => save(onReload)}
    />
    {#if readerConfig.maxSentencesPerPage > 0}
      <SettingToggle
        label={tr("拆分对话", "Split Dialogue")}
        {compact}
        bind:checked={readerConfig.splitDialogue}
        onchange={() => save(onReload)}
      />
    {/if}
    <SettingToggle
      label={tr("文字居中", "Center Text")}
      {compact}
      bind:checked={readerConfig.paragraphCenterText}
      onchange={() => save(onRestyle)}
    />
    <SettingToggle
      label={tr("文字动画", "Text Animation")}
      {compact}
      bind:checked={readerConfig.textAnimation}
      onchange={saveReaderConfig}
    />
    {#if readerConfig.textAnimation}
      <SettingSlider
        label={tr("显示速度", "Speed")}
        {compact}
        bind:value={readerConfig.textSpeed}
        display={tr(`${readerConfig.textSpeed}/秒`, `${readerConfig.textSpeed}/s`)}
        min={25}
        max={100}
        step={5}
        onchange={saveReaderConfig}
      />
    {/if}
    <SettingToggle
      label={tr("点击推进", "Click to Advance")}
      {compact}
      bind:checked={readerConfig.clickToAdvance}
      onchange={saveReaderConfig}
    />
    <SettingToggle
      label={tr("隐藏书签提示", "Hide Bookmark Indicator")}
      {compact}
      bind:checked={readerConfig.paragraphHideBookmark}
      onchange={saveReaderConfig}
    />
  {/if}
{/snippet}

{#snippet spread()}
  <SettingToggle
    label={tr("双页跨页", "Spread Layout")}
    {compact}
    bind:checked={readerConfig.spreadLayout}
    onchange={saveReaderConfig}
  />
  {#if readerConfig.spreadLayout}
    <SettingToggle
      label={tr("顶部显示进度", "Top Progress")}
      {compact}
      bind:checked={readerConfig.spreadTopProgress}
      onchange={saveReaderConfig}
    />
    {#if readerConfig.spreadTopProgress}
      <SettingToggle
        label={tr("显示章节标题", "Chapter Title")}
        {compact}
        bind:checked={readerConfig.spreadChapterTitle}
        onchange={saveReaderConfig}
      />
    {/if}
  {/if}
{/snippet}

{#snippet continuous()}
  <SettingRow label={tr("翻页模式", "Reading Mode")} {compact}>
    <div class="join">
      {#each [[tr("分页", "Paginated"), false], [tr("连续滚动", "Continuous"), true]] as const as [label, value] (value)}
        <button
          class="btn join-item btn-sm {readerConfig.continuousMode === value ? 'btn-active' : ''}"
          onclick={() => {
            if (readerConfig.continuousMode === value) return;
            readerConfig.continuousMode = value;
            if (value) readerConfig.paragraphMode = false;
            save(onReload);
          }}
        >
          {label}
        </button>
      {/each}
    </div>
  </SettingRow>
{/snippet}

{#snippet layoutSize()}
  <SettingStepper
    label={tr("水平边距", "Horizontal Padding")}
    {compact}
    bind:value={readerConfig.horizontalPadding}
    suffix="%"
    min={0}
    max={50}
    onchange={() => save(onRestyle)}
  />
  <SettingStepper
    label={tr("垂直边距", "Vertical Padding")}
    {compact}
    bind:value={readerConfig.verticalPadding}
    suffix="%"
    min={0}
    max={50}
    onchange={() => save(onRestyle)}
  />
  <SettingSlider
    label={tr("最大宽度", "Max Width")}
    {compact}
    value={readerConfig.maxWidth || screenWidth}
    display={`${readerConfig.maxWidth || screenWidth}px`}
    min={minWidth}
    max={screenWidth}
    step={50}
    onchange={(value) => {
      readerConfig.maxWidth = value >= screenWidth ? 0 : value;
      restyleLive();
    }}
    onrelease={restyleReleased}
  />
  <SettingSlider
    label={tr("最大高度", "Max Height")}
    {compact}
    value={readerConfig.maxHeight || screenHeight}
    display={`${readerConfig.maxHeight || screenHeight}px`}
    min={minHeight}
    max={screenHeight}
    step={50}
    onchange={(value) => {
      readerConfig.maxHeight = value >= screenHeight ? 0 : value;
      restyleLive();
    }}
    onrelease={restyleReleased}
  />
{/snippet}

{#snippet layoutToggles()}
  {#if !readerConfig.continuousMode}
    <SettingToggle
      label={tr("避免段内分页", "Avoid Page Breaks")}
      {compact}
      bind:checked={readerConfig.avoidPageBreak}
      onchange={() => save(onRestyle)}
    />
  {/if}
  <SettingToggle
    label={tr("两端对齐", "Justify Text")}
    {compact}
    bind:checked={readerConfig.justifyText}
    onchange={() => save(onRestyle)}
  />
  <SettingToggle
    label={tr("模糊插图", "Blur Images")}
    {compact}
    bind:checked={readerConfig.blurImages}
    onchange={() => save(onReload)}
  />
  <SettingToggle
    label={tr("高级排版", "Advanced Layout")}
    {compact}
    bind:checked={readerConfig.layoutAdvanced}
    onchange={() => save(onRestyle)}
  />
{/snippet}

{#snippet layoutAdvanced()}
  <SettingSlider
    label={tr("行高", "Line Height")}
    {compact}
    bind:value={readerConfig.lineHeight}
    display={readerConfig.lineHeight.toFixed(2)}
    min={1}
    max={2.5}
    step={0.05}
    onchange={restyleLive}
    onrelease={restyleReleased}
  />
  <SettingSlider
    label={tr("字间距", "Character Spacing")}
    {compact}
    bind:value={readerConfig.characterSpacing}
    display={`${readerConfig.characterSpacing}%`}
    min={-10}
    max={10}
    step={1}
    onchange={restyleLive}
    onrelease={restyleReleased}
  />
  <SettingSlider
    label={tr("段间距", "Paragraph Spacing")}
    {compact}
    bind:value={readerConfig.paragraphSpacing}
    display={`${readerConfig.paragraphSpacing.toFixed(1)}em`}
    min={0}
    max={3}
    step={0.1}
    onchange={restyleLive}
    onrelease={restyleReleased}
  />
{/snippet}

{#snippet progress()}
  <SettingToggle
    label={tr("显示阅读进度", "Show Progress")}
    {compact}
    bind:checked={readerConfig.showProgress}
    onchange={saveReaderConfig}
  />
  <SettingToggle
    label={tr("显示章节进度", "Show Chapter Progress")}
    {compact}
    bind:checked={readerConfig.showChapterProgress}
    onchange={saveReaderConfig}
  />
  {#if readerConfig.showProgress || readerConfig.showChapterProgress || (readerConfig.spreadLayout && readerConfig.spreadTopProgress)}
    <SettingRow label={tr("计数方式", "Progress Count")} {compact}>
      <div class="join">
        {#each progressCounts as count (count)}
          <button
            class="btn join-item btn-sm {readerConfig.progressCount === count ? 'btn-active' : ''}"
            onclick={() => {
              readerConfig.progressCount = count;
              saveReaderConfig();
            }}
          >
            {progressCountLabels[count]}
          </button>
        {/each}
      </div>
    </SettingRow>
  {/if}
  {#if readerConfig.showProgress || readerConfig.showChapterProgress}
    <SettingToggle
      label={tr("显示百分比", "Show Percentage")}
      {compact}
      bind:checked={readerConfig.showPercentage}
      onchange={saveReaderConfig}
    />
  {/if}
{/snippet}

{#snippet fullscreen()}
  <SettingToggle
    label={tr("打开阅读器时全屏", "Open in Fullscreen")}
    {compact}
    bind:checked={readerConfig.openInFullscreen}
    onchange={saveReaderConfig}
  />
{/snippet}

{#snippet display()}
  <SettingToggle
    label={tr("显示统计开关", "Show Statistics Toggle")}
    {compact}
    bind:checked={readerConfig.showStatisticsToggle}
    onchange={saveReaderConfig}
  />
  <SettingToggle
    label={tr("显示阅读速度", "Show Reading Speed")}
    {compact}
    bind:checked={readerConfig.showReadingSpeed}
    onchange={saveReaderConfig}
  />
  <SettingToggle
    label={tr("显示阅读时长", "Show Reading Time")}
    {compact}
    bind:checked={readerConfig.showReadingTime}
    onchange={saveReaderConfig}
  />
{/snippet}

{#snippet bookmark()}
  <SettingRow label={tr("书签样式", "Bookmark Style")} {compact}>
    <div class="join">
      {#each bookmarkStyles as style (style)}
        <button
          class="btn join-item btn-sm {readerConfig.bookmarkStyle === style ? 'btn-active' : ''}"
          onclick={() => {
            readerConfig.bookmarkStyle = style;
            saveReaderConfig();
          }}
        >
          {bookmarkStyleLabels[style]}
        </button>
      {/each}
    </div>
  </SettingRow>
  {#if readerConfig.bookmarkStyle === "Floating"}
    <SettingToggle
      label={tr("翻页后自动隐藏", "Auto-hide on Page Turn")}
      {compact}
      bind:checked={readerConfig.bookmarkAutoHide}
      onchange={saveReaderConfig}
    />
    <SettingRow label={tr("指示线颜色", "Accent Color")} {compact}>
      <div class="flex items-center gap-1.5">
        {#each bookmarkAccents as color (color)}
          <button
            type="button"
            class="h-5 w-5 rounded-full border transition-transform hover:scale-110 {readerConfig.bookmarkAccent.toLowerCase() === color.toLowerCase() ? 'ring-2 ring-base-content/60 ring-offset-1 ring-offset-base-100' : 'border-base-content/20'}"
            style="background: {color};"
            aria-label={color}
            onclick={() => {
              readerConfig.bookmarkAccent = color;
              saveReaderConfig();
            }}
          ></button>
        {/each}
        <input
          type="color"
          class="h-6 w-6 cursor-pointer rounded border-0 bg-transparent p-0"
          bind:value={readerConfig.bookmarkAccent}
          oninput={saveReaderConfig}
        />
      </div>
    </SettingRow>
    <SettingSlider
      label={tr("挂签大小", "Marker Size")}
      {compact}
      min={36}
      max={80}
      step={2}
      display="{readerConfig.bookmarkSize}px"
      bind:value={readerConfig.bookmarkSize}
      onchange={saveReaderConfig}
    />
    <SettingRow label={tr("自定义像素图", "Custom Image")} {compact}>
      <div class="flex items-center gap-2">
        {#if bookmarkImage.src}
          <img
            src={bookmarkImage.src}
            alt=""
            class="h-7 w-7 rounded border border-base-300 object-contain"
            style="image-rendering: pixelated;"
          />
        {/if}
        <button type="button" class="btn btn-outline btn-xs" onclick={pickBookmarkImage}>
          {bookmarkImage.src ? tr("更换", "Replace") : tr("导入 PNG/GIF", "Import PNG/GIF")}
        </button>
        {#if bookmarkImage.src}
          <button type="button" class="btn btn-ghost btn-xs text-error" onclick={() => clearBookmarkImage()}>
            {tr("清除", "Clear")}
          </button>
        {/if}
      </div>
    </SettingRow>
    {#if bookmarkError}
      <span class="text-xs text-error">{bookmarkError}</span>
    {/if}
  {/if}
{/snippet}

{#snippet popupSliders()}
  <SettingSlider
    label={tr("宽度", "Width")}
    {compact}
    bind:value={readerConfig.popupWidth}
    min={100}
    max={1000}
    step={10}
    onchange={() => save(onPopupResize)}
  />
  <SettingSlider
    label={tr("高度", "Height")}
    {compact}
    bind:value={readerConfig.popupHeight}
    min={100}
    max={1000}
    step={10}
    onchange={() => save(onPopupResize)}
  />
  <SettingSlider
    label={tr("缩放", "Scale")}
    {compact}
    bind:value={readerConfig.popupScale}
    display={readerConfig.popupScale.toFixed(2)}
    min={0.8}
    max={1.5}
    step={0.05}
    onchange={saveReaderConfig}
  />
{/snippet}

{#snippet popupToggles()}
  <SettingToggle
    label={tr("显示顶部操作栏", "Show Action Bar")}
    {compact}
    bind:checked={readerConfig.popupActionBar}
    onchange={saveReaderConfig}
  />
  <SettingToggle
    label={tr("禁用半透明背景", "Disable Transparency")}
    {compact}
    bind:checked={readerConfig.popupDisableTransparency}
    onchange={saveReaderConfig}
  />
{/snippet}

{#if compact}
  {@render themePicker()}
  {#if readerConfig.theme !== "Light" && readerConfig.theme !== "Dark"}
    <SettingGroup>{@render themeOptions()}</SettingGroup>
  {/if}
  <SettingGroup>{@render text()}</SettingGroup>
  <div class="join mt-1 w-full">
    {#each ["Layout", "Display", "Popup"] as const as name (name)}
      <button class="btn join-item btn-sm flex-1 {tab === name ? 'btn-active' : ''}" onclick={() => (tab = name)}>
        {tabLabels[name]}
      </button>
    {/each}
  </div>
  {#if tab === "Layout"}
    <SettingGroup>
      {@render continuous()}
      {#if !readerConfig.continuousMode}
        {@render paragraph()}
      {/if}
    </SettingGroup>
    {#if !readerConfig.continuousMode}
      <SettingGroup>{@render spread()}</SettingGroup>
    {/if}
    <SettingGroup>{@render layoutSize()}</SettingGroup>
    <SettingGroup>{@render layoutToggles()}</SettingGroup>
    {#if readerConfig.layoutAdvanced}
      <SettingGroup>{@render layoutAdvanced()}</SettingGroup>
    {/if}
  {:else if tab === "Display"}
    <SettingGroup>{@render languagePicker()}</SettingGroup>
    <SettingGroup>{@render fullscreen()}</SettingGroup>
    <SettingGroup>{@render progress()}</SettingGroup>
    <SettingGroup>{@render display()}</SettingGroup>
    <SettingGroup>{@render bookmark()}</SettingGroup>
  {:else}
    <SettingGroup>{@render popupSliders()}</SettingGroup>
    <SettingGroup>{@render popupToggles()}</SettingGroup>
  {/if}
{:else}
  <SettingsSection title={tr("语言 / Language", "Language / 语言")}>
    {@render languagePicker()}
  </SettingsSection>
  <SettingsSection title={tr("主题", "Theme")}>
    {@render themePicker()}
    {@render themeOptions()}
  </SettingsSection>
  <SettingsSection title={tr("文字", "Text")}>{@render text()}</SettingsSection>
  <SettingsSection title={tr("排版", "Layout")}>
    {@render continuous()}
    {#if !readerConfig.continuousMode}
      {@render paragraph()}
    {/if}
    {@render layoutSize()}
    {@render layoutToggles()}
    {#if readerConfig.layoutAdvanced}
      {@render layoutAdvanced()}
    {/if}
  </SettingsSection>
  {#if !readerConfig.continuousMode}
    <SettingsSection title={tr("双页跨页", "Spread")}>{@render spread()}</SettingsSection>
  {/if}
  <SettingsSection title={tr("窗口", "Window")}>{@render fullscreen()}</SettingsSection>
  <SettingsSection title={tr("进度", "Progress")}>{@render progress()}</SettingsSection>
  <SettingsSection title={tr("显示", "Display")}>{@render display()}</SettingsSection>
  <SettingsSection title={tr("书签", "Bookmark")}>{@render bookmark()}</SettingsSection>
  <SettingsSection title={tr("查词弹窗", "Popup")}>{@render popupSliders()}{@render popupToggles()}</SettingsSection>
{/if}

<div hidden>
  <dialog
    class="modal"
    bind:this={themeDialog}
    {@attach (node) => {
      document.body.append(node);
      return () => node.remove();
    }}
  >
    <form method="dialog" class="modal-box" onsubmit={createTheme}>
      <h3 class="mb-4 text-base font-semibold">{tr("新建主题", "New Theme")}</h3>
      <input
        class="input w-full"
        placeholder={tr("主题名称", "Theme name")}
        bind:value={themeName}
        required
      />
      <div class="modal-action">
        <button type="button" class="btn btn-sm" onclick={() => themeDialog?.close()}>{tr("取消", "Cancel")}</button>
        <button class="btn btn-neutral btn-sm">{tr("创建", "Create")}</button>
      </div>
    </form>
    <form method="dialog" class="modal-backdrop">
      <button>{tr("关闭", "close")}</button>
    </form>
  </dialog>
</div>
