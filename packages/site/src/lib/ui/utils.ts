import { clsx, type ClassValue } from 'clsx';
import { extendTailwindMerge } from 'tailwind-merge';

// Keep custom font sizes and shadows when applying a text or shadow color.
const twMerge = extendTailwindMerge({
	extend: {
		theme: {
			text: [
				'ui',
				'reading',
				'code',
				'line-number',
				'wordmark',
				'wordmark-prominent',
				'hero',
				'heading',
				'action',
				'cover',
				'intro'
			],
			shadow: ['sheet']
		}
	}
});

export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}

export type WithElementRef<T, E extends HTMLElement = HTMLElement> = T & {
	ref?: E | null;
};
