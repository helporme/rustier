const gravity = 1050;
const clearance = 2;
const rareChance = 0.15;
const rareVariants = ['top-hat', 'knife', 'shades', 'crown', 'flower'] as const;

export const clamp = (n: number, min: number, max: number) => Math.max(min, Math.min(max, n));

// Positions are CSS pixels from the original perch, positive upwards.
export class Crab {
	readonly id: number;
	readonly build: number;
	readonly variant: 'common' | (typeof rareVariants)[number];
	readonly gap: number;
	readonly maxSpeed: number;
	meals = 0;
	size = $state(0);
	x = $state(0);
	height = $state(0);
	running = $state(false);
	spark = $state(false);
	home = 0;
	leaving = false;
	#vx = 0;
	#vy = 0;
	#previousX = 0;
	#previousHeight = 0;
	#minX = 0;
	#maxX = 0;
	#cooldown = 0;
	#spring = 1;
	#flash = 0;

	constructor(id: number, build = 0) {
		this.id = id;
		this.build = build;
		// The resident crab is always the same, including during hydration.
		this.variant =
			id !== 0 && Math.random() < rareChance
				? rareVariants[Math.floor(Math.random() * rareVariants.length)]
				: 'common';
		this.gap = id === 0 ? 14 : 8 + Math.floor(Math.random() * 20);
		this.maxSpeed = 190 - build * 22 + (id === 0 ? 0 : Math.random() * 16 - 8);
	}

	get radius() {
		return this.size * 0.75;
	}

	get shell() {
		// Feet land below the tips of the raised claws.
		return this.size * 0.8;
	}

	resize(base: number) {
		// Recompute from the original build so resizing preserves every meal.
		const initial = base + this.build * (base <= 32 ? 8 : 16);
		this.size = Math.min(base * 3.5, 2 * Math.round((initial * 1.15 ** this.meals) / 2));
	}

	rest() {
		this.x = this.home;
		this.height = this.#vx = this.#vy = this.#flash = 0;
		this.#cooldown = Math.random() * 0.3;
		this.#spring = 1;
		this.running = this.spark = false;
	}

