import { SvelteSet } from 'svelte/reactivity';
import { fireworks, showLength } from './fireworks';

// Seconds from the last miss. Let the ball settle, then hold the pose after the toss.
export const paddleToss = { delay: 1.05, duration: 0.85, pause: 1.2 };

// The pixel lettering doubles as the level's collision map.
const four = ['..##.', '.###.', '##.#.', '#..#.', '#R##J', '...#.', '...#.'];
const zero = ['.###.', '##.##', '#...#', 'J...R', '#...#', '##.##', '.###.'];
export const columns = 17;
export const rows = four.length;
export const cargo = four.flatMap((row, y) =>
	[...(row + '.' + zero[y] + '.' + row)].flatMap((mark, x) =>
		mark === '.' ? [] : [{ x, y, mark }]
	)
);

// Build from the bottom up with a short stagger across each row.
const rebuild = cargo
	.map(({ x, y }, index) => ({ index, at: (rows - 1 - y) * 0.145 + x * 0.022 }))
	.sort((a, b) => a.at - b.at);

type Phase =
	| 'ready'
	| 'playing'
	| 'serving'
	| 'falling'
	| 'collecting'
	| 'lifting'
	| 'leaving'
	| 'fireworks'
	| 'returning'
	| 'crane'
	| 'gone';
const clamp = (value: number, min: number, max: number) => Math.max(min, Math.min(max, value));

function touches(
	x: number,
	y: number,
	radius: number,
	left: number,
	top: number,
	right: number,
	bottom: number
) {
	const dx = x - clamp(x, left, right);
	const dy = y - clamp(y, top, bottom);
	return dx * dx + dy * dy <= radius * radius;
}

export class CargoBreak {
	phase = $state<Phase>('ready');
	lives = $state(3);
	cleared = new SvelteSet<number>();
	paddle = $state(0);
	x = $state(0);
	y = $state(0);
	spin = $state(0);
	bounces = $state(0);
	elapsed = $state(0);
	walking = $state(false);
	plankOrigin = $state(0);
	reducedMotion = $state(false);

	get celebrating() {
		return this.lives > 0 && !this.active && this.phase !== 'ready' && this.phase !== 'returning';
	}

	get inBackground() {
		return this.phase === 'fireworks' || this.phase === 'crane' || this.phase === 'gone';
	}

	impacts = $state<{ x: number; y: number }[]>([]);

	get active() {
		return this.phase === 'playing' || this.phase === 'serving';
	}

	#display: ReturnType<typeof fireworks>;
	sky = (node: HTMLCanvasElement) => {
		const display = fireworks(node);
		this.#display = display;
		return () => {
			display?.destroy();
			this.#display = undefined;
		};
	};

	#court!: HTMLElement;
	#width = 0;
	#floor = 0;
	#ground = 0;
	#radius = 0;
	#half = 0;
	#left = 0;
	#top = 0;
	#cellW = 0;
	#cellH = 0;
	#broken = new SvelteSet<HTMLElement>();
	#previousX = 0;
	#lastMove = 0;
	#nextBlock = 0;
	#targets: { node: HTMLElement; rect: DOMRect }[] = [];
	#vx = 0;
	#vy = 0;
	#timer = 0;
	#exit = 1;
	#leftKey = false;
	#rightKey = false;
	#lastTime = 0;
	#frame = 0;

