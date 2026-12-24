import {
	BufferGeometry,
	Float32BufferAttribute,
	DoubleSide,
	Group,
	Mesh,
	MeshBasicMaterial,
	OrthographicCamera,
	Scene,
	SRGBColorSpace,
	TextureLoader,
	Vector3,
	WebGLRenderer
} from 'three';
import cabinet from '#lib/assets/terminal.webp';
import { front, pose, size, panelPose, phase, type PointerOffset } from './projection';
import { createHardware } from './hardware';

// The front bezel separates from the top and right side of the enclosure.
function cabinetGeometry() {
	const positions: number[] = [],
		uv: number[] = [],
		indices: number[] = [];
	function point(u: number, v: number, xyz = front(u, v)) {
		positions.push(...xyz);
		uv.push(u / size, 1 - v / size);
		return uv.length / 2 - 1;
	}
	function face(center: number, edge: number[]) {
		edge.forEach((p, i) => indices.push(center, p, edge[(i + 1) % edge.length]));
	}
	const tl = point(173, 55),
		top = point(854, 121),
		tr = point(874, 129),
		edge = point(883, 146),
		br = point(839, 1249);
	const rearLeft = point(380, 5, [-339, 503, -605]);
	const rearRight = point(1088, 69, [377, 504, -605]);
	face(point(480, 600), [
		tl,
		top,
		tr,
		edge,
		br,
		point(130, 1179),
		point(124, 1174),
		point(124, 1039),
		point(105, 1034),
		point(101, 1021),
		point(135, 147),
		point(146, 80),
		point(154, 66)
	]);
	const split = indices.length;
	face(point(635, 62, [0, 534, -310]), [tl, rearLeft, rearRight, tr, top]);
	face(point(991, 617, [397, 0, -410]), [
		edge,
		tr,
		rearRight,
		point(1097, 81, [383, 492, -631]),
		point(1140, 193, [385, 375, -800]),
		point(1134, 1024, [375, -557, -800]),
		point(1128, 1034, [375, -566, -790]),
		br
	]);
	function surface(index: number[]) {
		const geometry = new BufferGeometry();
		geometry.setIndex(index);
		geometry.setAttribute('position', new Float32BufferAttribute(positions, 3));
		geometry.setAttribute('uv', new Float32BufferAttribute(uv, 2));
		return geometry;
	}
	return [surface(indices.slice(0, split)), surface(indices.slice(split))];
}

export async function createModel(canvas: HTMLCanvasElement) {
	const map = await new TextureLoader().loadAsync(cabinet);
	map.colorSpace = SRGBColorSpace;
	const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true });
	// A direct link to an editor skips the hero draw. Upload the cabinet
	// with its loader rather than stalling the first scroll into the model.
	renderer.initTexture(map);
	const half = size / 2;
	const camera = new OrthographicCamera(-half, half, half, -half, 1, 4000);
	camera.position.z = 2000;
	const scene = new Scene();
	const normal = new Vector3(0, 0, 1);
	const material = new MeshBasicMaterial({
		map,
		color: 0xfff7e1,
		side: DoubleSide,
		alphaTest: 0.4
	});
	const [bezel, shell] = cabinetGeometry().map((geometry) => new Mesh(geometry, material));
	const face = new Group();
	const rear = new Group();
	face.add(bezel);
	rear.add(shell);
	scene.add(face, rear);
	let hardware: ReturnType<typeof createHardware> | undefined;
	return {
		draw(
			view: ReturnType<typeof pose>,
			width: number,
			burst: number,
			vw: number,
			vh: number,
			wide: boolean,
			showHardware: boolean,
			pointer: PointerOffset
		) {
			// Expand the frustum, not the model. Bound the total fill cost on HiDPI screens.
			const w = wide ? vw : width;
			const h = wide ? vh : width;
			const ratio = Math.min(window.devicePixelRatio, Math.sqrt(2_000_000 / (w * h)));
			const px = Math.round(w * ratio),
				py = Math.round(h * ratio);
			if (canvas.width !== px || canvas.height !== py) renderer.setSize(px, py, false);
			if (wide && !showHardware) return;
			const spanX = (size * w) / width,
				spanY = (size * h) / width;
			camera.left = -spanX / 2;
			camera.right = spanX / 2;
			camera.top = spanY / 2;
			camera.bottom = -spanY / 2;
			camera.updateProjectionMatrix();

			// Apply the same projected rotation to the casing and the DOM glass.
			const panel = panelPose(burst, pointer);
			face.rotation.set(view.pitch, -view.yaw, -panel.angle, 'ZXY');
			face.scale.setScalar(panel.scale);
			face.position
				.set(view.x, view.y, 0)
				.applyAxisAngle(normal, -panel.angle)
				.multiplyScalar(panel.scale);
			face.position.x += panel.x * spanX;
			face.position.y -= panel.y * spanY;
			face.position.z = 420 * burst;
			const open = phase(burst, 0, 0.84);
			const swing = Math.sin(Math.PI * open);
			rear.rotation.set(
				view.pitch - 0.27 * open,
				-view.yaw + 0.79 * open + swing * 0.48,
				-0.24 * open
			);
			rear.position.set(
				view.x + spanX * (0.435 - pointer.x * 0.008) * open,
				view.y + spanY * ((0.26 + pointer.y * 0.012) * open - 0.065 * swing),
				-350 * open
			);
			rear.scale.setScalar(1 - 0.42 * open);
			// Render the assembled internals once behind the config editor so
			// allocation, shader compilation and buffer uploads precede the split.
			if (showHardware && !hardware) hardware = createHardware(scene, face, rear);
			hardware?.update(burst, spanX, spanY, showHardware, pointer);
			renderer.render(scene, camera);
		},
		dispose() {
			hardware?.dispose();
			bezel.geometry.dispose();
			shell.geometry.dispose();
			material.dispose();
			map.dispose();
			renderer.dispose();
		}
	};
}
