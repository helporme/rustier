use rustier::{Js, JsBuffer, JsError, JsRef, ToJsBuffer, js, utils::array::read_array};

#[derive(Js)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    pub down: bool,
    pub dt: f32,
}

#[derive(Js)]
pub struct TextMask {
    width: u32,
    height: u32,
    data: JsRef,
    paper: [u8; 3],
}

pub struct Dust {
    grains: Vec<Grain>,
    pixels: JsBuffer<u8>,
    width: usize,
    ink: [u8; 3],
    paper: [u8; 3],
}

impl Dust {
    pub fn scatter(&mut self, pointer: Pointer, radius: f32, force: f32) {
        let dt = pointer.dt;
        let drag = (-6.5 * dt).exp();

        for g in &mut self.grains {
            let dx = g.x - pointer.x;
            let dy = g.y - pointer.y;
            let distance = dx * dx + dy * dy;

            if distance < radius * radius {
                let falloff = 1.0 - distance.sqrt() / radius;
                let push = force * falloff * dt / (distance + 4.0).sqrt();
                let spin = g.spin * 4200.0;
                let radial = if pointer.down {
                    -4500.0
                } else {
                    2500.0 + g.speed * 15500.0
                };
                let twist = if pointer.down { 7200.0 + spin } else { spin };
                g.vx += (dx * radial - dy * twist) * push;
                g.vy += (dy * radial + dx * twist) * push;
            } else if g.x == g.home_x && g.y == g.home_y {
                continue;
            }

            // Each grain is tethered to the point on the letter it came from.
            let spring = (34.0 + g.spin * 12.0) * dt;
            g.vx = (g.vx + (g.home_x - g.x) * spring) * drag;
            g.vy = (g.vy + (g.home_y - g.y) * spring) * drag;
            g.x += g.vx * dt;
            g.y += g.vy * dt;

            if (g.x - g.home_x).abs() + (g.y - g.home_y).abs() < 0.3
                && g.vx.abs() + g.vy.abs() < 2.0
            {
                g.x = g.home_x;
                g.y = g.home_y;
                g.vx = 0.0;
                g.vy = 0.0;
            }
        }
    }

    pub fn draw(&mut self, paint: JsRef) -> Result<bool, JsError> {
        // The worker presents the frame only after this exclusive write ends.
        let pixels = unsafe { self.pixels.as_mut_slice() }.as_chunks_mut::<4>().0;
        pixels.fill([0; 4]);
        let height = pixels.len() / self.width;
        let mut moving = false;

        // Accumulate paper coverage, resting ink and airborne ink separately.
        // Transparent pixels leave the browser's native text untouched.
        for g in &self.grains {
            let travel = (g.x - g.home_x).abs() + (g.y - g.home_y).abs();
            let x = g.home_x as usize;
            let y = g.home_y as usize;
            if travel == 0.0 {
                let [_, resting, _, _] = &mut pixels[y * self.width + x];
                *resting = resting.saturating_add(g.alpha);
                continue;
            }
            moving = true;

            // Cover the antialiased edge too, fading back to typeset letters
            // over the last few pixels of the return trip.
            let lift = (travel / 5.0).min(1.0);
            for row in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(self.width - 1) {
                    let [cover, ..] = &mut pixels[row * self.width + col];
                    *cover = (*cover).max((lift * 255.0) as u8);
                }
            }
            if g.x < 0.0 || g.y < 0.0 || g.x >= self.width as f32 || g.y >= height as f32 {
                continue;
            }
            let [_, _, _, dust] = &mut pixels[g.y as usize * self.width + g.x as usize];
            let alpha = g.alpha as f32 + travel.min(48.0) * (1.8 + g.spin);
            *dust = dust.saturating_add((alpha * lift) as u8);
        }

        if !moving {
            return Ok(false);
        }
        for pixel in pixels {
            let [cover, resting, _, dust] = *pixel;
            if cover != 0 {
                let alpha = resting.saturating_add(dust) as u16;
                for (i, channel) in pixel[..3].iter_mut().enumerate() {
                    *channel = ((self.paper[i] as u16 * (255 - alpha) + self.ink[i] as u16 * alpha)
                        / 255) as u8;
                }
                pixel[3] = cover;
            } else if dust > 0 {
                pixel[..3].copy_from_slice(&self.ink);
            }
        }

        let env = paint.env();
        js!(@{paint}(@{&mut self.pixels})).at(env)?;
        Ok(true)
    }

    pub fn new(mask: TextMask, count: u32) -> Result<Self, JsError> {
        let env = mask.data.env();
        let width = mask.width as usize;

        let pixels = mask
            .data
            .with_value(|data| read_array::<u8>(&data, 0..mask.width * mask.height * 4))?;
        let text = pixels.as_chunks::<4>().0;
        let [r, g, b, _] = *text.iter().max_by_key(|p| p[3]).unwrap();

        // Cover every inked pixel when possible, then distribute extra grains by opacity.
        let inked = text.iter().filter(|p| p[3] > 0).count() as u64;
        let base = u64::from(count as u64 >= inked);
        let extra = count as u64 - base * inked;
        let mass = text.iter().map(|p| p[3] as u64).sum::<u64>();

        let mut grains = Vec::with_capacity(count as usize);
        let mut coverage = 0;
        let mut seed = 41_u32;

        for (i, pixel) in text.iter().enumerate() {
            let alpha = pixel[3] as u64;
            if alpha == 0 {
                continue;
            }

            coverage += alpha * extra;
            let n = base + coverage / mass;
            coverage %= mass;

            for j in 0..n {
                let mut random = || {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    // Keep subpixel offsets exactly representable when added to canvas coordinates.
                    (seed >> 24) as f32 / 256.0
                };

                let x = (i % width) as f32 + random();
                let y = (i / width) as f32 + random();

                grains.push(Grain {
                    x,
                    y,
                    home_x: x,
                    home_y: y,
                    vx: 0.0,
                    vy: 0.0,
                    spin: random() * 2.0 - 1.0,
                    speed: random(),
                    alpha: (alpha / n + u64::from(j < alpha % n)) as u8,
                });
            }
        }

        Ok(Self {
            grains,
            pixels: pixels.try_to_js_buffer(env)?,
            width,
            ink: [r, g, b],
            paper: mask.paper,
        })
    }
}

struct Grain {
    x: f32,
    y: f32,
    home_x: f32,
    home_y: f32,
    vx: f32,
    vy: f32,
    spin: f32,
    speed: f32,
    alpha: u8,
}