	attach = (court: HTMLElement) => {
		this.#court = court;
		const observer = new ResizeObserver(() => {
			if (this.phase !== 'ready' && this.phase !== 'gone') this.#measure();
		});
		observer.observe(court);
		observer.observe(court.querySelector('[data-cargo]')!);
		observer.observe(court.querySelector('header')!);
		return () => {
			observer.disconnect();
			cancelAnimationFrame(this.#frame);
		};
	};

	#measure() {
		const rect = this.#court.getBoundingClientRect();
		const stack = this.#court.querySelector('[data-cargo]')!.getBoundingClientRect();
		const paddle = this.#court.querySelector('[data-paddle]')!.getBoundingClientRect();
		this.#radius = this.#court.querySelector<HTMLElement>('[data-ball]')!.offsetWidth / 2;
		this.#half = paddle.width / 2;
		this.#left = stack.left - rect.left;
		this.#top = stack.top - rect.top;
		this.#cellW = stack.width / columns;
		this.#cellH = stack.height / rows;
		this.#targets = Array.from(
			this.#court.querySelectorAll<HTMLElement>('header a, header button, [data-home]'),
			(node) => {
				const box = node.getBoundingClientRect();
				return {
					node,
					rect: new DOMRect(box.left - rect.left, box.top - rect.top, box.width, box.height)
				};
			}
		).filter(({ node, rect }) => !node.inert && rect.width && rect.height);
		const floor = paddle.top - rect.top;
		if (this.#width) {
			this.x *= rect.width / this.#width;
			this.paddle *= rect.width / this.#width;
			this.y *= floor / this.#floor;
		}
		this.#width = rect.width;
		this.#floor = floor;
		this.#ground = paddle.bottom - rect.top;
		if (this.active) {
			this.#steer(this.paddle);
			this.x = clamp(this.x, this.#radius, this.#width - this.#radius);
			this.y = clamp(this.y, this.#radius, this.#floor - this.#radius);
		}
	}

	play = () => {
		if (this.phase !== 'ready') return;
		this.#measure();
		this.reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		this.#previousX = this.paddle = this.#width / 2;
		this.#serve();
		this.#lastTime = performance.now();
		this.#frame = requestAnimationFrame(this.#tick);
	};

	#serve() {
		this.phase = 'playing';
		this.x = this.paddle;
		this.y = this.#floor - this.#radius;
		// In landscape the sign sits off-centre. Serve toward it from
		// the open side of the screen, including after a missed ball.
		const span = this.#cellW * columns;
		const dx = this.#left + span / 2 - this.x;
		const angle =
			Math.abs(dx) > span / 2
				? Math.atan2(dx, this.y - this.#top - (this.#cellH * rows) / 2)
				: this.#leftKey || this.paddle > this.#width / 2
					? -0.33
					: 0.33;
		this.#vx = Math.sin(angle);
		this.#vy = -Math.cos(angle);
	}

	releaseKeys = () => {
		this.#leftKey = this.#rightKey = false;
	};

	key = (event: KeyboardEvent) => {
		if (event.ctrlKey || event.altKey || event.metaKey || (this.phase !== 'ready' && !this.active))
			return;
		const down = event.type === 'keydown';
		const key = event.key.toLowerCase();
		if (key === 'arrowleft' || key === 'a') this.#leftKey = down;
		else if (key === 'arrowright' || key === 'd') this.#rightKey = down;
		else if (key !== 'arrowup' && key !== 'arrowdown') return;
		event.preventDefault();
		if (down && !event.repeat) this.play();
	};

	move = (event: PointerEvent) => {
		if (!this.active || !event.isPrimary) return;
		this.#steer(event.clientX - this.#court.getBoundingClientRect().left);
	};

	#steer(x: number) {
		this.paddle = clamp(x, this.#half, this.#width - this.#half);
	}

	get #animating() {
		return this.phase !== 'gone' && this.phase !== 'ready';
	}

