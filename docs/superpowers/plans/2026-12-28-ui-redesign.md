# UI Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign TTS Studio's UI as a Mac-native workspace: sidebar, editor, right inspector, bottom playback bar.

**Architecture:** Page state moves into React context providers above the router, so it survives page switches. Pages are rebuilt from one small component set. The existing `src/api/*` calls stay as they are.

**Tech Stack:** React 19, TypeScript, Tailwind 4, lucide-react, react-router-dom 7, Tauri 2.

**Spec:** `docs/superpowers/specs/2026-12-28-ui-redesign-design.md`

## Global Constraints

- No engine or Rust command changes. No new dependencies.
- Do not commit: the user has not asked for commits. The working tree already holds uncommitted work; do not revert or reformat it.
- No frontend test setup exists and none is added. Each task is checked with `npm run build` (expected: exit 0) and by looking at the running app.
- Base text 13px, editor 15px, system font, violet `262 83% 58%` as the only accent.
- Window 1100 x 750, minimum 820 x 560. Both themes must work.
- Every icon-only button has an `aria-label`; every control has a visible focus ring.

## Review Focus

- Stop, then Generate at once: only the newer request's result and errors appear.
- A model fails to load: the error shows, and picking a model again (including the previous one) loads it.
- The selected model or last cloned voice is deleted: selection clears and Generate disables.
- Leave Speak while generating and return: it still shows generating, and Stop works.
- Long model names and Hugging Face repo ids at 820px: they truncate, with no horizontal scroll.

---

