import { rs } from 'rustier';

export function greet(name = 'world'): string {
  return rs`
    let name: String = ${name};
    format!("Hello, {name}!")
  `;
}
