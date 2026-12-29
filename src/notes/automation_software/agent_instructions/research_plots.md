# Research plots
<!-- authored by human unless marked 🤖 -->

Don't put extra text, e.g. title and footnote, in plots.

## 🤖 Rules for paper plots

readers see plots at column width, and paper space is scarce
- big fonts
- short plots
- fix overlaps by wrapping or rotating text, not by shrinking it
    - nothing overlaps: labels, values, legend, bars

readers must not be misled
- axis label says exactly what is counted
- honest scale
    - pad axes so edge markers are not clipped
- no dual y-axis unless needed
- put values on bars

plots must be reproducible and stay in sync with the paper
- plotting scripts live in the code repo; the paper repo only copies finished plots
- after copying, check the paper PDF shows the new plot

tooling
- start from the human's matplotlib config: https://github.com/SichangHe/perceptual_grayscale_scientific_plotting_colors
    - `Plot.create().save(name)`; PDF + PNG; grayscale-safe `PALETTE_6`
    - its 16x9 default is wider than paper plots; resize
- show finished plots to the human per `getagentsmd show_viz.md`
