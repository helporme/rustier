// Coordinates are measured on the square cabinet illustration. Undo its
// two slopes to obtain a flat front in model space (positive Y up).
export const size = 1254;
// The front mesh and its live DOM screen share a pivot at the cabinet origin.
export type PointerOffset = { x: number; y: number };

export function panelPose(burst: number, pointer: PointerOffset) {
	const t = phase(burst, 0, 0.92);
	const arc = Math.sin(Math.PI * t);
	return {
		x: (-0.393 + pointer.x * 0.012) * t,
		y: (-0.25 + pointer.y * 0.018) * t - arc * 0.085,
		angle: (-0.16 + pointer.x * 0.025) * t - arc * 0.22,
		scale: 1 - 0.47 * t + arc * 0.1
	};
}
export function front(u: number, v: number) {
	return [(u + 0.041 * v - 510) * 1.075, (585 + 0.088 * u - v) * 1.012, 0];
}

export function pose(progress: number) {
	const turn = 1 - progress;
	const yaw = 0.3 * turn;
	const pitch = 0.15 * turn;
	const x = -115 * turn;
	const y = 10;
	// Project three points on the same plane as the mesh. The live DOM
	// stays selectable even while the illustration rotates underneath it.
	function project(u: number, v: number) {
		const [a, b] = front(u, v);
		return [
			size / 2 + x + Math.cos(yaw) * a,
			size / 2 - y - Math.cos(pitch) * b + Math.sin(pitch) * Math.sin(yaw) * a
		];
	}
	const [l, t] = project(0, 0);
	const [a, b] = project(1, 0);
	const [c, d] = project(0, 1);
	const transform = `translate(${(100 * l) / size}%,${(100 * t) / size}%) matrix(${a - l},${b - t},${c - l},${d - t},0,0)`;
	// The contact shadow follows the two feet. Its back edge recedes
	// behind the case as the camera comes level with the screen.
	const left = project(130, 1179);
	const right = project(839, 1249);
	const shadow = `M${left} l${215 * turn} -190 L${right[0] + 195 * turn} ${right[1] - 190} L${right} Z`;
	// Compose the CRT slope with the camera. The editor can then leave the
	// glass without inheriting the cabinet's increasing scale.
	const [sx, sy] = project(0.177 * size, 0.167 * size);
	const [ux, uy] = project(0.177 * size + 1, 0.167 * size + 0.088);
	const [vx, vy] = project(0.177 * size - 0.041, 0.167 * size + 1);
	const screen = {
		left: sx / size,
		top: sy / size,
		a: ux - sx,
		b: uy - sy,
		c: vx - sx,
		d: vy - sy
	};
	return { yaw, pitch, x, y, transform, shadow, screen, project };
}

// Smooth endpoints keep the separate phases reversible during wheel scrubbing.
export function phase(value: number, start: number, end: number) {
	const t = Math.max(0, Math.min(1, (value - start) / (end - start)));
	return t * t * (3 - 2 * t);
}

// Each quadratic segment of the original CRT maps to an edge or corner
// of the expanded editor. Both silhouettes live in a 1254-unit viewBox.
const glass = [
	[233, 175, 0, 0],
	[468, 166, 0.5, 0],
	[767, 224, 1, 0],
	[795, 227, 1, 0],
	[797, 253, 1, 0],
	[803, 467, 1, 0.5],
	[776, 702, 1, 1],
	[774, 735, 1, 1],
	[745, 736, 1, 1],
	[516, 732, 0.5, 1],
	[209, 685, 0, 1],
	[186, 682, 0, 1],
	[185, 656, 0, 1],
	[169, 424, 0, 0.5],
	[201, 211, 0, 0],
	[205, 177, 0, 0],
	[233, 175, 0, 0]
];

export function glassPath(view: ReturnType<typeof pose>, zoom: number, expand: number) {
	return (
		glass
			.map(([u, v, x, y], i) => {
				const [px, py] = view.project(u, v);
				const left = (size * 0.5 + (px - size * 0.5) * zoom) * (1 - expand) + x * size * expand;
				const top = (size * 0.35 + (py - size * 0.35) * zoom) * (1 - expand) + y * size * expand;
				return (i === 0 ? 'M' : i % 2 ? 'Q' : ' ') + left + ' ' + top;
			})
			.join('') + 'Z'
	);
}