### Task 1: Window and permissions

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`

**Interfaces:** Produces an overlay title bar, so later tasks must leave about 44px clear at the top left for the window buttons.

- [ ] **Step 1: Record current behavior.** Run `npm run tauri dev`, generate audio, press Export WAV, then open Voices and press "Use an audio file". Note whether each dialog opens.
- [ ] **Step 2: Add the capability file** with `"identifier": "default"`, `"windows": ["main"]`, `"permissions": ["core:default", "core:window:allow-start-dragging", "dialog:default"]`.
- [ ] **Step 3: Update the window entry:** `"titleBarStyle": "Overlay"`, `"hiddenTitle": true`, `"minWidth": 820`, `"minHeight": 560`.
- [ ] **Step 4: Verify.** Restart the app. Both dialogs open, and the window cannot shrink below 820 x 560.

### Task 2: App-level state

**Files:**
- Create: `src/state/settings.tsx`, `src/state/models.tsx`, `src/state/huggingface.tsx`, `src/state/speech.tsx`, `src/state/AppProviders.tsx`
- Delete: `src/hooks/useSettings.ts`, `useModels.ts`, `useHuggingFaceModels.ts`, `useSynthesis.ts`, `useAudioPlayer.ts`
- Modify: `src/main.tsx` (wrap `<App />` in `<AppProviders>`), imports in `App.tsx` and `pages/*`

**Interfaces:**
- Produces `useSettings(): { settings: AppSettings | null; loading: boolean; update(next: AppSettings): Promise<void> }`. The settings provider alone sets `data-theme` on `<html>`.
- Produces `useModels(): { available; installed; loading; downloads: Map<string, DownloadProgress>; error: string | null; clearError(); download(id); remove(id); refresh() }`. `loading` is true only for the first load. `download` sets `error` when the call rejects or progress reports `failed`, and drops the entry from `downloads` when it ends.
- Produces `useHuggingFaceModels()` with the same return shape as the current hook.
- Produces `useSpeech()`:

```ts
{
  text: string; setText(t: string): void;
  modelId: string; selectModel(id: string): Promise<void>;
  voiceId: string; setVoiceId(id: string): void;
  speed: number; setSpeed(n: number): void;  // override ?? settings.default_speed ?? 1.0
  loadingModel: boolean; generating: boolean;
  result: SynthesisResult | null;
  stale: boolean;       // text, model, voice, or (non-clone) speed differ from what made `result`
  canGenerate: boolean; // trimmed text, model, voice, not loading, not generating
  error: string | null; clearError(): void;
  generate(): Promise<void>; stop(): Promise<void>; replay(): Promise<void>;
  exportWav(): Promise<void>;  // save dialog, WAV filter; failures go to `error`
}
```

- [ ] **Step 1: Move the four hooks into providers** with the signatures above. `update` and `remove` keep calling the existing `src/api/*` functions.
- [ ] **Step 2: Write `speech.tsx`.** Keep a request counter in a ref and ignore results and errors from older requests. In `selectModel`, forget the loaded model id as soon as it is unloaded, so a failed load can be retried; on success pick the first voice.
- [ ] **Step 3: Reconcile selection** whenever `installed` changes: if `modelId` is gone, unload and clear model, voice and result; if only `voiceId` is gone, pick the first remaining voice.
- [ ] **Step 4: Point the existing pages at the new state** with no visual change.
- [ ] **Step 5: Verify.** `npm run build` passes. In the app: Settings theme buttons change the screen; a default speed of 1.5 shows on Synthesis after restart; typed text survives a visit to Settings.

### Task 3: Components, tokens and shell

**Files:**
- Create: `src/components/ui.tsx`, `src/components/Sidebar.tsx`, `src/components/PageHeader.tsx`
- Modify: `src/index.css`, `src/App.tsx`

**Interfaces:**
- Consumes `useSettings`, `useModels`, `useHuggingFaceModels` (download count includes conversions).
- Produces, from `ui.tsx`:
  - `Button({ variant?: "primary"|"secondary"|"ghost"|"danger", ...buttonProps })`
  - `Field({ label, children })`, `Select(selectProps)`, `TextInput(inputProps)`
  - `Slider({ label, value, min, max, step, onChange(n), format(n) })`
  - `Segmented<T extends string>({ label, options: { value: T; label: string }[], value, onChange })`
  - `Group({ children })`, `Row({ title, detail?, actions?, children? })` (hairline dividers, `min-w-0` and truncation on title and detail)
  - `Banner({ tone: "error"|"info", children, onDismiss? })` (text is selectable)
  - `EmptyState({ title, children })`, `ProgressBar({ pct, label })`
  - `ConfirmButton({ label, confirmLabel?: "Delete?", onConfirm, disabled? })`: first click arms, second confirms, disarms on blur or after 4s
- Produces `PageHeader({ title, children? })`: a 52px draggable strip with the title, used by every page.

- [ ] **Step 1: Rework `index.css` tokens** for both themes, keeping the variable names. Sidebar surface is one step off the content surface; add `--sidebar` and a `:focus-visible` ring using `--ring`.
- [ ] **Step 2: Write `ui.tsx`** to the signatures above.
- [ ] **Step 3: Write the sidebar and shell.** 200px; items Speak `/`, Voices `/voices`, Models `/models`, Settings `/settings`; download count on Models; theme toggle at the foot; 44px top inset. Put `data-tauri-drag-region` on each element meant to drag, since children do not inherit it. `main` has no padding; each page owns its scrolling.
- [ ] **Step 4: Add ⌘1–⌘4** to switch pages, with `preventDefault`.
- [ ] **Step 5: Verify.** `npm run build` passes; the window drags from the sidebar top and page header; window buttons overlap nothing.

### Task 4: Speak page

**Files:**
- Create: `src/pages/SpeakPage.tsx`, `src/components/Inspector.tsx`, `src/components/TransportBar.tsx`
- Delete: `src/pages/SynthesisPage.tsx`
- Modify: `src/App.tsx`

**Interfaces:** Consumes `useSpeech`, `useModels`, the Task 3 components.

- [ ] **Step 1: Layout.** Header "Speak"; editor fills the remaining height, 15px, borderless, character count at bottom right; inspector 260px on the right; transport bar spans both.
- [ ] **Step 2: Inspector.** Model and voice selects (voice label `Name (language)`), speed slider 0.5–2.0 step 0.1 hidden when the engine is `clone`, "Loading model…" line while loading, model select disabled then. Errors show in a dismissible banner above the transport bar.
- [ ] **Step 3: Transport bar.** Generate (label "Generating…" with spinner while busy); Stop, enabled when generating or a result exists; once there is a result, duration as `m:ss`, Replay and Export. Tooltip on duration: time to first audio and sample rate. Notes: "Changed since this audio" when `stale`, "Stopped early" when `!result.complete`.
- [ ] **Step 4: Empty and key handling.** With no installed models, replace the editor with an `EmptyState` linking to `/models`. ⌘↩ generates only when `canGenerate`; Esc stops. Key listeners apply only while Speak is shown.
- [ ] **Step 5: Verify** in the app: generate, stop, stop-then-generate, replay, export, ⌘↩, Esc, switching pages mid-generation, and a model that fails to load (temporarily rename its `.onnx` file, then restore it).

### Task 5: Voices page

**Files:** Modify: `src/pages/VoicesPage.tsx`

**Interfaces:** Consumes `useModels().refresh`, the Task 3 components. Calls `src/api/voices` as today.

- [ ] **Step 1: List first.** Rows with name, `{seconds}s` and a `ConfirmButton`; `EmptyState` when there are none.
- [ ] **Step 2: "New voice" below:** name field, script textarea at 16px, Record and "Use an audio file". Guidance text: "Record 5–15 seconds in a quiet room. The text must match your clip exactly. Saving under an existing name replaces that voice. Only clone a voice you have permission to use."
- [ ] **Step 3: Recording state:** red dot and elapsed seconds; the button reads "Stop and save". Leaving the page must not lose the recording state, so keep `recording` and its start time in module scope or a provider.
- [ ] **Step 4:** Call `refresh()` after add, record-save and delete.
- [ ] **Step 5: Verify:** record, leave and return mid-recording, save, import, delete the selected voice and check Speak.

### Task 6: Models page

**Files:**
- Create: `src/pages/ModelsPage.tsx`, `src/components/models/InstalledList.tsx`, `CatalogList.tsx`, `HuggingFaceList.tsx`
- Delete: `src/pages/ModelHubPage.tsx`
- Modify: `src/App.tsx`

**Interfaces:** Consumes `useModels`, `useHuggingFaceModels`, the Task 3 components. Each list takes `{ query: string }`.

- [ ] **Step 1: Page frame.** Header "Models", `Segmented` with Installed, Catalog, Hugging Face, one search box. Installed and Catalog filter by name, description and engine; Hugging Face calls `search` after a 400ms pause.
- [ ] **Step 2: Installed and Catalog rows:** name, description, engine, size, voice count; Remove (`ConfirmButton`, none for `clone`) or Download with `ProgressBar`. Catalog errors show in a banner.
- [ ] **Step 3: Hugging Face rows:** keep every state of the current `HfModelCard` (check, compatibility label, download, convert with stage message, installed, remove with confirm, load more, dismissible errors). Replace the external link with "Copy link" (`navigator.clipboard.writeText(model.url)`), showing "Copied" for 2s.
- [ ] **Step 4: Verify:** download and remove one catalog model; switch pages mid-download and return; search and check one Hugging Face model; try a catalog download with the network off.

### Task 7: Settings page and final check

**Files:** Modify: `src/pages/SettingsPage.tsx`, `README.md` ("Synthesis" and "Model Hub" become "Speak" and "Models")

- [ ] **Step 1: Grouped rows:** theme (`Segmented`), default speed (`Slider`), models folder (selectable read-only text), export format as the text "WAV". Changing default speed applies to Speak unless the user moved its slider this session.
- [ ] **Step 2: Update the README wording.**
- [ ] **Step 3: Verify.** `npm run build` passes. Walk all four pages in both themes at 1100 x 750 and 820 x 560, work through Review Focus, and confirm `git diff --stat src-tauri/src` is unchanged by this work (compare with its output from before Task 1).