	#tick = (now: number) => {
		let dt = clamp((now - this.#lastTime) / 1000, 0, 0.05);
		this.#lastTime = now;
		// Substep so even the thinnest row on a phone can't be skipped.
		while (dt > 0 && this.#animating) {
			const step = Math.min(dt, 1 / 120);
			this.#step(step);
			dt -= step;
		}
		if (Math.abs(this.#previousX - this.paddle) > 0.5) this.#lastMove = now;
		if (this.celebrating && !this.reducedMotion) this.#display?.draw(this.elapsed);
		this.#previousX = this.paddle;
		this.walking = this.#animating && now - this.#lastMove < 90;
		if (this.#animating) this.#frame = requestAnimationFrame(this.#tick);
	};

	#step(dt: number) {
		if (!this.active) {
			this.#finish(dt);
			return;
		}
		const direction = Number(this.#rightKey) - Number(this.#leftKey);
		if (direction) this.#steer(this.paddle + direction * Math.max(460, this.#width) * dt);

		if (this.phase === 'serving') {
			this.#timer -= dt;
			this.x = this.paddle;
			this.y = this.#floor - this.#radius;
			if (this.#timer <= 0) this.#serve();
			return;
		}
		const speed =
			clamp(this.#floor * 0.72, 260, 490) * (1 + (0.35 * this.cleared.size) / cargo.length);
		const distance = speed * dt;
		const r = this.#radius;
		const lastX = this.x;
		const lastY = this.y;
		this.x += distance * this.#vx;
		this.y += distance * this.#vy;
		this.spin += Math.sign(this.#vx) * distance * 1.2;
		if (this.x < r || this.x > this.#width - r) {
			this.#vx *= -1;
			this.x = clamp(this.x, r, this.#width - r);
		}
		if (this.y < r) {
			this.#vy = Math.abs(this.#vy);
			this.y = r;
		}

		if (this.#vy > 0 && this.y + r >= this.#floor) {
			const offset = (this.x - this.paddle) / this.#half;
			if (Math.abs(offset) > 1 + r / this.#half) {
				this.lives--;
				if (!this.lives) this.#drop(speed);
				else {
					this.phase = 'serving';
					this.#timer = 0.85;
				}
				return;
			}
			this.y = this.#floor - r;
			this.#returnBall(offset);
			this.bounces++;
			return;
		}

		// Header items and the home link shatter on contact without
		// deflecting the ball back at the player during the first serve.
		for (const { node, rect } of this.#targets) {
			if (node.inert || !touches(this.x, this.y, r, rect.left, rect.top, rect.right, rect.bottom))
				continue;
			this.#broken.add(node);
			node.inert = true;
			node.style.visibility = 'hidden';
			this.impacts.push({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 });
		}

		if (this.y - r > this.#top + rows * this.#cellH) return;
		for (const [i, block] of cargo.entries()) {
			if (this.cleared.has(i)) continue;
			const left = this.#left + block.x * this.#cellW;
			const top = this.#top + block.y * this.#cellH;
			const right = left + this.#cellW;
			const bottom = top + this.#cellH;
			if (!touches(this.x, this.y, r, left, top, right, bottom)) continue;

			if (lastY + r <= top || lastY - r >= bottom || (lastX > left && lastX < right)) {
				this.#vy *= -1;
			} else {
				this.#vx *= -1;
			}
			this.x = lastX;
			this.y = lastY;
			// A hit knocks loose the cargo directly above and below it.
			// Lettered crates also burst sideways into the next stacks.
			for (const [j, neighbor] of cargo.entries()) {
				const across = Math.abs(neighbor.x - block.x);
				const vertical = Math.abs(neighbor.y - block.y);
				if (block.mark === '#' ? across === 0 && vertical <= 1 : across + vertical <= 2) {
					this.cleared.add(j);
				}
			}
			if (this.cleared.size === cargo.length) this.#drop(speed);
			break;
		}
	}

	#drop(speed: number) {
		this.phase = 'falling';
		this.releaseKeys();
		this.elapsed = 0;
		this.plankOrigin = this.paddle / this.#width;
		// Switch from the constant arcade speed to gravity for the last bounce.
		this.#vx *= speed * 0.36;
		this.#vy *= speed * 0.5;
	}

	#restoreControls() {
		for (const node of this.#broken) {
			node.inert = false;
			node.style.removeProperty('visibility');
			if (!this.reducedMotion)
				node.animate(
					[
						{ opacity: 0, transform: 'translateY(-8px)' },
						{ opacity: 1, transform: 'none' }
					],
					{ duration: 320, easing: 'ease-out' }
				);
		}
		this.#broken.clear();
		this.impacts = [];
	}

	#finish(dt: number) {
		this.elapsed += dt;
		if (this.phase === 'crane') {
			if (this.elapsed >= (this.reducedMotion ? 1.8 : 4.5)) {
				this.#restoreControls();
				this.phase = 'gone';
			}
			return;
		}
		if (this.phase === 'fireworks') {
			if (!this.reducedMotion && this.elapsed < showLength) return;
			this.phase = 'returning';
			this.elapsed = 0;
			this.#nextBlock = 0;
			this.#restoreControls();
		}
		if (this.phase === 'returning') {
			this.#returnToPlay();
			return;
		}
		const r = this.#radius;
		const ground = this.#ground - r;
		const stride = clamp(this.#width * 0.45, 200, 620) * dt;
		const claw = this.#half * 0.56;
		const carry = this.#floor + this.#half * 0.27 - r;
		if (this.phase === 'falling') {
			this.#vy += 1800 * dt;
			this.x += this.#vx * dt;
			this.y += this.#vy * dt;
			this.spin += this.#vx * dt * 1.2;
			if (this.x < r || this.x > this.#width - r) {
				this.#vx *= -1;
				this.x = clamp(this.x, r, this.#width - r);
			}
			if (this.y < r) {
				this.y = r;
				this.#vy = 0;
			}
			if (this.y < ground) return;
			this.y = ground;
			if (this.#vy > 400) {
				this.#vy *= -0.18;
				this.#vx *= 0.4;
				return;
			}
			this.#exit = this.x < this.#width / 2 ? 1 : -1;
			this.phase = 'collecting';
		}
		if (this.phase === 'collecting') {
			this.y = ground;
			const { delay, duration, pause } = paddleToss;
			const wait = this.reducedMotion ? 0.56 : delay + duration + pause;
			if (!this.lives && this.elapsed < wait) return;
			const gap = this.x + this.#exit * claw - this.paddle;
			this.paddle += clamp(gap, -stride, stride);
			if (Math.abs(gap) > stride) return;
			this.phase = 'lifting';
			this.#timer = 0;
		}
		if (this.phase === 'lifting') {
			this.#timer = Math.min(1, this.#timer + dt / 0.35);
			this.y = ground + (carry - ground) * Math.sin((this.#timer * Math.PI) / 2);
			if (this.#timer < 1) return;
			this.phase = 'leaving';
		}
		if (this.phase === 'leaving') {
			this.paddle += this.#exit * stride * 0.75;
			this.x = this.paddle - this.#exit * claw;
			this.y = carry;
			if (this.paddle < -this.#half || this.paddle > this.#width + this.#half) {
				this.phase = this.lives ? 'fireworks' : 'crane';
				if (!this.lives) this.elapsed = 0;
			}
		}
	}

	#returnToPlay() {
		const time = this.reducedMotion ? this.elapsed * 3 : this.elapsed;
		while (this.#nextBlock < rebuild.length && rebuild[this.#nextBlock].at <= time) {
			this.cleared.delete(rebuild[this.#nextBlock++].index);
		}
		const journey = Math.min(1, time / 1.36);
		const lift = Math.min(1, Math.max(0, (time - 1.24) / 0.42));
		this.paddle = this.#width / 2 + this.#exit * (this.#width / 2 + this.#half) * (1 - journey);
		this.x = this.paddle - this.#exit * this.#half * 0.56 * (1 - lift);
		this.y =
			this.#floor -
			this.#radius +
			this.#half * (0.27 * (1 - lift) - 0.62 * Math.sin(Math.PI * lift));
		if (time < 1.7) return;
		this.lives = 3;
		this.spin = this.bounces = 0;
		this.phase = 'ready';
	}

	#returnBall(offset: number) {
		// Centre hits guide the ball toward the remaining cargo. Edge
		// shots let the player aim wide and bank off the walls.
		const desired = clamp(offset, -1, 1) * 1.07;
		let angle = desired;
		const sweetSpot = cargo.length - this.cleared.size <= 8 ? 0.4 : 0.18;
		let margin = Math.abs(offset) < sweetSpot ? Math.PI : 0.23;
		for (const [i, block] of cargo.entries()) {
			if (this.cleared.has(i)) continue;
			const dx = this.#left + (block.x + 0.5) * this.#cellW - this.x;
			const dy = this.y - this.#top - (block.y + 0.5) * this.#cellH;
			const target = Math.atan2(dx, dy);
			const difference = Math.abs(target - desired);
			if (difference < margin) {
				angle = target;
				margin = difference;
			}
		}
		this.#vx = Math.sin(angle);
		this.#vy = -Math.cos(angle);
	}
}
