import { rs } from 'rustier';

const count = 100_000;
const radius = 96;
const force = 1.0;

export function createDust(text: TextMask) {
	const dust = rs`
		playground::Dust::new(${text}, ${count})?.into_handle()
	`;

	return (p: Pointer, paint: Paint) => rs`
		use playground::Dust;

		let dust: &mut Dust = ${dust};
		dust.scatter(${p}, ${radius}, ${force});
		dust.draw(${paint})
	`;
}

type Paint = (pixels: Uint8Array) => void;

export type TextMask = {
	width: number;
	height: number;
	data: Uint8ClampedArray;
	paper: number[];
};

export type Pointer = {
	x: number;
	y: number;
	down: boolean;
	dt: number;
};
