import { rs } from 'rustier';

export function load() {
	return { greeting: rs`String::from("Hello from server")` as string };
}
