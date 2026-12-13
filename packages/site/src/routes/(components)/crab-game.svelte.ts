import { prefersReducedMotion } from 'svelte/motion';
import { Crab, clamp, chase } from './crab.svelte';

export type CrabPhase = 'idle' | 'held' | 'thrown' | 'returning' | 'eating' | 'happy' | 'sad';

const gravity = 1600;
const sadSpeed = 105;
const arrivals = [
	{ build: 1, limit: 1 },
	{ build: 0, limit: 2 },
	{ build: -1, limit: 3 }
];

export class CrabGame {
	phase = $state<CrabPhase>('idle');
	crabs = $state.raw([new Crab(0)]);
	#winner = $state.raw<Crab | null>(null);
	arrivalCount = $state(0);
	#disappointed = $state(false);
	#sulkTime = 0;
	#walking = false;
	#nextId = 1;
	grassX = $state(0);
	grassY = $state(0);
	overF = $state(false);

	#frame = 0;
	#lastTime = 0;
	#pointer: number | null = null;
	#sample = 0;
	#grabbedAt = 0;
	#dragged = false;
	#startX = 0;
	#startY = 0;
	#origin = 0;
	#floor = 0;
	#width = 0;
	#size = 0;
	#letterBounds!: DOMRect;
	#perch!: HTMLElement;
	#letter!: HTMLElement;
	#vx = 0;
	#vy = 0;
	#meals = 0;
	#restTime = 0;

