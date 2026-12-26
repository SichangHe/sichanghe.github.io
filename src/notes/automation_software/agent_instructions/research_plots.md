# Research plots
<!-- authored by human unless marked 🤖 -->

Don't put extra text, e.g. title and footnote, in plots.

## 🤖 Rules from the human's past paper feedback

readers see plots at column width, and paper space is scarce
- big fonts
    - "Fonts in the plots are all tiny" (656_pre.md)
- short plots
    - "Make the plot as short as possible to save space" (webis_revival.md)
- fix overlaps by wrapping or rotating text, not by shrinking it
    - "intelligently make them multi-line and rotated as needed" (656_pre.md)
    - nothing overlaps: labels, values, legend, bars

readers must not be misled
- axis label says exactly what is counted
    - "Y axis should not say \"share\", should say either sites or pages" (writeup_chore.md)
- honest scale
    - "do not set y axis max to 100" (review_llm_categorization.md)
    - pad axes so edge markers are not clipped
- no dual y-axis unless needed
- put values on bars

plots must be reproducible and stay in sync with the paper
- plotting scripts live in the code repo; the paper repo only copies finished plots
    - "All plotting scripts MUST live in the code repo" (DeGenTWeb paper repo, AGENTS.md)
- after copying, check the paper PDF shows the new plot

tooling
- start from the human's matplotlib config: https://github.com/SichangHe/perceptual_grayscale_scientific_plotting_colors
    - `Plot.create().save(name)`; PDF + PNG; grayscale-safe `PALETTE_6`
    - its 16x9 default is wider than paper plots; resize
- show finished plots to the human per `getagentsmd show_viz.md`
