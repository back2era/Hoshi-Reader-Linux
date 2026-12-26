import { persisted } from "./persisted.svelte";
import { isLinux, isMac } from "./platform";

export type FuriganaMode = "Off" | "Dimmed" | "Toggle" | "Hidden";
export type PresetThemeName =
  | "EInkGray"
  | "WarmDim"
  | "SolarizedLight"
  | "GruvboxLight"
  | "EverforestLight"
  | "CatppuccinLatte"
  | "GruvboxDark";
export type ThemeName = "System" | "Light" | "Dark" | "Sepia" | PresetThemeName | "Custom";
export type UiTheme = "System" | "Light" | "Dark";
export type ProgressCount = "Off" | "Characters" | "Pages";
export type BookmarkStyle = "Classic" | "Floating";

export type ReadingThemePreset = {
  id: PresetThemeName;
  daisyTheme: string;
  zh: string;
  en: string;
  scheme: "light" | "dark";
  backgroundColor: string;
  textColor: string;
  infoColor: string;
};

export const READING_THEME_PRESETS: ReadingThemePreset[] = [
  {
    id: "EInkGray",
    daisyTheme: "hoshi-eink",
    zh: "墨水灰纸",
    en: "E-Ink Gray",
    scheme: "light",
    backgroundColor: "#dad7d0",
    textColor: "#2f2e2c",
    infoColor: "#6b6862",
  },
  {
    id: "WarmDim",
    daisyTheme: "hoshi-warm-dim",
    zh: "暗牛皮纸",
    en: "Warm Dim",
    scheme: "light",
    backgroundColor: "#d8ccb8",
    textColor: "#352e24",
    infoColor: "#6e6250",
  },
  {
    id: "SolarizedLight",
    daisyTheme: "hoshi-solarized-light",
    zh: "Solarized 浅色",
    en: "Solarized Light",
    scheme: "light",
    backgroundColor: "#eee8d5",
    textColor: "#586e75",
    infoColor: "#839496",
  },
  {
    id: "GruvboxLight",
    daisyTheme: "hoshi-gruvbox-light",
    zh: "Gruvbox 浅色",
    en: "Gruvbox Light",
    scheme: "light",
    backgroundColor: "#f2e5bc",
    textColor: "#3c3836",
    infoColor: "#7c6f64",
  },
  {
    id: "EverforestLight",
    daisyTheme: "hoshi-everforest-light",
    zh: "Everforest 浅色",
    en: "Everforest Light",
    scheme: "light",
    backgroundColor: "#f4f0ed",
    textColor: "#5c6a72",
    infoColor: "#829181",
  },
  {
    id: "CatppuccinLatte",
    daisyTheme: "hoshi-catppuccin-latte",
    zh: "Catppuccin 拿铁",
    en: "Catppuccin Latte",
    scheme: "light",
    backgroundColor: "#eff1f5",
    textColor: "#4c4f69",
    infoColor: "#6c6f85",
  },
  {
    id: "GruvboxDark",
    daisyTheme: "hoshi-gruvbox-dark",
    zh: "Gruvbox 深色",
    en: "Gruvbox Dark",
    scheme: "dark",
    backgroundColor: "#32302f",
    textColor: "#d5c4a1",
    infoColor: "#928374",
  },
];

export const READING_THEME_MAP: Partial<Record<ThemeName, ReadingThemePreset>> = Object.fromEntries(
  READING_THEME_PRESETS.map((preset) => [preset.id, preset]),
);

export type CustomTheme = {
  name: string;
  uiTheme: UiTheme;
  backgroundColor: string;
  textColor: string;
  infoColor: string;
};

export const defaultFonts = isMac
  ? ["Hiragino Mincho ProN", "Hiragino Kaku Gothic ProN"]
  : isLinux
    ? ["Noto Serif CJK JP", "Noto Sans CJK JP", "Noto Serif JP", "Noto Sans JP", "Droid Sans Fallback"]
    : ["Yu Mincho", "Yu Gothic", "Noto Serif JP", "Noto Sans JP"];

