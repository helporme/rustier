import {
	BoxGeometry,
	CylinderGeometry,
	Color,
	Group,
	Mesh,
	MeshLambertMaterial,
	HemisphereLight,
	DirectionalLight,
	BufferAttribute,
	Vector3,
	Euler,
	Quaternion,
	BufferGeometry,
	type Scene
} from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { phase, pose, type PointerOffset } from './projection';

type Triple = [number, number, number];
const steel = 0xaaa99f,
	shadow = 0x4c4a43,
	ivory = 0xd8cdb5,
	black = 0x242522;
const copper = 0xc36a31,
	gold = 0xe0b75b,
	pcb = 0x24513c,
	blue = 0x244565;
const quarter = Math.PI / 2;

// Coordinates in the cabinet: glass at z=0, rear at -760, feet at y=-570.
// Merge the fixed components on each assembly, not the entire computer: a
// board with hundreds of pins and traces still takes a single draw call.
export function createHardware(scene: Scene, face: Group, rear: Group) {
	const light = new DirectionalLight(0xfff6e5, 2.4);
	light.position.set(-4, 7, 5);
	scene.add(light, new HemisphereLight(0xfffaf1, 0xb6aca0, 1.9));
	const material = new MeshLambertMaterial({ vertexColors: true });
	const pieces: Mesh[] = [];
	const moving: Array<(t: number, w: number, h: number, pointer: PointerOffset) => void> = [];
	const parts: BufferGeometry[] = [];
	// Most components are rectangular pins and traces. Reuse the topology
	// rather than constructing six subdivided faces for every pin.
	const unitBox = new BoxGeometry();
	function add(geometry: BufferGeometry, color: number, x: number, y: number, z: number) {
		const colors = new Float32Array(geometry.getAttribute('position').count * 3);
		const paint = new Color(color);
		for (let i = 0; i < colors.length; i += 3) paint.toArray(colors, i);
		geometry.setAttribute('color', new BufferAttribute(colors, 3));
		parts.push(geometry.translate(x, y, z));
	}
	function box(
		color: number,
		x: number,
		y: number,
		z: number,
		w: number,
		h: number,
		d: number,
		angle = 0
	) {
		const geometry = new BufferGeometry().copy(unitBox).scale(w, h, d);
		if (angle) geometry.rotateZ(angle);
		add(geometry, color, x, y, z);
	}
	// Axial parts point toward the glass.
	function cylinder(
		color: number,
		x: number,
		y: number,
		z: number,
		r: number,
		depth: number,
		back = r
	) {
		add(new CylinderGeometry(r, back, depth, 24).rotateX(quarter), color, x, y, z);
	}
	function finish(parent: Group | Scene) {
		const mesh = new Mesh(mergeGeometries(parts), material);
		parts.length = 0;
		parent.add(mesh);
		pieces.push(mesh);
		return mesh;
	}
	const view = pose(0);
	const cabinet = new Quaternion().setFromEuler(new Euler(view.pitch, -view.yaw, 0));
	// Mount in cabinet space first, then interpolate to a camera-space pose.
	function assembly(
		origin: Triple,
		rotation: Triple,
		target: Triple,
		turn: Triple,
		start: number,
		scale = 1
	) {
		const mesh = finish(scene);
		const installed = new Vector3(...origin)
			.applyQuaternion(cabinet)
			.add(new Vector3(view.x, view.y, 0));
		const mount = cabinet.clone().multiply(new Quaternion().setFromEuler(new Euler(...rotation)));
		const end = new Quaternion().setFromEuler(new Euler(...turn));
		// Nearer parts travel farther. Ease the offset in with disassembly so
		// mounting points never shift while the machine is still closed.
		const depth = target[2] / 8000;
		moving.push((burst, w, h, pointer) => {
			const t = phase(burst, start, 1);
			const arc = Math.sin(Math.PI * t);
			const spin = Math.sign(target[0]);
			// Curve around the screen's center, with more lift for the smaller parts.
			const travel = t + 0.12 * arc;
			mesh.position
				.set((target[0] + pointer.x * depth) * w, (target[1] - pointer.y * depth) * h, target[2])
				.lerp(installed, 1 - travel);
			mesh.position.x -= arc * target[1] * w * 0.23;
			mesh.position.y += arc * target[0] * h * 0.28;
			mesh.quaternion.slerpQuaternions(mount, end, t);
			mesh.rotateY(spin * arc * (0.48 + depth * 12));
			mesh.rotateZ(spin * t * (target[2] >= 200 ? Math.PI * 2 : 0));
			mesh.scale.setScalar(1 + (scale - 1) * t + arc * (0.15 + depth * 8));
		});
	}

	// Bezel depth, case lining, back wall, rails and ventilation slots.
	box(ivory, 0, -12, -29, 756, 1090, 52);
	finish(face);
	box(ivory, 0, -15, -731, 737, 1080, 26);
	box(ivory, -357, -15, -375, 25, 1080, 700);
	box(ivory, 0, -544, -375, 730, 24, 700);
	box(ivory, 0, 500, -355, 730, 24, 660);
	for (const side of [-1, 1]) {
		box(shadow, side * 339, -482, -376, 12, 24, 650);
		for (let i = 0; i < 12; i++) box(shadow, side * 205, -360 + i * 12, -716, 194, 6, 6);
	}
	finish(rear);

	// CRT funnel behind the glass, deflection coils and neck connector.
	box(black, 0, 0, 0, 612, 493, 58);
	cylinder(shadow, 0, 0, -156, 242, 265, 76);
	cylinder(black, 0, 0, -313, 82, 58, 50);
	for (let i = 0; i < 9; i++) cylinder(copper, 0, 0, -287 - i * 6, 85 - i * 3, 4);
	cylinder(steel, 0, 0, -389, 36, 116);
	cylinder(black, 0, 0, -451, 43, 22);
	for (let i = -2; i <= 2; i++) box(gold, i * 11, 0, -478, 4, 4, 35);
	assembly([-12, 155, -102], [0, 0, 0], [0.41, 0.02, 120], [0.29, -1.24, 0.37], 0.12, 0.62);

	function chip(x: number, y: number, w: number, h: number) {
		box(black, x, y, 18, w, h, 22);
		box(shadow, x, y, 30, w * 0.47, 3, 2);
		for (let i = -w / 2 + 6; i < w / 2; i += 10) box(steel, x + i, y, 10, 4, h + 14, 6);
	}
	function board(w: number, h: number) {
		box(pcb, 0, 0, 0, w, h, 12);
		for (let i = 0; i < 18; i++) {
			box(0x709057, 0, ((i - 9) * h) / 22, 6, w - 25, 2, 1);
			box(gold, i * 10 - w / 2 + 22, -h / 2 + 14, 7, 7, 26, 2);
		}
		for (const x of [-1, 1])
			for (const y of [-1, 1]) cylinder(steel, x * (w / 2 - 16), y * (h / 2 - 16), 8, 7, 4);
	}
	// Horizontal logic board below the floppy drive.
	board(622, 510);
	for (let i = 0; i < 5; i++)
		for (let j = 0; j < 4; j++) chip(-236 + i * 111, -157 + j * 66, 83, 34);
	chip(-152, 135, 229, 56);
	for (let i = 0; i < 5; i++) box(steel, -220 + i * 112, 232, 28, 76, 51, 48);
	for (let i = 0; i < 6; i++) box(copper, 259, -172 + i * 53, 18, 16, 30, 25);
	assembly([0, -471, -361], [-quarter, 0, 0], [-0.42, -0.33, 160], [-0.55, 0.12, 0.49], 0.16, 0.83);

	// Upright power board mounted against the left wall.
	board(398, 638);
	for (let i = 0; i < 4; i++) {
		chip(-86, 221 - 85 * i, 126, 40);
		cylinder(black, 99, 222 - i * 110, 48, 39, 86);
		cylinder(steel, 99, 222 - i * 110, 92, 34, 4);
	}
	box(black, -62, -167, 52, 157, 129, 98);
	box(copper, -62, -167, 60, 106, 144, 99);
	for (let i = 0; i < 5; i++) box(blue, 52 + i * 25, -204, 32, 14, 57, 51);
	assembly(
		[-327, 60, -414],
		[0, quarter, 0],
		[-0.43, -0.065, -120],
		[0.5, -0.35, -0.32],
		0.21,
		0.69
	);

	// Drive, chassis and spindle between the CRT and the logic board.
	box(steel, 0, 0, 0, 560, 432, 66);
	box(shadow, 0, 0, 36, 506, 384, 12);
	cylinder(steel, -30, 0, 52, 160, 20);
	cylinder(black, -30, 0, 66, 67, 13);
	cylinder(steel, -30, 0, 79, 31, 16);
	box(gold, 101, 47, 83, 182, 32, 20, 0.48);
	for (const side of [-1, 1]) box(steel, side * 270, 0, 56, 20, 432, 66);
	box(black, 0, -218, 15, 486, 12, 20);
	assembly(
		[12, -306, -279],
		[-quarter, 0, 0],
		[0.422, -0.36, 180],
		[-0.58, -0.18, -0.36],
		0.12,
		0.8
	);

	for (const side of [-1, 1]) {
		board(242, 68);
		for (let i = 0; i < 5; i++) chip(-92 + i * 46, 7, 36, 25);
		assembly(
			[side * 139, -402, -566],
			[0, 0, 0],
			[side * 0.21, 0.46, 70 + side * 20],
			[0.43, side * 0.37, side * 0.28],
			0.33
		);
		for (const top of [-1, 1]) {
			cylinder(steel, 0, 0, 0, 12, 85);
			cylinder(steel, 0, 0, 45, 24, 16);
			box(black, 0, 0, 54, 30, 4, 3);
			box(black, 0, 0, 54, 4, 30, 3);
			assembly(
				[side * 350, top * 477, -40],
				[0, 0, 0],
				[side * 0.32, top * 0.45, 260 + side * 40 + top * 20],
				[top * 0.95, side * 0.8, 0.52],
				0.08,
				1.28
			);
		}
	}
	return {
		update(burst: number, w: number, h: number, visible: boolean, pointer: PointerOffset) {
			for (const mesh of pieces) mesh.visible = visible;
			if (visible) for (const move of moving) move(burst, w, h, pointer);
		},
		dispose() {
			for (const mesh of pieces) mesh.geometry.dispose();
			material.dispose();
		}
	};
}