	#jump(rise: number) {
		this.#vy = Math.sqrt(2 * gravity * rise);
	}

	// Choose a velocity from the current neighbourhood before anyone moves.
	steer(crabs: Crab[], x: number, y: number, canHop: boolean, dt: number) {
		const dx = x - this.x;
		let separation = 0;
		let obstacle = 0;
		let headroom = true;
		let supported = this.height === 0;
		for (const other of crabs) {
			if (other === this) continue;
			const offset = other.x - this.x;
			const gap = Math.abs(offset) - this.radius - other.radius;
			if (gap > this.size) continue;
			if (other.height >= this.height + this.shell) {
				if (gap < clearance) headroom = false;
				continue;
			}
			const rise = other.height + other.shell - this.height;
			if (rise <= 0.01) {
				// Only a planted foot can push off. A bounce already has upward velocity.
				if (rise >= -0.01 && gap < 0 && this.#vy === 0 && other.#vy === 0) supported = true;
				continue;
			}
			separation -= Math.sign(offset) * Math.max(0, 10 - gap) * 22;
			if (
				offset * dx > 0 &&
				Math.abs(dx) > this.radius * 0.8 &&
				gap < 8 + Math.max(0, Math.sign(dx) * (this.#vx - other.#vx)) * 0.15 &&
				other.height - this.height < other.shell * 0.5
			) {
				obstacle = Math.max(obstacle, rise);
			}
		}

		if (canHop && headroom && supported && this.#cooldown <= 0) {
			if (obstacle) {
				this.#jump(obstacle + this.size * (0.32 + Math.random() * 0.4));
			} else if (
				y > this.height + this.size &&
				(this.height > 0 || Math.abs(dx) < this.size * 1.6)
			) {
				this.#jump(this.size * (0.42 + Math.random() * 0.25));
			}
		}

		// Even a distant target should not drive the whole group through a blocker.
		const pursuit = clamp(dx * 9, -this.maxSpeed, this.maxSpeed);
		const desired = clamp(pursuit + separation, -this.maxSpeed, this.maxSpeed);
		// Preserve momentum through a jump so crabs can clear a neighbour.
		const acceleration = this.height ? 280 : 1300;
		this.#vx += clamp(desired - this.#vx, -acceleration * dt, acceleration * dt);
	}

	advance(dt: number, left: number, right: number) {
		this.#previousX = this.x;
		this.#previousHeight = this.height;
		this.#flash -= dt;
		this.spark = this.#flash > 0;
		this.#cooldown -= dt;

		// Limit displacement as well as velocity, including collision corrections.
		// A newcomer still outside the viewport must walk in from its actual position.
		const stride = this.maxSpeed * dt;
		this.#minX = Math.max(this.x - stride, Math.min(this.x, left + this.radius));
		this.#maxX = Math.min(this.x + stride, Math.max(this.x, right - this.radius));
		this.x = clamp(this.x + this.#vx * dt, this.#minX, this.#maxX);
		this.#fall(dt);
	}

	#fall(dt: number) {
		if (!this.height && !this.#vy) return;
		this.height = Math.max(0, this.height + (this.#vy - 0.5 * gravity * dt) * dt);
		this.#vy -= gravity * dt;
		if (!this.height) {
			this.#vy = 0;
			this.#cooldown = 0.18 + Math.random() * 0.55;
			this.#spring = 1;
		}
	}

	#landOn(lower: Crab, jumping: boolean) {
		const surface = lower.height + lower.shell;
		if (this.height >= surface) return;
		const impact = lower.#vy - this.#vy;
		this.height = surface;
		// Stop the lower shell lifting a whole pile. A falling crab springs
		// up and slides down the side it hit, carrying some of its momentum.
		lower.#vy = Math.min(0, lower.#vy);
		if (jumping && impact > 65 && this.#vy < 0 && lower.height < lower.shell) {
			// Each rebound loses energy until the crab finds its footing.
			const lift = Math.sqrt(2 * gravity * this.size * 0.36) * this.#spring;
			this.#vy = Math.min(325, 0.48 * impact + lift);
			this.#spring *= 0.4;
			if (this.#vy > 140) lower.#flash = 0.16;
		} else {
			this.#vy = lower.#vy;
			if (this.#previousHeight > lower.#previousHeight + lower.shell + 0.01) {
				this.#cooldown = 0.08 + Math.random() * 0.1;
			}
		}
		if (jumping && impact > 65) {
			let side = Math.sign(this.x - lower.x) || Math.sign(this.#vx - lower.#vx) || 1;
			if (this.#previousX === this.#minX) side = 1;
			if (this.#previousX === this.#maxX) side = -1;
			this.#vx = side * Math.max(Math.abs(this.#vx), this.maxSpeed * 0.82);
		}
	}

	contact(other: Crab, jumping: boolean) {
		const distance = this.radius + other.radius + clearance;
		if (Math.abs(other.x - this.x) >= distance) return;
		// The previous positions distinguish a landing from a side impact.
		if (this.#previousHeight >= other.#previousHeight + other.shell - 0.01) {
			this.#landOn(other, jumping);
			return;
		}
		if (other.#previousHeight >= this.#previousHeight + this.shell - 0.01) {
			other.#landOn(this, jumping);
			return;
		}
		if (this.height >= other.height + other.shell || other.height >= this.height + this.shell)
			return;

		const a = this.x < other.x ? this : other;
		const b = a === this ? other : this;
		const overlap = distance - (b.x - a.x);
		const share = b.size / (a.size + b.size);
		const shift = Math.min(a.x - a.#minX, Math.max(overlap * share, overlap - (b.#maxX - b.x)));
		a.x -= shift;
		b.x = Math.min(b.#maxX, b.x + overlap - shift);

		const closing = a.#vx - b.#vx;
		if (closing <= 0) return;
		const bounce = closing > 110;
		const impulse = closing * (bounce ? 1.55 : 1);
		a.#vx = clamp(a.#vx - impulse * share, -a.maxSpeed, a.maxSpeed);
		b.#vx = clamp(b.#vx + impulse * (1 - share), -b.maxSpeed, b.maxSpeed);
		if (bounce) a.#flash = 0.15;
	}

	finish(dt: number) {
		this.running = Math.abs(this.x - this.#previousX) > 24 * dt && !this.height;
	}

	walkHome(speed: number, dt: number, target = this.home) {
		this.spark = false;
		this.#vx = 0;
		this.#previousHeight = this.height;
		this.#fall(dt);
		const dx = target - this.x;
		const stride = Math.min(speed, this.maxSpeed) * dt;
		this.x = Math.abs(dx) <= stride ? target : this.x + Math.sign(dx) * stride;
		this.running = this.x !== this.home && !this.height;
	}

	// Resolve a crowded landing from the floor up. A crab that has just
	// landed can support another one in the same step.
	static settle(crabs: Crab[]) {
		if (!crabs.some((crab) => crab.#previousHeight)) return;
		const byHeight = [...crabs].sort((a, b) => a.#previousHeight - b.#previousHeight);
		for (let i = 1; i < byHeight.length; i++) {
			const upper = byHeight[i];
			for (let j = 0; j < i; j++) {
				const lower = byHeight[j];
				if (Math.abs(upper.x - lower.x) >= upper.radius + lower.radius - 0.01) continue;
				if (upper.#previousHeight > lower.#previousHeight) upper.#landOn(lower, false);
			}
		}
	}

	get settled() {
		return this.x === this.home && this.height === 0;
	}
}

// A jump can change left-to-right order, so test all nearby pairs, not just
// the two crabs that were neighbours at the start of a chase.
export function chase(
	crabs: Crab[],
	x: number,
	y: number,
	jump: boolean,
	left: number,
	right: number,
	dt: number
) {
	for (const crab of crabs) crab.steer(crabs, x, y, jump, dt);
	for (const crab of crabs) crab.advance(dt, left, right);
	for (let pass = 0; pass < 5; pass++) {
		for (let i = 0; i < crabs.length; i++) {
			for (let j = i + 1; j < crabs.length; j++) crabs[i].contact(crabs[j], jump);
		}
	}
	for (const crab of crabs) crab.finish(dt);
}
