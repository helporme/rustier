import harness from '../../../../rustier/tests/showcase/bench.js?raw';
import rustier from '../../../../rustier/tests/showcase/rustier.js?raw';
import bindings from '../../../../rustier/tests/showcase/lib.rs?raw';

// Each fixture is created outside the timed loop. Show it separately from
// the measured call, including the ordinary array used to build `floats`.
const cases = {
	small: ['sum', 'small'],
	large: ['sum', 'large'],
	floats: ['typed', 'large', 'floats'],
	block: ['typed', 'block'],
	point: ['point', 'point'],
	points: ['points', 'points'],
	ascii: ['echo', 'ascii'],
	increment: ['invoke', 'increment'],
	add: ['add']
} as const;

type Scenario = keyof typeof cases;
type Binding = 'Rustier' | 'Neon' | 'napi-rs' | 'wasm-bindgen';
const lines = harness.split('\n');

const cfg = {
	Neon: 'feature = "neon"',
	'napi-rs': 'feature = "node"',
	'wasm-bindgen': 'target_os = "unknown"'
};

// The showcase keeps one top-level item per block. Select the same cfg
// branch as Cargo and include helper functions used by the point cases.
function implementation(name: string, binding: Binding) {
	if (binding === 'Rustier') {
		const code = rustier.match(new RegExp('^export const ' + name + ' = [^`]*`[^`]*`', 'm'));
		if (!code) throw new Error(`Missing Rustier benchmark: ${name}`);
		return code[0];
	}
	const items = bindings
		.split(/\n\n+/)
		.filter((block) => !block.includes('#[cfg(') || block.includes(`#[cfg(${cfg[binding]})]`));
	const names = [];
	if (binding === 'wasm-bindgen' && ['sum', 'point', 'points', 'invoke'].includes(name)) {
		names.push('number');
	}
	if (name === 'points' || name === 'point') {
		names.push('Point');
		if (binding === 'wasm-bindgen') names.push('JsPoint');
		if (binding !== 'napi-rs') names.push('decode');
		if (name === 'points') names.push('checksum');
	}
	names.push(name);
	return names
		.map((key) => {
			const item = items.find(
				(block) =>
					block.includes(`fn ${key}(`) ||
					block.includes(`struct ${key} {`) ||
					block.includes(`type ${key};`)
			);
			if (!item) throw new Error(`Missing ${binding} benchmark: ${key}`);
			return item.replace(/^\/\/.*\n/gm, '').trim();
		})
		.join('\n\n');
}

export function benchmarkSource(scenario: Scenario, binding: Binding) {
	const [name, ...inputs] = cases[scenario];
	const setup = inputs.map((key) => lines.find((line) => line.startsWith(`const ${key} = `)));
	const call = lines.find(
		(line) =>
			line.includes(`=> ${name}(${scenario})`) ||
			(name === 'add' && line.includes('=> add(')) ||
			line.includes(`=> convert(${scenario})`)
	);
	if (!call || setup.includes(undefined)) throw new Error(`Missing benchmark: ${scenario}`);
	return {
		input: [...setup, call.slice(call.indexOf('({'), call.lastIndexOf(')') + 1)].join('\n\n'),
		code: implementation(name, binding)
	};
}
