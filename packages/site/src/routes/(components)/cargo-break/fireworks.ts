// Seconds, horizontal position, height above the horizon, radius, colour.
const shells = [
	[0, 0.3, 0.64, 0.18, '--spark-coral'],
	[0.55, 0.72, 0.56, 0.16, '--spark-mint'],
	[1.25, 0.52, 0.76, 0.2, '--cargo-gold'],
	[2.15, 0.17, 0.45, 0.13, '--spark-lilac'],
	[2.4, 0.82, 0.56, 0.14, '--spark-coral'],
	[3.05, 0.39, 0.68, 0.18, '--spark-mint'],
	[3.3, 0.64, 0.44, 0.16, '--spark-lilac'],

	// A sweep across the harbor, then back in the opposite direction.
	[4.4, 0.15, 0.38, 0.12, '--cargo-gold'],
	[4.75, 0.32, 0.62, 0.15, '--spark-coral'],
	[5.1, 0.5, 0.76, 0.19, '--spark-lilac'],
	[5.45, 0.68, 0.62, 0.15, '--spark-coral'],
	[5.8, 0.85, 0.38, 0.12, '--cargo-gold'],
	[6.85, 0.78, 0.68, 0.18, '--spark-mint'],
	[7.25, 0.59, 0.44, 0.14, '--cargo-gold'],
	[7.65, 0.41, 0.44, 0.14, '--cargo-gold'],
	[8.05, 0.22, 0.68, 0.18, '--spark-mint'],
	[8.85, 0.5, 0.66, 0.24, '--spark-coral'],

	// Paired bursts close in on the final gold star.
	[9.9, 0.19, 0.48, 0.15, '--spark-lilac'],
	[10, 0.81, 0.48, 0.15, '--spark-lilac'],
	[10.55, 0.35, 0.72, 0.18, '--cargo-gold'],
	[10.65, 0.65, 0.72, 0.18, '--cargo-gold'],
	[11.35, 0.5, 0.38, 0.16, '--spark-mint'],
	[11.92, 0.16, 0.67, 0.14, '--spark-coral'],
	[11.92, 0.84, 0.67, 0.14, '--spark-coral'],
	[12.28, 0.3, 0.45, 0.17, '--spark-mint'],
	[12.28, 0.7, 0.45, 0.17, '--spark-mint'],
	[12.69, 0.5, 0.69, 0.27, '--cargo-gold']
] as const;
const launch = 0.64;
const lifetime = 1.42;
export const showLength = shells[shells.length - 1][0] + launch + lifetime + 0.25;

export function fireworks(canvas: HTMLCanvasElement) {
	const surface = canvas.getContext('2d');
	if (!surface) return;
	const context = surface;
	const style = getComputedStyle(canvas);
	const white = style.getPropertyValue('--color-on-ink').trim();
	const bursts = shells.map(([start, x, y, radius, token]) => ({
		start,
		x,
		y,
		radius,
		colour: style.getPropertyValue(token).trim()
	}));

	// The reflected bands follow the rendered water, including on short screens.
	const water = canvas.parentElement?.querySelector('#harbor-depth')?.closest('svg');
	let depth = 0;
	const resize = new ResizeObserver(([entry]) => {
		const { width, height } = entry.contentRect;
		const pixel = Math.max(2, Math.round(Math.min(width, height) / 170));
		canvas.width = Math.round(width / pixel);
		canvas.height = Math.round(height / pixel);
		depth = Math.round((water?.getBoundingClientRect().height ?? 0) / pixel);
	});
	resize.observe(canvas);

	function dot(x: number, y: number, colour: string, alpha: number, size = 1) {
		context.globalAlpha = alpha;
		context.fillStyle = colour;
		context.fillRect(Math.round(x), Math.round(y), size, size);
	}

	function draw(seconds: number) {
		const { width, height } = canvas;
		context.clearRect(0, 0, width, height);
		const waterline = height - depth;
		const horizon = Math.round(height * 0.8);
		for (const burst of bursts) {
			const age = seconds - burst.start;
			if (age < 0 || age > launch + lifetime) continue;
			const cx = width * burst.x;
			const cy = horizon * (1 - burst.y);
			const radius = Math.min(width, horizon) * burst.radius;
			if (age < launch) {
				for (let i = 0; i < 9; i++) {
					const t = (age - i * 0.016) / launch;
					dot(
						cx + radius * (1 - t) * 0.45,
						cy + (horizon - cy) * (1 - t) ** 1.6,
						i === 0 ? white : burst.colour,
						1 - i / 9
					);
				}
				continue;
			}

			const t = (age - launch) / lifetime;
			const glow = context.createRadialGradient(cx, cy, 0, cx, cy, radius);
			glow.addColorStop(0, burst.colour);
			glow.addColorStop(1, 'transparent');
			context.globalAlpha = 0.36 * (1 - t) ** 3;
			context.fillStyle = glow;
			context.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);
			// Broken bands of light on the water below each burst.
			context.fillStyle = burst.colour;
			context.globalAlpha = 0.7 * (1 - t);
			for (let j = 0; j < 9; j++) {
				const drift = Math.sin(j * 7.6 + seconds * 5);
				const span = Math.ceil(radius * (0.32 + drift * 0.2));
				context.fillRect(
					Math.round(cx + drift * radius * 0.17 - span / 2),
					waterline + Math.floor(((j + 0.5) * depth) / 9),
					span,
					1
				);
			}
			// Drag slows the outward motion while gravity bends the trails.
			for (let i = 0; i < 42; i++) {
				const angle = (i * Math.PI * 2) / 42 + burst.x;
				const reach = radius * (i % 2 ? 0.62 : 1) * (1 + 0.1 * Math.cos(i * 13.7));
				for (let trail = 0; trail < 4; trail++) {
					const u = Math.max(0, t - trail * 0.027);
					const dist = reach * (1 - (1 - u) ** 4);
					const x = cx + Math.cos(angle) * dist;
					const y = cy + Math.sin(angle) * dist + radius * 0.88 * u * u;
					const fade = Math.min(1, (1 - t) * 2) * (1 - trail / 4);
					const hot = trail === 0 && (i % 3 === 0 || t < 0.08);
					if (hot && i % 2 === 0 && Math.sin(i + 18 * t) > 0.5) {
						dot(x - 1, y, burst.colour, fade);
						dot(x + 1, y, burst.colour, fade);
						dot(x, y - 1, burst.colour, fade);
						dot(x, y + 1, burst.colour, fade);
					}
					dot(x, y, hot ? white : burst.colour, fade, trail === 0 && i % 4 === 0 ? 2 : 1);
				}
			}
		}
	}
	return { draw, destroy: () => resize.disconnect() };
}
