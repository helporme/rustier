<script lang="ts">
	import type { Article } from '../catalog';

	let { headings }: Pick<Article, 'headings'> = $props();
	let active = $state('');

	function track() {
		const elements = headings.flatMap(({ id }) => document.getElementById(id) ?? []);
		if (!elements.length) return;
		function update() {
			// Use the browser's own anchor landing line, not a second toolbar offset.
			const line = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) + 2;
			const atEnd =
				Math.ceil(window.scrollY + window.innerHeight) >= document.documentElement.scrollHeight;
			const target = elements.find((el) => '#' + el.id === location.hash);
			// Near the footer several headings can share the last possible scroll position.
			if (atEnd && target && target.getBoundingClientRect().top >= line - 4) active = target.id;
			else if (atEnd && window.scrollY > 0) active = elements[elements.length - 1].id;
			else
				active = (elements.findLast((el) => el.getBoundingClientRect().top <= line) ?? elements[0])
					.id;
		}
		update();
		window.addEventListener('scroll', update, { passive: true });
		window.addEventListener('resize', update);
		window.addEventListener('hashchange', update);
		return () => {
			window.removeEventListener('scroll', update);
			window.removeEventListener('resize', update);
			window.removeEventListener('hashchange', update);
		};
	}
</script>

<nav aria-label="On this page" {@attach track}>
	<p class="py-1.5 text-sm font-semibold">On this page</p>
	<ul class="mt-1">
		{#each headings as heading (heading.id)}
			<li>
				<a
					href={'#' + heading.id}
					aria-current={active === heading.id ? 'location' : undefined}
					class={[
						'block border-l-2 px-3 py-1.5 text-sm leading-snug',
						active === heading.id
							? 'border-signal font-semibold text-key'
							: 'border-print/15 text-print/75 hover:text-key hover:underline'
					]}>{heading.text}</a
				>
			</li>
		{/each}
	</ul>
</nav>
