# Ray marching 3D fractals

Heather Holtz · CS 116A · Fall 2026 · Option I

![A power-eight Mandelbulb with bronze ridges and blue recesses](images/hero.png)

How much detail appears when the camera moves closer? A power-eight Mandelbulb and a four-level Menger sponge share the camera, rays and PNG film from the Stage 4 Rust ray tracer. The original analytic renderer is still available.

## Run the demo

Use stable Rust with edition 2024 support and Cargo. Run from the directory containing Cargo.toml. The first build needs registry access unless the locked crates are cached. No GPU, model downloads or external renderer are required.

```sh
cargo test --locked
cargo run --release --locked -- bulb 640 2 metal preview.png
```

Open `preview.png` in an image viewer. On macOS, run `open preview.png`. For a quick live change, run `cargo run --release --locked -- sponge 640 2 metal sponge-demo.png`. To reproduce all twelve full-size images, run `sh render.sh` from the repository root. This replaces the PNGs in images/. Use `RAYON_NUM_THREADS=10 sh render.sh` to request the measured thread count.

The arguments in order are view, width, sample grid side, lighting and PNG path. Defaults are `bulb 400 1 metal preview.png`. The output is 4:3. A grid of 1 takes one center sample. Grids 2, 3 and 4 take 4, 9 and 16 jittered samples. The seed depends on pixel and stratum so scheduling does not change the image.

| What to inspect | Files in images/ | What changes |
|---|---|---|
| Sphere control | [analytic](images/analytic.png) → [sphere](images/sphere.png) | Same camera and radius. Stage 4 solves a quadratic. The new renderer marches a signed field. Compare outlines, since shading and display also differ. Use grid 1 and base for analytic. |
| Main comparison | [before](images/before.png) → [hero](images/hero.png) | Same bulb and camera. Gray hard shadows at 1 sample versus colored metal, soft shadows, step shading and 16 samples. |
| Anti-aliasing | [single](images/single.png) → [hero](images/hero.png) | Only the sample grid changes. Inspect the fine rings near the left rim at native scale. |
| Shadows and reflections | [hard](images/hard.png) → [soft](images/soft.png) → [reflective](images/reflective.png) | Nine samples throughout. Inspect the upper recess for shadow falloff, then the highlights from Venice. |
| Camera move | [hero](images/hero.png) → [ridge](images/ridge.png) → [detail](images/detail.png) | The camera approaches a ridge and aims into the opening. Field of view stays at 38 degrees. Each image traces new rays. |
| Hit threshold | [coarse](images/coarse.png) → [detail](images/detail.png) | Same close camera and nine samples. An oversized epsilon rounds the folds and fills gaps. The smaller value resolves thin edges. |
| Second fractal | [sponge](images/sponge.png) | Recursively cut three perpendicular square tunnels from a cube. A ray along the z-axis passes through the center tunnel. The angled camera sees part of the tunnel wall. |

View names are `analytic`, `sphere`, `bulb`, `ridge`, `detail`, `coarse` and `sponge`. Lighting modes are `base`, `hard`, `soft` and `metal`. The separate `earth` command runs the previous assignment.

## How it works

