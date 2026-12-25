// Use the browser's line breaks and font metrics, including inline code spans.
export function rasterize(text: HTMLElement, canvas: HTMLCanvasElement) {
	const bounds = canvas.getBoundingClientRect();
	const mask = document.createElement('canvas');
	mask.width = canvas.width = canvas.clientWidth;
	mask.height = canvas.height = canvas.clientHeight;
	const ctx = mask.getContext('2d')!;
	ctx.fillStyle = getComputedStyle(canvas).getPropertyValue('--color-paper');
	ctx.fillRect(0, 0, 1, 1);
	const paper = Array.from(ctx.getImageData(0, 0, 1, 1).data.slice(0, 3));
	ctx.clearRect(0, 0, 1, 1);
	for (const path of text.querySelectorAll<SVGPathElement>('svg path')) {
		if (!path.getClientRects().length) continue;
		const transform = path.getScreenCTM();
		if (!transform) continue;
		ctx.save();
		ctx.translate(-bounds.left, -bounds.top);
		ctx.transform(transform.a, transform.b, transform.c, transform.d, transform.e, transform.f);
		ctx.fillStyle = getComputedStyle(path).fill;
		ctx.fill(new Path2D(path.getAttribute('d')!));
		ctx.restore();
	}
	const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT);
	const range = document.createRange();

	for (let node = walker.nextNode(); node; node = walker.nextNode()) {
		const style = getComputedStyle(node.parentElement!);
		ctx.font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
		ctx.letterSpacing = style.letterSpacing === 'normal' ? '0px' : style.letterSpacing;
		ctx.fillStyle = style.color;
		const metrics = ctx.measureText('Hg');
		const baseline = (metrics.fontBoundingBoxAscent - metrics.fontBoundingBoxDescent) / 2;
		// A browser can wrap after a hyphen. Measure each side separately so
		// the mask never uses a bounding box spanning both lines.
		for (const match of node.textContent!.matchAll(/[^\s-]+-?|-+/g)) {
			range.setStart(node, match.index);
			range.setEnd(node, match.index + match[0].length);
			const rect = range.getBoundingClientRect();
			if (!rect.width) continue;
			ctx.fillText(
				match[0],
				rect.left - bounds.left,
				rect.top - bounds.top + rect.height / 2 + baseline
			);
		}
	}
	const { width, height, data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
	return { width, height, data, paper };
}
