<script lang="ts">
  import { ChevronDown, ChevronRight } from "@lucide/svelte";
  import { colorAlpha, colorHex, sasayakiConfig, saveSasayakiConfig, withAlpha } from "./sasayakiConfig.svelte";
  import SettingGroup from "./SettingGroup.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import SettingRow from "./SettingRow.svelte";
  import SettingToggle from "./SettingToggle.svelte";
  import SettingStepper from "./SettingStepper.svelte";
  import SettingSlider from "./SettingSlider.svelte";
  import { tr } from "./i18n.svelte";

  let { compact = false }: { compact?: boolean } = $props();

  let showColors = $state(false);

  const themes = $derived([
    [tr("浅色主题", "Light Theme"), "sasayakiTextColor", "sasayakiBackgroundColor", "sasayakiUnderlineColor"],
    [tr("深色主题", "Dark Theme"), "sasayakiDarkTextColor", "sasayakiDarkBackgroundColor", "sasayakiDarkUnderlineColor"],
  ] as const);

  const highlightStyleLabels = $derived({ Background: tr("背景色", "Background"), Underline: tr("下划线", "Underline") } as const);

  type Theme = (typeof themes)[number];

  const underline = $derived(sasayakiConfig.sasayakiHighlightStyle === "Underline");

  function colorRows([, text, background, line]: Theme): [string, Theme[1 | 2 | 3]][] {
    return [[tr("文字颜色", "Text Color"), text], underline ? [tr("下划线颜色", "Underline Color"), line] : [tr("背景颜色", "Background Color"), background]];
  }
</script>

{#snippet settings()}
  <SettingToggle
    label={tr("自动滚动", "Auto Scroll")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiAutoScroll}
    onchange={saveSasayakiConfig}
  />
  <SettingToggle
    label={tr("查词时自动暂停", "Auto Pause on Lookup")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiAutoPause}
    onchange={saveSasayakiConfig}
  />
  <SettingToggle
    label={tr("遇到插图时暂停", "Pause on Images")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiImagePause}
    onchange={saveSasayakiConfig}
  />
  {#if sasayakiConfig.sasayakiImagePause}
    <SettingStepper
      label={tr("暂停时长", "Pause Duration")}
      {compact}
      bind:value={sasayakiConfig.sasayakiImagePauseDuration}
      suffix={tr("秒", "s")}
      min={1}
      max={30}
      onchange={saveSasayakiConfig}
    />
  {/if}
  <SettingToggle
    label={tr("后台记录统计", "Background Statistics")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiBackgroundStatistics}
    onchange={saveSasayakiConfig}
  />
{/snippet}

{#snippet paragraphMode()}
  <SettingToggle
    label={tr("翻页时同步推进", "Advance with Page")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiPageAdvance}
    onchange={saveSasayakiConfig}
  />
{/snippet}

{#snippet controlBar()}
  <SettingToggle
    label={tr("显示控制栏", "Show Control Bar")}
    {compact}
    bind:checked={sasayakiConfig.sasayakiShowControlBar}
    onchange={saveSasayakiConfig}
  />
{/snippet}

{#snippet highlightStyle()}
  <SettingRow label={tr("高亮样式", "Highlight Style")} {compact}>
    <div class="join">
      {#each ["Background", "Underline"] as const as style (style)}
        <button
          class="btn join-item btn-sm {sasayakiConfig.sasayakiHighlightStyle === style ? 'btn-active' : ''}"
          onclick={() => {
            sasayakiConfig.sasayakiHighlightStyle = style;
            saveSasayakiConfig();
          }}
        >
          {highlightStyleLabels[style]}
        </button>
      {/each}
    </div>
  </SettingRow>
  {#if underline}
    <SettingSlider
      label={tr("线条粗细", "Thickness")}
      {compact}
      bind:value={sasayakiConfig.sasayakiUnderlineThickness}
      display={`${sasayakiConfig.sasayakiUnderlineThickness}px`}
      min={0.5}
      max={2.5}
      step={0.25}
      onchange={saveSasayakiConfig}
    />
  {/if}
{/snippet}

{#snippet colors(theme: Theme)}
  {#each colorRows(theme) as [label, key] (key)}
    <SettingRow {label} {compact}>
      <div class="flex items-center gap-2">
        <input
          type="range"
          class="range range-xs text-primary {compact ? 'w-20' : 'w-24'}"
          min="0"
          max="1"
          step="0.05"
          value={colorAlpha(sasayakiConfig[key])}
          oninput={(e) => {
            sasayakiConfig[key] = withAlpha(sasayakiConfig[key], Number(e.currentTarget.value));
            saveSasayakiConfig();
          }}
        />
        <input
          type="color"
          class="size-5 cursor-pointer appearance-none rounded-full bg-transparent p-0 ring-1 ring-base-content/30 ring-offset-2 ring-offset-base-100 [&::-webkit-color-swatch-wrapper]:p-0 [&::-webkit-color-swatch]:rounded-full [&::-webkit-color-swatch]:border-0"
          value={colorHex(sasayakiConfig[key])}
          oninput={(e) => {
            sasayakiConfig[key] = e.currentTarget.value + sasayakiConfig[key].slice(7);
            saveSasayakiConfig();
          }}
        />
      </div>
    </SettingRow>
  {/each}
{/snippet}

{#if compact}
  <SettingGroup>
    {@render settings()}
    {@render controlBar()}
  </SettingGroup>
  <SettingGroup>
    <span class="text-xs font-medium text-base-content/60">{tr("段落模式", "Paragraph Mode")}</span>
    {@render paragraphMode()}
  </SettingGroup>
  <SettingGroup>
    <button class="flex items-center justify-between gap-2 text-left text-sm" onclick={() => (showColors = !showColors)}>
      {tr("高亮设置", "Colors")}
      <span class="flex items-center gap-2 text-xs text-base-content/60">
        {#each themes as [title, , background, line], idx (idx)}
          {idx === 0 ? tr("浅色", "Light") : tr("深色", "Dark")}
          <span
            class="size-4 rounded-full ring-1 ring-base-content/30"
            style:background-color={sasayakiConfig[underline ? line : background]}
          ></span>
        {/each}
        {#if showColors}
          <ChevronDown class="size-4" />
        {:else}
          <ChevronRight class="size-4" />
        {/if}
      </span>
    </button>
    {#if showColors}
      {@render highlightStyle()}
      {#each themes as theme (theme[0])}
        <span class="text-xs font-medium text-base-content/60">{theme[0]}</span>
        {@render colors(theme)}
      {/each}
    {/if}
  </SettingGroup>
{:else}
  <SettingsSection title={tr("常规设置", "General")}>{@render settings()}</SettingsSection>
  <SettingsSection title={tr("段落模式", "Paragraph Mode")}>{@render paragraphMode()}</SettingsSection>
  <SettingsSection title={tr("控制栏", "Control Bar")}>{@render controlBar()}</SettingsSection>
  <SettingsSection title="Anki">
    <SettingRow label={tr("音频格式", "Audio Format")}>
      <select class="select select-sm w-28" bind:value={sasayakiConfig.sasayakiAudioFormat} onchange={saveSasayakiConfig}>
        <option value="mp3">MP3</option>
        <option value="opus">Opus</option>
      </select>
    </SettingRow>
  </SettingsSection>
  <SettingsSection title={tr("高亮设置", "Highlight")}>{@render highlightStyle()}</SettingsSection>
  {#each themes as theme (theme[0])}
    <SettingsSection title={theme[0]}>{@render colors(theme)}</SettingsSection>
  {/each}
{/if}
