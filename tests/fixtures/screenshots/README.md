# Screenshots with exact font sizes

20 screenshots of small pages with invented content: dialogs, forms, tables,
source code, logs and text. They use Segoe UI, Calibri, Consolas, Tahoma,
Verdana and Arial at 9 to 18 px. Four have a dark background, and two are
enlarged.

- `src/`: the pages. Each page has one font and one font size.
- `shots.csv`: the window size and the display scale of each screenshot.
- `png/`: the screenshots.
- `manifest.toml`: the exact text size in pixels, in the format that `just eval`
  reads. It is the CSS font size times the display scale. `just eval` refuses a
  folder inside the repository, so copy this folder to another place first.

The pages and the screenshots are part of this project and have its licence. The
fonts are not in the repository, and this folder is not in the published crate.

## Taking the screenshots again

Run `render.ps1` in PowerShell on Windows with Microsoft Edge. It stops if a
font is missing: Calibri is not on every Windows computer. The committed files
were made on a GitHub `windows-latest` runner (Windows Server 2025, Edge
159.0.4402.55). Other versions can draw the text differently. CI does not take
the screenshots again.

## Results

`tests/screenshots.rs` records these results. All 20 estimates have high
confidence.

| Font                             | Images | Estimate minus label |
| -------------------------------- | ------ | -------------------- |
| Segoe UI, Tahoma, Verdana, Arial | 10     | -0.7 to +0.7 px      |
| Consolas                         | 5      | -1.3 to 0.0 px       |
| Calibri                          | 5      | -3.0 to -0.7 px      |

Two of the 20 estimates are more than 2 px wrong, both for Calibri. That is
above the 2 % limit of the diagram corpus, but this set is small and was chosen
to cover fonts, so it is not an accuracy gate. AD-0011 explains why Calibri and
Consolas read too small and why `K` stays the same.