export type ReaderConfig = {
  theme: ThemeName;
  selectedFont: string;
  selectedFontFile: string;
  fontWeights: Record<string, number>;
  systemLightSepia: boolean;
  sepiaInvertInDark: boolean;
  customThemes: CustomTheme[];
  customTheme: number;
  verticalWriting: boolean;
  paragraphMode: boolean;
  maxSentencesPerPage: number;
  splitDialogue: boolean;
  paragraphCenterText: boolean;
  continuousMode: boolean;
  textAnimation: boolean;
  textSpeed: number;
  clickToAdvance: boolean;
  paragraphHideBookmark: boolean;
  fontSize: number;
  furiganaMode: FuriganaMode;
  horizontalPadding: number;
  verticalPadding: number;
  maxWidth: number;
  maxHeight: number;
  avoidPageBreak: boolean;
  justifyText: boolean;
  blurImages: boolean;
  layoutAdvanced: boolean;
  spreadLayout: boolean;
  spreadTopProgress: boolean;
  spreadChapterTitle: boolean;
  lineHeight: number;
  characterSpacing: number;
  paragraphSpacing: number;
  showProgress: boolean;
  showChapterProgress: boolean;
  progressCount: ProgressCount;
  showPercentage: boolean;
  showStatisticsToggle: boolean;
  showReadingSpeed: boolean;
  showReadingTime: boolean;
  openInFullscreen: boolean;
  popupWidth: number;
  popupHeight: number;
  popupScale: number;
  popupActionBar: boolean;
  popupDisableTransparency: boolean;
  bookmarkStyle: BookmarkStyle;
  bookmarkAutoHide: boolean;
  bookmarkAccent: string;
  bookmarkSize: number;
};

const defaults: ReaderConfig = {
  theme: "System",
  selectedFont: defaultFonts[0],
  selectedFontFile: "",
  fontWeights: {},
  systemLightSepia: false,
  sepiaInvertInDark: false,
  customThemes: [{
    name: "Default",
    uiTheme: "System",
    backgroundColor: "#ffffff",
    textColor: "#000000",
    infoColor: "#999999",
  }],
  customTheme: 0,
  verticalWriting: true,
  paragraphMode: false,
  maxSentencesPerPage: 0,
  splitDialogue: false,
  paragraphCenterText: false,
  continuousMode: false,
  textAnimation: false,
  textSpeed: 35,
  clickToAdvance: false,
  paragraphHideBookmark: true,
  fontSize: 22,
  furiganaMode: "Off",
  horizontalPadding: 0,
  verticalPadding: 0,
  maxWidth: 0,
  maxHeight: 0,
  avoidPageBreak: false,
  justifyText: false,
  blurImages: false,
  layoutAdvanced: false,
  spreadLayout: false,
  spreadTopProgress: true,
  spreadChapterTitle: false,
  lineHeight: 1.65,
  characterSpacing: 0,
  paragraphSpacing: 0,
  showProgress: true,
  showChapterProgress: false,
  progressCount: "Characters",
  showPercentage: true,
  showStatisticsToggle: false,
  showReadingSpeed: false,
  showReadingTime: false,
  openInFullscreen: false,
  popupWidth: 400,
  popupHeight: 300,
  popupScale: 1.0,
  popupActionBar: false,
  popupDisableTransparency: false,
  bookmarkStyle: "Floating",
  bookmarkAutoHide: true,
  bookmarkAccent: "#9E7BB5",
  bookmarkSize: 56,
};

const store = persisted<ReaderConfig>("reader.config", defaults);

export const readerConfig = store.config;
export const saveReaderConfig = store.save;

type LegacyReaderConfig = ReaderConfig & {
  showCharacters?: boolean;
  uiTheme?: UiTheme;
  customBackgroundColor?: string;
  customTextColor?: string;
  customInfoColor?: string;
  starlightSnowfall?: boolean;
};

const legacy = readerConfig as LegacyReaderConfig;
if ((readerConfig.theme as string) === "Starlight" || legacy.starlightSnowfall !== undefined) {
  if ((readerConfig.theme as string) === "Starlight") readerConfig.theme = "System";
  delete legacy.starlightSnowfall;
  saveReaderConfig();
}
if (legacy.customBackgroundColor !== undefined) {
  readerConfig.customThemes = [{
    name: "Default",
    uiTheme: legacy.uiTheme ?? "System",
    backgroundColor: legacy.customBackgroundColor,
    textColor: legacy.customTextColor ?? "#000000",
    infoColor: legacy.customInfoColor ?? "#999999",
  }];
  delete legacy.uiTheme;
  delete legacy.customBackgroundColor;
  delete legacy.customTextColor;
  delete legacy.customInfoColor;
  saveReaderConfig();
}

if (legacy.showCharacters !== undefined) {
  if (!legacy.showCharacters) readerConfig.progressCount = "Off";
  delete legacy.showCharacters;
  saveReaderConfig();
}
