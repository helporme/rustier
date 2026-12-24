import { clsx, type ClassValue } from 'clsx';
import { extendTailwindMerge } from 'tailwind-merge';

// Keep custom font sizes when applying a text color.
const twMerge = extendTailwindMerge({
	extend: {
		theme: {
			text: [
				'ui',
				'reading',
				'code',
				'line-number',
				'wordmark',
				'heading',
				'action',
				'cover',
				'intro'
			]
		}
	}
});

export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}

export type WithElementRef<T, E extends HTMLElement = HTMLElement> = T & {
	ref?: E | null;
};