- **Intersections and the refraction lecture.** [main.rs](src/main.rs) dispatches the demo. [camera.rs](src/camera.rs) supplies normalized rays. In [fractal.rs](src/fractal.rs), a radius-two bounding sphere limits the search. Each step advances by 0.85 times the estimated distance. A sample below epsilon counts as a hit. The search stops on exit or after 256 steps. This is iterative surface finding. It does not simulate transmission through glass.
- **Fractal geometry.** Start the orbit at the sample point p. Raise the radius to the eighth power, multiply both spherical angles by eight and add p. Track radial growth with `dr = 8 r^7 dr + 1`, starting at one. On escape beyond radius four, estimate distance with `0.5 r ln(r) / dr`. Treat a nonescaping orbit after 14 iterations as interior. The origin guard avoids division by zero. The sponge instead folds space into cells, subtracts a cross of tunnels, then triples the cell frequency, four times.
- **Normals and texture mapping.** Subtract the field values on opposite sides of each axis and normalize the three differences. The smallest orbit radius selects teal or copper. Sponge color uses the cut level. More march steps darken the ambient term as a cheap approximation to occlusion. Grazing rays can also take many steps.
- **Sampling and distributed ray tracing.** [demo.rs](src/demo.rs) extends Stage 4 diffuse and halfway-vector shading. A shadow ray starts four epsilons off the surface. A blocker before the light gives zero visibility. For a near miss, keep the minimum of one and `5.5 d / t` along the ray. This approximates a penumbra with one shadow ray. It does not integrate a physical area light. Average linear RGB over the strata before Reinhard compression and gamma correction.
- **Image-based lighting.** Reflect the view ray about the normal. Longitude and polar angle select a texel from a floating-point panorama. Tint the reflection and blend toward white at grazing angles. The metal is a stylized single environment lookup with capped highlights. It ignores secondary intersections with the fractal.
- **Limits.** The Mandelbulb estimator is approximate. Damping reduces overshoot without guaranteeing perfect hits. The finite orbit, march and shadow budgets can lose thin geometry. A larger threshold also increases the normal spacing and shadow offset. The coarse view deliberately reproduces this failure.

## Measured cost

Apple M1 Max, CPU release build, 10 Rayon workers, 1440 × 1080, zero triangles, same bulb, camera and metal settings. One timed run per configuration. Wall time includes parallel sample generation, tracing, shading and conversion to output bytes. It excludes compilation, HDR loading, film copy and PNG encoding.

| Grid | Camera rays per pixel | Render time |
|---|---:|---:|
| 1 × 1 | 1 | 1.097 s |
| 4 × 4 | 16 | 14.999 s |

The smoother image cost about 13.7 times as much in this run. [Raw output](timings.txt) includes the other images. The normal threshold is `0.13 × camera-to-target distance / image height`. On the close view this is about 0.000060 in scene units, compared with 0.008 in the failure case.

## References and contributions

1. J. C. Hart, D. J. Sandin and L. H. Kauffman. [Ray Tracing Deterministic 3-D Fractals](https://doi.org/10.1145/74333.74363). SIGGRAPH, 1989, pp. 289–296. Distance estimation for fractal surfaces motivated tracking an orbit and its growth. The paper studies other fractals, including quaternion Julia sets.
2. J. C. Hart. [Sphere tracing: A geometric method for the antialiased ray tracing of implicit surfaces](https://doi.org/10.1007/s003710050084). The Visual Computer 12, 1996, pp. 527–545. The radius of an empty region determines the next step. The sphere control illustrates the exact-distance case.
3. M. Pharr, W. Jakob and G. Humphreys. [Physically Based Rendering, 4th ed., Stratified Sampler](https://pbr-book.org/4ed/Sampling_and_Reconstruction/Stratified_Sampler). MIT Press, 2023. One jittered point per subcell gives broad coverage of each pixel.
4. A. Hadji-Kyriacou and O. Arandjelović. [Raymarching Distance Fields with CUDA](https://doi.org/10.3390/electronics10222730). Electronics 10(22), 2730, 2021. Equation 13 supplies the running minimum for soft shadows. The implementation here runs on the CPU.

## Assets and project materials

[Venice Sunset](https://polyhaven.com/a/venice_sunset) by Greg Zaal, Poly Haven, CC0, from the course IBL exercise. The earlier Earth JPEG comes from the Stage 4 course bundle. All scene parameters are in Rust.

- [Poster PDF](presentation/Poster.pdf) and [editable PowerPoint](presentation/Poster.pptx). Reconstructed from the Canvas preview of the CS 116A template, based on PosterPresentations.com. The original PowerPoint download was blocked. The header uses text in place of the original logo.
- [Talk slides with speaker notes](presentation/Talk.pptx) and [PDF backup](presentation/Talk.pdf). The notes target 2 minutes 55 seconds, including a short live demo.
