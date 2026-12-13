# Assets and level files

## Import assets

**Import** adds a reusable library entry and places an instance in the scene. The level stores the source bytes once per library entry. A saved level can reopen without access to the original files. The editor also accepts dropped level JSON files.

- **OBJ** supports triangle and polygon faces and optional RGB vertex colors.
- **GLB** supports static triangles from the default scene, embedded geometry, node transforms, base color factors, and vertex colors.
- **PNG** becomes an upright cutout sprite with transparent pixels skipped and adjacent equal pixels merged. Use images up to 256 × 256. Alpha below 128 is transparent.

Meshes are grounded, centered, normalized to a longest dimension of two units, and flat-shaded. External material files, texture maps, skeletal animation, and compressed geometry are unsupported. Each import is limited to 16 MiB and 300,000 triangles. Levels support 10,000 objects, 256 library imports, and up to 64 MiB of JSON.

## Share a level

Save with **Ctrl+S**. MiniEngine writes a versioned JSON scene with the terrain, objects, scripts, and embedded asset bytes. To play it on another machine, provide the level file and a MiniEngine executable built for that machine. Launch the executable with the following arguments.

~~~text
miniengine --play "My Level.mini.json"
~~~

You can also [bundle the level](development.md#bundle-a-level) in the executable. Use **File → Open** or pass `--open` to continue editing. MiniEngine keeps up to 64 undo states while editing and writes a temporary file before replacing a saved level.
