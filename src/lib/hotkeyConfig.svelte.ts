import { persisted } from "./persisted.svelte";
import { isLinux, isMac } from "./platform";
import { tr } from "./i18n.svelte";

export type ClickLookup = "off" | "left" | "right" | "middle" | "back" | "forward";

export type HotkeyConfig = {
  scanModifier: string;
  scanDelay: number;
  clickLookup: ClickLookup;
  hidePopupOnCursorExit: boolean;
  hidePopupOnCursorExitDelay: number;
  disableReaderWheel: boolean;
  sasayakiPreviousCue: string;
  sasayakiNextCue: string;
  sasayakiRepeatCue: string;
  sasayakiPlayback: string;
  toggleTracking: string;
  manualBookmark: string;
  exitReader: string;
  entryScrollModifier: string;
  previousEntry: string;
  nextEntry: string;
  mineEntry1: string;
  mineEntry2: string;
  mineEntry3: string;
  playEntryAudio: string;
  previousPage: string;
  nextPage: string;
  reversePageVertical: boolean;
  pageClickZone: number;
};

const defaults: HotkeyConfig = {
  scanModifier: "Shift",
  scanDelay: 20,
  clickLookup: "off",
  hidePopupOnCursorExit: false,
  hidePopupOnCursorExitDelay: 0,
  disableReaderWheel: false,
  sasayakiPreviousCue: "[",
  sasayakiNextCue: "]",
  sasayakiRepeatCue: "'",
  sasayakiPlayback: " ",
  toggleTracking: "p",
  manualBookmark: "t",
  exitReader: "",
  entryScrollModifier: "Alt",
  previousEntry: "Alt+ArrowUp",
  nextEntry: "Alt+ArrowDown",
  mineEntry1: "",
  mineEntry2: "",
  mineEntry3: "",
  playEntryAudio: "",
  previousPage: "ArrowLeft",
  nextPage: "ArrowRight",
  reversePageVertical: true,
  pageClickZone: 0,
};

export const readerHotkeys = [
  { key: "sasayakiPreviousCue", get label() { return tr("上一句台词", "Previous Cue"); }, section: "Sasayaki" },
  { key: "sasayakiNextCue", get label() { return tr("下一句台词", "Next Cue"); }, section: "Sasayaki" },
  { key: "sasayakiRepeatCue", get label() { return tr("重复当前台词", "Repeat Cue"); }, section: "Sasayaki" },
  { key: "sasayakiPlayback", get label() { return tr("播放 / 暂停", "Play / Pause"); }, section: "Sasayaki" },
  { key: "exitReader", get label() { return tr("退出阅读器", "Exit Reader"); }, section: "Reader" },
  { key: "toggleTracking", get label() { return tr("暂停 / 继续统计", "Toggle Tracking"); }, section: "Reader" },
  { key: "manualBookmark", get label() { return tr("手动保存书签", "Manual Bookmark"); }, section: "Reader" },
  { key: "previousPage", get label() { return tr("上一页", "Previous Page"); }, section: "Reader" },
  { key: "nextPage", get label() { return tr("下一页", "Next Page"); }, section: "Reader" },
  { key: "previousEntry", get label() { return tr("上一条词条", "Previous Entry"); }, section: "Popup" },
  { key: "nextEntry", get label() { return tr("下一条词条", "Next Entry"); }, section: "Popup" },
  { key: "mineEntry1", get label() { return tr("制卡格式 1", "Mine Format 1"); }, section: "Popup" },
  { key: "mineEntry2", get label() { return tr("制卡格式 2", "Mine Format 2"); }, section: "Popup" },
  { key: "mineEntry3", get label() { return tr("制卡格式 3", "Mine Format 3"); }, section: "Popup" },
  { key: "playEntryAudio", get label() { return tr("播放词条发音", "Play Audio"); }, section: "Popup" },
] as const;

const store = persisted<HotkeyConfig>("hotkeys.config", defaults);

export const hotkeyConfig = store.config;
const legacyClickLookup: unknown = hotkeyConfig.clickLookup;
if (typeof legacyClickLookup === "boolean") hotkeyConfig.clickLookup = legacyClickLookup ? "left" : "off";
export const saveHotkeyConfig = store.save;

export const mouseButtonTokens: Record<number, string> = {
  1: "Mouse:Middle",
  2: "Mouse:Right",
  3: "Mouse:Back",
  4: "Mouse:Forward",
};

export const clickLookupTokens: Partial<Record<ClickLookup, string>> = {
  middle: "Mouse:Middle",
  right: "Mouse:Right",
  back: "Mouse:Back",
  forward: "Mouse:Forward",
};

const mouseButtonLabels = {
  get "Mouse:Middle"() { return tr("鼠标中键", "Middle Mouse"); },
  get "Mouse:Right"() { return tr("鼠标右键", "Right Mouse"); },
  get "Mouse:Back"() { return tr("鼠标后退键", "Mouse Back"); },
  get "Mouse:Forward"() { return tr("鼠标前进键", "Mouse Forward"); },
} as Record<string, string>;

export function isMouseHotkey(key: string): boolean {
  return key.startsWith("Mouse:");
}

export function normalizeHotkey(key: string): string {
  return key.length === 1 ? key.toLowerCase() : key;
}

export function keyboardHotkey(e: KeyboardEvent, bindings?: readonly string[]): string {
  const key = normalizeHotkey(e.key);
  const chord = (e.ctrlKey ? "Control+" : "") + (e.altKey ? "Alt+" : "") + (e.metaKey ? "Meta+" : "") + (e.shiftKey ? "Shift+" : "") + key;
  return bindings && !e.ctrlKey && !e.altKey && !e.metaKey && !bindings.includes(chord) ? key : chord;
}

export function hotkeyLabel(key: string): string {
  if (key.length > 1 && key.includes("+")) {
    const split = key.indexOf("+");
    return hotkeyLabel(key.slice(0, split)) + " + " + hotkeyLabel(key.slice(split + 1));
  }
  if (key === "Alt" && isMac) return "Option";
  if (key === "Meta") return isMac ? "Command" : isLinux ? "Super" : "Windows";
  if (key === "ArrowUp") return "↑";
  if (key === "ArrowDown") return "↓";
  if (key === "") return tr("无", "None");
  if (key === "Control") return "Ctrl";
  if (key === " ") return tr("空格", "Space");
  if (key in mouseButtonLabels) return mouseButtonLabels[key];
  return key.length === 1 ? key.toUpperCase() : key;
}
