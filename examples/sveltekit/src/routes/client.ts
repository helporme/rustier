import { rs } from 'rustier';

export function greet(): string {
	return rs`String::from("hello from client")`;
}
