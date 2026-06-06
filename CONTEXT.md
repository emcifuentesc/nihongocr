# NihongOCR

A macOS desktop app that captures images of Japanese text — both horizontal (yokogaki) and vertical (tategaki) — and produces readable Romaji transliterations, running entirely offline.

## Language

**Capture**:
An image or screenshot provided by the user, either via drag-and-drop or screen capture.
_Avoid_: Screenshot (too narrow — also includes dragged images), input, photo

**Reading**:
The final output presented to the user: the original Japanese text detected by OCR alongside its Romaji transliteration.
_Avoid_: Translation (implies cross-language meaning transfer), output, result

**Kana**:
The Japanese phonetic scripts Hiragana and Katakana, used as an intermediate representation between Kanji and Romaji.
_Avoid_: Phonetics, syllabary

**OCR Text**:
The raw Japanese text string extracted from a Capture by PaddleOCR, before tokenization or reading extraction.
_Avoid_: Raw text, detected text

## Relationships

- A **Capture** produces exactly one **Reading**
- A **Reading** contains one or more **Tokens** (via Sudachi segmentation)
- Each **Token** has a surface form (OCR text), a **Kana** reading, and a Romaji form
- **Kana** readings are displayed as furigana (ruby text) above Kanji in the UI
- The app loads the OCR model in the background on startup; a splash screen blocks interaction until ready
- Images are passed to the Python sidecar as file paths pointing to temp files
- The app is a menu bar utility; it does not show a window on launch
- A **Capture** can be triggered by region selection (primary) or drag-and-drop (secondary)
- Region selection uses the native macOS `screencapture` CLI to a temp file
- The Python runtime, OCR models, and dictionaries are bundled inside the app; no network required

## Reading Schema

The Python worker emits a **Reading** as JSON. A Reading has an `orientation` (`horizontal` or `vertical`). A Reading contains one or more **Lines** (preserving OCR line boundaries). Each Line contains one or more **Tokens**.

Each Token has:
- `surface`: the original text as detected by OCR
- `kana`: the phonetic reading in Hiragana/Katakana (equal to `surface` for tokens already in Kana)
- `romaji`: the Hepburn-style Romaji transliteration

## UI Layout

### Horizontal text (yokogaki, default)
- Each **Line** renders as a Japanese text row with furigana (`<ruby>`) above Kanji, followed immediately by a Romaji row below
- Consecutive **Lines** alternate background colors for visual separation

### Vertical text (tategaki)
- Japanese renders top-to-bottom, right-to-left (`writing-mode: vertical-rl`)
- Furigana appears to the right of each Kanji
- Romaji renders horizontally beneath each vertical column

### Common
- All text is selectable and copyable
- Tokens with OCR confidence below a minimum threshold display a warning indicator
- The minimum confidence threshold is **0.7**; low-confidence tokens show a subtle orange underline
- The Reading window appears centered on screen, always on top
- Closing the Reading window returns the app to menu-bar-only state
- A new Capture replaces the current Reading in the same window
- The Reading window provides two copy buttons: "Copy Japanese" (surface forms) and "Copy Romaji"
- A toggle allows switching between horizontal and vertical orientation if auto-detection is wrong
- History of past Readings is out of scope for MVP
- Temp image files from Capture are deleted immediately after OCR processing

## Flagged ambiguities

- "translation" was used to mean transliteration — resolved: the correct term is **Reading**.
- "Kana" was ambiguous between script name and pipeline step — resolved: it is the phonetic script; the pipeline step is **Reading Extraction**.

## Flagged ambiguities

- "translation" was used to mean transliteration — resolved: the correct term is **Reading**.
