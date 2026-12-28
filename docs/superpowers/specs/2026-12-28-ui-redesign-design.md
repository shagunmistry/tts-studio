# TTS Studio UI Redesign

Date: 2026-12-28. Status: awaiting approval.

## Intent

Redesign the interface only, so TTS Studio looks and behaves like a Mac app built around writing text and hearing it.

## Goals

- The text editor is the main surface of the app.
- Model, voice and speed sit beside the text; generate, stop and export sit below it.
- Moving between pages loses nothing: text, selections, last result and running downloads stay.
- Every action that can fail says so on screen.
- Dark and light both work, from either theme control.

## Non-goals

- Engine or Rust command changes.
- Waveform, pause, scrubbing, generation history, voice previews, mic level meter, "fits your machine" labels. Each needs data the backend does not send.
- Translucent sidebar (vibrancy). It needs Rust changes and a private macOS API.
- A "follow system" theme.

## Anti-goals

- Controls that suggest something the app cannot do, such as a progress bar with invented progress.
- A restyle that leaves the current form layout in place.

## Constraints

- React 19, Tailwind 4, lucide-react. No new dependencies.
- macOS is the target. Data comes from the existing commands.

## Approaches

| | What it is | Trade-off |
|---|---|---|
| **A. Mac-native workspace (chosen)** | Sidebar, editor, right inspector, bottom playback bar | Moderate work; follows macOS habits |
| B. Creator studio | Dark branded look with voice cards | More character and more work; less Mac-like |
| C. Restyle only | Current layouts with new styling | Quickest; workflow unchanged |

The user picked A.

## Design

### Window

- Overlay title bar with hidden title, so the sidebar runs to the top edge. Draggable strip across the top.
- Minimum size 820 x 560.
- Sidebar, about 200px: Speak, Voices, Models, Settings. Models shows a count while downloads run. Theme toggle at the foot.

### Visual language

- System font. 13px base, 15px in the editor.
- Neutral surfaces, the existing violet as the only accent, used for the primary action, selection and focus.
- Grouped rows with hairline dividers in place of bordered cards.
- One shared set of components: button, field, select, slider, segmented control, row, banner, empty state.
- Visible focus ring everywhere; icon-only buttons have labels.

### Speak (was Synthesis)

```
┌──────────┬──────────────────────────┬─────────────┐
│ Speak    │                          │ Model     ▾ │
│ Voices   │  Your text…              │ Voice     ▾ │
│ Models 1 │                          │ Speed ──●── │
│ Settings │                    312   │             │
│          ├──────────────────────────┴─────────────┤
│ ◐ Theme  │ Generate  Stop   0:12 · Replay  Export │
└──────────┴────────────────────────────────────────┘
```

- Editor fills the space, with a character count.
- Inspector: model, voice, speed. Speed starts at the saved default. It is hidden for cloned voices, as now.
- Model loading shows in the inspector, separate from generating.
- Bottom bar: Generate, Stop, then duration, Replay and Export once there is audio. Time to first audio and sample rate move to a tooltip.
- The bar says when the text, voice or speed changed after the audio was made, and when generation was stopped early.
- The app is not told when playback ends, so there is no playing indicator, and Stop stays enabled while audio exists.
- No models installed: the editor area links to Models.
- Keys: ⌘↩ generate, Esc stop, ⌘1–4 switch pages.

### Voices

- Saved voices first, as rows with name, length and delete.
- "New voice" below: name, script in large readable type, then Record or Use a file.
- While recording: red indicator and elapsed time, with a note to aim for 5–15 seconds.
- A line of guidance: only clone a voice you have permission to use.

### Models

- Segmented control: Installed, Catalog, Hugging Face. Search box above the list.
- Rows: name, description, engine, size, voice count, one action.
- Downloads and conversions show progress in their row.
- Hugging Face keeps the manual compatibility check. The external link becomes "Copy link", since the current link likely does nothing inside the app.

### Settings

- Grouped rows: theme, default speed, models folder (read only). The disabled export format picker becomes plain text.

### Behavior fixes included

- One shared settings store, so both theme controls update the screen.
- Saved default speed is applied.
- Page state (editor, models, downloads) lives above the router. The model list refreshes after a voice is added or deleted, and a deleted selection is cleared.
- Deleting a model or voice asks for a second click ("Delete?").
- Catalog download failures show a banner.

### Changes outside `src/`

- `src-tauri/tauri.conf.json`: title bar style, hidden title, minimum size.
- New `src-tauri/capabilities/default.json`: `core:default`, `core:window:allow-start-dragging`, `dialog:default`. The project has no capabilities file, so window dragging is not permitted and Export and "Use a file" are likely failing today. Confirm by running the app first.

## Verification

- `npm run build` passes.
- Run `npm run tauri dev` and check each page in both themes at 1100 x 750 and 820 x 560, including generate, stop, replay, export, record and download.
- No frontend test setup exists and none is added.

## Left to the builder

Component file layout, exact spacing and color values, wording of empty states.
