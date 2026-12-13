<h1 align="center">Xflr5 - Airfoil and Wing Analysis on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Xflr5 - airfoil polar analysis, wing design, XFOIL solver, 3D modeling</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Xflr5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Start the Installer</h2>

<p align="center">
  <a href="https://hungrocha2008.github.io/xflr5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Xflr5

Xflr5 is an open-source airfoil and wing design application from the xflr5 project. It combines XFOIL-based foil analysis, polar plots, and 3D wing modeling in one desktop tool for hobbyists and engineers working on aerodynamic design.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 2 GB | 8 GB |
| GPU | OpenGL 2.1 capable | Dedicated GPU with OpenGL 3.0 |
| Storage | 200 MB free | 1 GB free |
| Analysis | Single airfoil polar | Multi-airfoil batch and 3D wing solves |

## Recipes

### Recipe 1: Load an airfoil and run a polar analysis

Compute drag and lift polars for a single foil at a chosen Reynolds number.

1. Open **File > Open** and load a `.dat` airfoil file such as NACA 2412 coordinates.
2. Select the foil in the tree, then open **Analysis > Airfoil direct analysis**.
3. In the XFOIL dialog set Reynolds number, Mach, and the angle-of-attack sweep from -5 to 15 degrees.
4. Click **Analyze** and wait for the polar computation to finish.
5. Open **Polars > Op point** to read Cl, Cd, and Cm at each angle.

**Gotcha:** Convergence warnings in the log mean the sweep pushed past stall; lower the top angle or increase iterations before trusting the polar.

### Recipe 2: Extract a polar plot as an image

Save a computed polar curve for a report or forum post.

1. Run an airfoil polar so the curve exists in the project.
2. Switch to the polar view and select the curve you want to export.
3. Right-click the plot area and choose **Export graph** or use the graph toolbar's save icon.
4. Pick PNG or SVG, name the file, and confirm.
​
**Gotcha:** Only curves currently visible in the plot are exported, so enable the legend entries you need first.

### Recipe 3: Build a 3D wing from the wing design tab

Create a simple wing planform for 3D panel analysis.

1. Open **Wing and plane design** in the object tree and click **New wing**.
2. Set the root chord, span, and sweep in the wing dialog, then add a section for the tip.
3. Assign an airfoil to each section by opening the section dialog and picking your loaded foil.
4. Click **OK** to generate the wing geometry in the 3D view.
5. Define an analysis plane in the **Analysis** tab so the solver has stations to evaluate.

**Gotcha:** A section with no airfoil assigned defaults silently, so verify each section shows the intended foil before running the 3D analysis.

### Recipe 4: Run a 3D wing analysis

Compute spanwise lift distribution and global coefficients for the wing.

1. With the wing built, select the wing object and open **Analysis > 3D analysis**.
2. Choose the angle-of-attack range and the number of spanwise stations.
3. Set the flight speed and air density to match your design point.
4. Click **Analyze**, then review the lift distribution plot and global CL, CD, and CM.

**Gotcha:** Increasing stations raises solve time sharply on large wings; start with 10 to 15 and refine only the areas that look suspicious.

### Recipe 5: Import airfoil coordinates from a file

Bring a CAD or online dataset into Xflr5 for analysis.

1. Open **File > Import** and choose your coordinate file, typically a `.dat` or plain text list.
2. Confirm the separator and the order (upper surface first, trailing edge last) in the import dialog.
3. Name the foil and click **OK** to add it to the project tree.
4. Open **Airfoil > Op point** once to visually check the plotted shape.

**Gotcha:** Coordinates listed clockwise instead of the expected order will plot inside out, so reverse the point order if the shape looks inverted.

### Recipe 6: Save and reopen a project file

Persist foils, wings, and analyses between sessions.

1. Use **File > Save project** and choose a `.xfl` filename.
2. Before closing, confirm the tree shows every foil and wing you intend to keep.
3. Reopen with **File > Open project** and pick the `.xfl` file.
4. Re-run any analysis whose results did not persist.

**Gotcha:** Polar and 3D results are often not stored inside the `.xfl` file, so plan to recompute them after reopening.

## FAQ

### How do I change the Reynolds number for an existing polar?
Select the polar in the tree, reopen the analysis dialog, and enter a new Reynolds value before clicking Analyze again. The previous curve stays until you delete it.

### Why does XFOIL analysis stop converging at high angles?
The solver typically reaches stall separation and cannot converge past it. Reduce the maximum angle of attack or raise the iteration count in the analysis dialog.

### Can I compare two airfoils on the same polar plot?
Load both foils, run a polar for each, then enable both curves in the polar view. Xflr5 overlays them on shared axes for direct visual comparison.

### Where are the wing analysis results stored?
Global coefficients and spanwise distributions are viewable in the analysis tabs but usually not embedded in the project file. Note the values or export plots before closing.

## Notes

Xflr5 is developed by the xflr5 open-source project and builds on XFOIL analysis methods. Windows, OpenGL, and any CAD file formats mentioned are trademarks of their respective owners. Feature layout and file behavior can differ between Xflr5 releases.

<!-- m:24b15c5a20 -->
