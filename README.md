# Soft Shadows and Depth of Field Using Distributed Ray Tracing

**Author:** Shantall Cabrejo  
**Course:** CS 116A – Computer Graphics  
**Instructor:** Professor Kevin Smith  
**Project:** D – Distributed Ray Tracing

## Course Lectures and Implementation

This project extends my Rust ray tracer using Sampling, Distributed Ray Tracing, Meshes, and Mesh Rendering.

| Technique | Implementation |
|---|---|
| Jittered supersampling | `src/render.rs` |
| Rectangular area lights and soft shadows | `src/light.rs`, `src/render.rs` |
| Thin-lens camera and depth of field | `src/camera.rs` |
| Polygonal mesh | `src/polymesh.rs` |
| Scene and rendering settings | `src/main.rs` |

## Build and Run

Rust and Cargo are required.

```bash
git clone https://github.com/ShantallCabrejo/CS116A-FinalProject.git
cd CS116A-FinalProject
cargo build --release
cargo run --release -- hero
```

Run the tests:

```bash
cargo test
```

All 16 unit tests passed, including tests for jittered supersampling, area-light sampling, and thin-lens ray convergence.

## Reproducing the Final Images

Run the following commands from the project directory:

```bash
cargo run --release -- before
cargo run --release -- supersampling
cargo run --release -- soft_shadows
cargo run --release -- hero
```

| Image | Supersampling | Soft Shadows | Depth of Field |
|---|---|---|---|
| `hero_before.png` | Off | Off | Off |
| `hero_supersampling.png` | On | Off | Off |
| `hero_soft_shadows.png` | On | On | Off |
| `hero.png` | On | On | On |

## Final Hero Image

![Final Hero](hero.png)

## Noise Versus Samples

| 1 Sample | 16 Samples | 64 Samples |
|---|---|---|
| ![](shadowsamples1.png) | ![](shadowsamples16.png) | ![](shadowsamples64.png) |

The known artifact is sampling noise caused by a low number of area-light samples. Increasing the number of samples reduces noise and produces smoother shadows.

To reproduce this comparison, use the original three-sphere scene:

```bash
git worktree add --detach ../shadow-comparison 1295e58
cd ../shadow-comparison
```

In `src/main.rs`, change the area-light sample count to 1, 16, or 64 and update the output filename accordingly.

```bash
cargo run --release
```

Return to the main project directory afterward.

## Movable Focus Plane

| Near Focus | Middle Focus | Far Focus |
|---|---|---|
| ![](focusred.png) | ![](focusblue.png) | ![](focusgreen.png) |

To reproduce the focus comparison:

```bash
git worktree add --detach ../focus-comparison fa45069
cd ../focus-comparison
```

In `src/main.rs`, adjust the focus distance in `with_depth_of_field()` and update the output filename.

| Focus | Focus Distance |
|---|---:|
| Red | 6.1 |
| Blue | 8.1 |
| Green | 10.1 |

```bash
cargo run --release
```

The historical commits preserve the final settings of each experiment. The intermediate values describe how to recreate the comparisons. Random sampling may cause slight differences between renders.

## Assets

All scene geometry and rendered images were created using my Rust ray tracer. No external models or textures are required.

## Academic References

1. Cook, R. L., Porter, T., & Carpenter, L. (1984). Distributed ray tracing. ACM SIGGRAPH Computer Graphics, 18(3), 137–145.
   https://doi.org/10.1145/964965.808590

   Used as the foundation for distributed ray sampling, soft shadows, and depth of field.

2. Cook, R. L. (1986). Stochastic sampling in computer graphics. ACM Transactions on Graphics, 5(1), 51–72.
   https://doi.org/10.1145/7529.8927

   Used to understand randomized sampling, anti-aliasing, and sampling noise.

3. Pharr, M., Jakob, W., & Humphreys, G. (2023). Physically Based Rendering: From Theory to Implementation (4th ed.). MIT Press.
   https://pbr-book.org/4ed/

   Used to understand sampling and thin-lens camera models.

## Final Project Poster

- [Poster PDF](FinalProjectPoster.pdf)
- [Editable PowerPoint](FinalProjectPoster.pptx)

## Demonstration Video

[Watch my final project demonstration](https://drive.google.com/file/d/1vEcfrwW7isZ7dWGAarPDEYlFqgPKVOK0/view?usp=sharing)
