import { onNavigate } from '$app/navigation';
import type { RouteId } from '$app/types';

function headerArea(id: RouteId | null | undefined) {
	if (id === '/' || id === '/playground/[[slug]]') return id;
	if (id === '/docs' || id?.startsWith('/docs/')) return '/docs';
}

export function setupPageTransitions() {
	onNavigate((navigation) => {
		const source = headerArea(navigation.from?.route.id);
		const destination = headerArea(navigation.to?.route.id);

		if (
			!source ||
			!destination ||
			source === destination ||
			!document.startViewTransition ||
			window.matchMedia('(prefers-reduced-motion: reduce)').matches
		) {
			return;
		}

		return new Promise<void>((resume) => {
			const book =
				source === '/' &&
				navigation.to?.route.id === '/docs' &&
				document.querySelector('.book.opening');
			if (book) document.documentElement.classList.add('opening-manual');
			const cleanup = () => {
				if (book) document.documentElement.classList.remove('opening-manual');
			};
			try {
				const transition = document.startViewTransition(async () => {
					resume();
					await navigation.complete;
				});
				// A failed or interrupted transition must not block navigation.
				void transition.finished.catch(resume).finally(cleanup);
			} catch {
				cleanup();
				resume();
			}
		});
	});
}
