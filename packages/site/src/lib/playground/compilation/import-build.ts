import type { BuildResult } from './build.remote';

export type CompiledModule = Extract<BuildResult, { type: 'ok' }>;

// Only import user builds in a disposable worker, never in the page.
export async function importBuild(data: CompiledModule) {
	const urls: string[] = [];
	const url = (part: BlobPart, type = 'text/javascript') => {
		const created = URL.createObjectURL(new Blob([part], { type }));
		urls.push(created);
		return created;
	};
	try {
		const binary = url(data.wasm, 'application/wasm');
		const wasmModule = url(`export default ${JSON.stringify(binary)};`);
		const bundle = url(
			data.bundle.replaceAll(JSON.stringify(data.wasmModuleId), JSON.stringify(wasmModule))
		);
		return await import(/* @vite-ignore */ bundle);
	} finally {
		urls.forEach((created) => URL.revokeObjectURL(created));
	}
}