	attachPerch = (element: HTMLElement) => {
		this.#perch = element;
		return () => cancelAnimationFrame(this.#frame);
	};

	attachLetter = (element: HTMLElement) => {
		this.#letter = element;
	};

	get ready() {
		return this.phase === 'idle' || this.phase === 'sad';
	}

	pose(crab: Crab) {
		const restingPose = crab.running || crab.height ? 'watching' : 'idle';
		if (this.phase === 'idle') return restingPose;
		if (!this.#winner || this.#winner === crab) return this.phase;
		if (this.#disappointed) return 'sad';
		return restingPose;
	}

	#measure() {
		const box = this.#perch.getBoundingClientRect();
		this.#origin = box.left + box.width / 2;
		this.#floor = box.bottom;
		this.#width = document.documentElement.clientWidth;
		this.#size = box.height;
		this.#letterBounds = this.#letter.getBoundingClientRect();
	}

	// Leave room for the tallest accessory and the 24px idle hop.
	get clearance() {
		return (
			Math.max(
				...this.crabs.map(
					(crab) => crab.size * (crab.variant === 'common' || crab.variant === 'shades' ? 1 : 1.5)
				)
			) + 24
		);
	}

	// A slot fits a large newcomer and a short run-up. Reserve any extra
	// space taken by grown crabs before deciding how many guests can join.
	get #capacity() {
		const extra = this.crabs.reduce(
			(sum, crab) => sum + Math.max(0, 2 * crab.radius - 2 * this.#size),
			0
		);
		return Math.max(1, Math.floor((this.#width - extra - 16) / (this.#size * 2.2)));
	}

	#arrange() {
		// Crabs may have overtaken one another since the last meal.
		this.crabs = [...this.crabs].sort((a, b) => a.x - b.x);
		const group = this.crabs.filter((crab) => !crab.leaving);
		if (group.length === 1) {
			const edge = group[0].radius + 8;
			group[0].home = clamp(this.#origin, edge, this.#width - edge) - this.#origin;
			return;
		}

		// Centre the cluster under the F. Keep the same uneven gaps between rounds.
		const bodies = group.reduce((sum, crab) => sum + 2 * crab.radius, 0);
		const gaps = group.slice(1).reduce((sum, crab) => sum + crab.gap, 0);
		const scale = Math.min(1, (this.#width - bodies - 16) / gaps);
		const span = bodies + gaps * scale;
		const food = this.#letterBounds.left + this.#letterBounds.width / 2;
		let x = clamp(food - span / 2, 8, this.#width - span - 8) - this.#origin;
		for (const crab of group) {
			if (crab !== group[0]) x += crab.gap * scale;
			crab.home = Math.round(x + crab.radius);
			x += 2 * crab.radius;
		}
	}

	#invite(winner: Crab) {
		this.#meals++;
		winner.meals++;
		winner.resize(this.#size);
		const { build, limit } = arrivals[Math.floor(Math.random() * arrivals.length)];
		const left = this.crabs.indexOf(winner);
		const right = this.crabs.length - left - 1;
		const spare = this.#capacity - this.crabs.length;
		// Retire crabs from the far edge, always leaving the winner on screen.
		const max = Math.min(limit, spare + Math.max(left, right));
		this.arrivalCount = max > 0 ? 1 + Math.floor(Math.random() * max) : 0;
		const retire = Math.max(0, this.arrivalCount - spare);
		// Prefer keeping well-fed crabs when either edge can make room.
		const mealsAt = (start: number) =>
			this.crabs.slice(start, start + retire).reduce((sum, crab) => sum + crab.meals, 0);
		const difference = mealsAt(0) - mealsAt(this.crabs.length - retire);
		const fromLeft =
			left < retire ||
			(right >= retire && (difference > 0 || (!difference && Math.random() < 0.5)));
		const direction = fromLeft ? 1 : -1;
		const entrance = (fromLeft ? 0 : this.#width) - this.#origin;
		let exit = entrance + direction * this.#width;
		for (let i = 0; i < retire; i++) {
			const crab = this.crabs[fromLeft ? this.crabs.length - retire + i : retire - 1 - i];
			crab.leaving = true;
			crab.home = exit + direction * crab.radius;
			exit += direction * (crab.radius * 2 + crab.gap);
		}
		let edge = entrance;
		const guests = Array.from({ length: this.arrivalCount }, () => {
			const crab = new Crab(this.#nextId++, build);
			crab.resize(this.#size);
			crab.x = edge - direction * crab.radius;
			edge -= direction * (crab.radius * 2 + crab.gap);
			return crab;
		});
		this.crabs = fromLeft ? [...guests.reverse(), ...this.crabs] : [...this.crabs, ...guests];
		this.#arrange();
		this.#walking = true;
	}

	#start() {
		cancelAnimationFrame(this.#frame);
		this.#measure();
		for (const crab of this.crabs) crab.resize(this.#size);
		this.#arrange();
		if (this.phase === 'idle' && !this.#walking) {
			for (const crab of this.crabs) crab.rest();
		}
		this.#walking = false;
		this.#vx = this.#vy = this.#restTime = 0;
		this.#lastTime = performance.now();
		this.#frame = requestAnimationFrame(this.#tick);
	}

	grab = (event: PointerEvent) => {
		if (!this.ready || !event.isPrimary || event.button !== 0) return;
		// Stop Safari from starting a text selection when the grabbed image disappears.
		event.preventDefault();
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		this.#start();
		this.#pointer = event.pointerId;
		this.#dragged = false;
		this.#startX = event.clientX;
		this.#startY = event.clientY;
		this.#grabbedAt = this.#sample = event.timeStamp;
		this.phase = 'held';
		this.#place(event);
	};

	#place({ clientX, clientY }: Pick<PointerEvent, 'clientX' | 'clientY'>) {
		const f = this.#letterBounds;
		this.overF =
			clientX >= f.left - 14 &&
			clientX <= f.right + 14 &&
			clientY >= f.top - 46 &&
			clientY <= f.bottom;
		this.grassX = clientX - this.#origin;
		this.grassY = this.#floor - clientY;
		if (Math.hypot(clientX - this.#startX, clientY - this.#startY) > 5) this.#dragged = true;
	}

	scroll = () => {
		if (this.phase !== 'held') return;
		const clientY = this.#floor - this.grassY;
		this.#floor = this.#perch.getBoundingClientRect().bottom;
		this.#letterBounds = this.#letter.getBoundingClientRect();
		this.#place({ clientX: this.grassX + this.#origin, clientY });
	};

	move = (event: PointerEvent) => {
		if (event.pointerId !== this.#pointer) return;
		const x = this.grassX;
		const y = this.grassY;
		this.#place(event);
		const dt = Math.max(0.008, (event.timeStamp - this.#sample) / 1000);
		this.#vx = clamp(0.4 * this.#vx + (0.6 * (this.grassX - x)) / dt, -950, 950);
		this.#vy = clamp(0.4 * this.#vy + (0.6 * (this.grassY - y)) / dt, -700, 600);
		this.#sample = event.timeStamp;
	};

	release = (event: PointerEvent) => {
		if (event.pointerId !== this.#pointer) return;
		this.#pointer = null;
		this.#place(event);
		if (!this.#dragged && event.timeStamp - this.#grabbedAt < 300) {
			this.#offer();
			return;
		}
		if (this.overF) {
			this.#putBack();
			return;
		}
		// A paused hand drops the grass without reusing an earlier flick.
		if (event.timeStamp - this.#sample > 100) this.#vx = this.#vy = 0;
		this.phase = 'thrown';
	};

	// A tap or keyboard activation tosses a small arc into the open space.
	offer = (event: MouseEvent) => {
		if (event.detail || !this.ready) return;
		this.#start();
		this.#offer();
	};

	#offer() {
		this.grassX = this.#letterBounds.left + this.#letterBounds.width / 2 - this.#origin;
		this.grassY = this.#floor - this.#letterBounds.top + 10;
		this.#vy = 175;
		this.#vx = Math.min(350, this.#width * 0.48);
		if (this.crabs.length > 1) {
			// Aim between rivals so a tap or keyboard toss also starts a race.
			const time =
				(this.#vy + Math.sqrt(this.#vy ** 2 + 2 * gravity * (this.grassY - 18))) / gravity;
			const target = this.#width * [0.35, 0.5, 0.65][this.#meals % 3];
			this.#vx = (target - this.#origin - this.grassX) / time;
		}
		this.overF = false;
		this.phase = 'thrown';
	}

	#putBack() {
		this.#pointer = null;
		this.overF = false;
		this.phase = 'sad';
		this.#arrange();
	}

	cancel = () => {
		if (this.phase === 'held') this.#putBack();
	};

	resize = () => {
		if (!this.#perch) return;
		cancelAnimationFrame(this.#frame);
		this.#measure();
		this.crabs = this.crabs.filter((crab) => !crab.leaving).sort((a, b) => b.meals - a.meals);
		for (const crab of this.crabs) crab.resize(this.#size);
		while (this.crabs.length > this.#capacity) this.crabs.pop();
		this.#arrange();
		this.#rest();
	};

	#rest() {
		this.phase = 'idle';
		this.#walking = false;
		this.#pointer = null;
		this.overF = false;
		this.#winner = null;
		this.#disappointed = false;
		this.crabs = this.crabs.filter((crab) => !crab.leaving);
		for (const crab of this.crabs) crab.rest();
	}

	#fly(dt: number) {
		const left = 18 - this.#origin;
		const right = this.#width - this.#origin - 18;
		this.grassX += this.#vx * dt;
		this.#vy -= gravity * dt;
		this.grassY += this.#vy * dt;
		if (this.grassX < left || this.grassX > right) {
			this.grassX = clamp(this.grassX, left, right);
			this.#vx *= -0.46;
		}
		if (this.grassY <= 18) {
			this.grassY = 18;
			this.#vy = this.#vy < -170 ? -this.#vy * 0.25 : 0;
			this.#vx *= 0.45;
			if (Math.abs(this.#vx) < 8) this.#vx = 0;
		}
	}

	#chase(dt: number, reduced: boolean) {
		if (reduced && this.phase === 'held') return;
		if (!reduced) {
			if (this.phase === 'thrown') this.#fly(dt);
			chase(
				this.crabs,
				this.grassX,
				this.grassY,
				!this.overF,
				-this.#origin,
				this.#width - this.#origin,
				dt
			);
		}
		if (this.overF) return;

		// Resolve all contacts before awarding the one piece of seagrass.
		let winner: Crab | null = null;
		let closest = Infinity;
		for (const crab of this.crabs) {
			const dx = Math.abs(this.grassX - crab.x);
			const dy = this.grassY - crab.height;
			if (!reduced && (dx > crab.radius + 5 || dy < -2 || dy > crab.size + 3)) continue;
			const distance = Math.hypot(dx, dy - crab.size * 0.55);
			if (distance < closest) {
				winner = crab;
				closest = distance;
			}
		}
		if (!winner) return;
		this.#disappointed = this.crabs.length > 1;
		this.#sulkTime = 0;
		this.#winner = winner;
		this.#pointer = null;
		this.phase = 'returning';
		this.#arrange();
	}

	#walkHome(dt: number, reduced: boolean) {
		const arriving = this.phase === 'happy' || this.phase === 'idle';
		for (let i = 0; i < this.crabs.length; i++) {
			const crab = this.crabs[i];
			if (reduced) {
				crab.rest();
				continue;
			}
			const sad = this.phase === 'sad' || (this.#disappointed && crab !== this.#winner);
			const speed = sad ? sadSpeed : crab.maxSpeed * (arriving ? 0.72 : 0.9);
			// Walk back in landing order. Wait behind slower crabs instead of pushing them.
			const left = this.crabs[i - 1];
			const right = this.crabs[i + 1];
			let target = crab.home;
			if (left && target < crab.x) {
				target = Math.min(crab.x, Math.max(target, left.x + left.radius + crab.radius));
			}
			if (right && target > crab.x) {
				target = Math.max(crab.x, Math.min(target, right.x - right.radius - crab.radius));
			}
			crab.walkHome(speed, dt, target);
		}
		if (!reduced) Crab.settle(this.crabs);
		return this.crabs.every((crab) => crab.settled);
	}

	#advance(dt: number) {
		const reduced = prefersReducedMotion.current;
		if (this.phase === 'held' || this.phase === 'thrown') {
			this.#chase(dt, reduced);
			return;
		}

		if (this.#disappointed) {
			this.#sulkTime += dt;
			if (this.#sulkTime >= 1.35) this.#disappointed = false;
		}

		const settled = this.#walkHome(dt, reduced);
		if (this.phase === 'idle') {
			this.#walking = !settled;
			return;
		}
		if (this.phase === 'sad') {
			this.#restTime += dt;
			if (settled && this.#restTime >= 1.5) this.#rest();
			return;
		}
		if (this.phase === 'returning') {
			if (!this.#winner?.settled) return;
			this.phase = 'eating';
		}
		this.#restTime += dt;
		if (this.phase === 'eating' && this.#restTime >= 1.2 && this.#winner) {
			this.phase = 'happy';
			this.#disappointed = false;
			this.#restTime = 0;
			this.#invite(this.#winner);
		} else if (this.phase === 'happy' && this.#restTime >= 1.5) {
			if (this.crabs.some((crab) => crab.leaving && !crab.settled)) return;
			this.crabs = this.crabs.filter((crab) => !crab.leaving);
			this.#winner = null;
			this.phase = 'idle';
			// The next toss can start while newcomers are still crossing the screen.
			this.#walking = !settled;
		}
	}

	#tick = (now: number) => {
		let dt = clamp((now - this.#lastTime) / 1000, 0, 0.08);
		this.#lastTime = now;
		// Keep collisions reliable when a fast throw spans several pixels per frame.
		while (dt > 0 && (this.phase !== 'idle' || this.#walking)) {
			const step = Math.min(dt, 1 / 120);
			this.#advance(step);
			dt -= step;
		}
		if (this.phase !== 'idle' || this.#walking) this.#frame = requestAnimationFrame(this.#tick);
	};
}
