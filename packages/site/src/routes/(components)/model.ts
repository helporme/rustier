import {
	BufferGeometry,
	Float32BufferAttribute,
	DoubleSide,
	Mesh,
	MeshBasicMaterial,
	OrthographicCamera,
	Scene,
	SRGBColorSpace,
	TextureLoader,
	WebGLRenderer
} from 'three';
import cabinet from '#lib/assets/terminal.webp';
import { front, pose, size } from './projection';

// Project the original stippled artwork onto the three visible faces.
// The camera never crosses the front normal, so the back can be omitted.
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
	const geometry = new BufferGeometry();
	geometry.setIndex(indices);
	geometry.setAttribute('position', new Float32BufferAttribute(positions, 3));
	geometry.setAttribute('uv', new Float32BufferAttribute(uv, 2));
	return geometry;
}

export async function createModel(canvas: HTMLCanvasElement) {
	const map = await new TextureLoader().loadAsync(cabinet);
	map.colorSpace = SRGBColorSpace;
	const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true });
	const half = size / 2;
	const camera = new OrthographicCamera(-half, half, half, -half, 1, 4000);
	camera.position.z = 2000;
	const scene = new Scene();
	const mesh = new Mesh(
		cabinetGeometry(),
		new MeshBasicMaterial({ map, color: 0xfff7e1, side: DoubleSide })
	);
	scene.add(mesh);
	return {
		draw(view: ReturnType<typeof pose>, pixels: number) {
			if (canvas.width !== pixels || canvas.height !== pixels)
				renderer.setSize(pixels, pixels, false);
			mesh.rotation.set(view.pitch, -view.yaw, 0);
			mesh.position.set(view.x, view.y, 0);
			renderer.render(scene, camera);
		},
		dispose() {
			mesh.geometry.dispose();
			mesh.material.dispose();
			map.dispose();
			renderer.dispose();
		}
	};
}
