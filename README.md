<h1 align="center">Maptek Vulcan - 3D Geological Modelling and Mine Planning for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Maptek Vulcan - block modelling, pit design, reserve estimation, mine planning</i></p>

<p align="center"><img src="./assets/cover.png" alt="Maptek Vulcan on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Windows Setup Button</h2>

<p align="center">
  <a href="https://gsoto2005.github.io/maptek-vulcan/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Maptek Vulcan
​
Maptek Vulcan is a desktop 3D geological modelling and mine planning suite from Maptek, built for mining engineers and geologists working across exploration, resource estimation, and open pit or underground design on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | OpenGL 4.3 capable, 4 GB VRAM | Dedicated workstation GPU, 8 GB VRAM |
| Storage | 50 GB free on SSD | 500 GB NVMe SSD |
| Licensing | Network licence server reachable | Redundant licence server on LAN |

## Recipes

### Recipe 1: Import a drillhole database and validate the collar table

Load assay and survey data so it can feed a geological model.

1. Open **File > Import > Drillholes** and select your ODBC source or CSV collar, survey, and assay files.
2. Map each column to the Vulcan drillhole fields (BHID, EAST, NORTH, RL, FROM, TO) in the import wizard.
3. Run **Drillhole > Validate** to flag duplicate intervals, missing surveys, and overlapping FROM/TO ranges.
4. Save the corrected database to your project folder as a `.dm` drillhole file.

**Gotcha:** Collar coordinates in feet against a metre-based project grid will silently shift every hole, so confirm units before validating.

### Recipe 2: Build a solid geological wireframe from interpreted sections

Turn digitised section strings into a closed 3D volume for modelling.

1. Open **Design > Section** and load the cross-sections with your digitised lithology strings.
2. Use **Modelling > Triangulation > Link Strings** to join corresponding strings across sections.
3. Run **Triangulation > Check** for self-intersections, gaps, and inverted normals.
4. Use **Triangulation > Solid** to close the surface into a watertight solid, then tag it by lithology code.
​
**Gotcha:** Strings digitised in inconsistent directions produce twisted triangles, so verify the point ordering on each section before linking.

### Recipe 3: Create a block model and estimate grades
​
Set up the model grid and populate it with an estimation run.

1. Open **Block Model > New** and define origin, extents, parent cell size, and sub-blocking rules.
2. Assign attributes (grade fields, lithology, density) and set their data types.
3. Run **Block Model > Estimation > Ordinary Kriging**, selecting the variogram model and search ellipsoid.
4. Review the estimate with **Block Model > Statistics** and check for unestimated blocks.

**Gotcha:** Parent cell size must be at least half the minimum sample spacing, otherwise narrow veins get smeared across cells.

### Recipe 4: Design an open pit with ramps and benches

Lay out a pit shell with haulage access for a feasibility study.

1. Open **Open Pit > Pit Design** and set bench height, face angle, and berm width parameters.
2. Create the pit outline from **Pit Design > Create Outline** using the Lerchs-Grossmann shell as a guide.
3. Add ramps with **Pit Design > Ramp > Add**, setting gradient, width, and turn radius.
4. Run **Pit Design > Validate** to check ramp continuity and minimum mining width.

**Gotcha:** A ramp gradient steeper than your haul truck's rated grade will pass geometry checks but fail the haulage study later.

### Recipe 5: Generate a reserve report and pit optimisation

Produce tonnage and grade summaries for reporting.

1. Open **Block Model > Report > Reserves** and select the pit design solid as the reporting boundary.
2. Choose the grade fields, density field, and cut-off grade for the report.
3. Set the report destination and run the calculation to generate a `.csv` summary.
4. Cross-check totals against **Block Model > Statistics** for the same region.

**Gotcha:** If the density attribute was never populated, reserve tonnages drop to zero without an error message.

### Recipe 6: Export a pit design to DXF for a surveyor

Hand geometry off to another team without losing coordinates.

1. Open **File > Export > DXF** and select the pit design triangulation and strings.
2. Confirm the project coordinate system and units in the export dialog.
3. Set the DXF version to match the receiving software, then export to a shared folder.
4. Re-import the DXF into a scratch project to confirm geometry and coordinates match.

**Gotcha:** Exporting in local grid rather than the project datum produces a file that looks correct but sits kilometres off when merged.

## FAQ

### How does Vulcan handle sub-blocked block models?

Parent cells subdivide down to a defined minimum size around wireframes and grade boundaries, so the model stays efficient while following geological contacts closely.

### Can I run Vulcan against a network licence server?

Yes, Vulcan uses a licence server on the LAN. Point the client at the server host in the licence configuration and confirm the port is open on the firewall.

### What file formats does Vulcan import for drillhole data?

Vulcan reads ODBC databases, CSV, and native `.dm` drillhole files, along with many third-party formats such as Datamine and Surpac exports.

### Why does my triangulation fail the solid check?

Open boundaries, self-intersections, or duplicate points prevent the surface from closing. Run the triangulation check, repair flagged triangles, and retry the solid creation.

## Notes

Maptek Vulcan is a commercial product of Maptek Pty Ltd. Windows and Windows 11 are trademarks of Microsoft Corporation. All other product names belong to their respective owners.

<!-- m:00339b50ad -->

