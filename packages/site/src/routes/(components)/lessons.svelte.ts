import { SvelteMap } from 'svelte/reactivity';
import { SnippetActions } from '#lib/ui/components/playground-snippet';

export class Lesson {
	code = $state('');
	readonly actions = new SnippetActions(() => ({
		title: this.filename,
		typescript: this.driver ?? this.code,
		rust: this.driver ? this.code : undefined,
		initialFile: this.driver ? 'playground.rs' : 'index.ts'
	}));
	constructor(
		readonly filename: string,
		source: string,
		readonly driver?: string
	) {
		this.code = source;
	}
}

export function createIntro() {
	return new Lesson(
		'main.ts',
		`import { rs } from 'rustier'

const text = 'The quick brown fox'
const words = rs\`
  let text: String = \${text};
  text.split_whitespace()
      .count() as u32
\`
console.log(words)`
	);
}
export class ExampleGroup {
	selected = $state('');
	readonly lessons: SvelteMap<string, Lesson>;
	constructor(
		readonly label: string,
		entries: [string, Lesson][]
	) {
		this.lessons = new SvelteMap(entries);
		this.selected = entries[0][0];
	}
	get lesson() {
		return this.lessons.get(this.selected)!;
	}
}
export function createExamples() {
	return [
		{
			title: 'Rust in JS',
			description:
				'Write Rust directly in JavaScript using the `rs` template. Pass JavaScript values with `${}` and get the result back just like a regular function call.',
			group: new ExampleGroup('Rust in JS examples', [
				[
					'Reverse',
					new Lesson(
						'reverse.js',
						`import { rs } from 'rustier'

const text = 'rustier'
const reversed = rs\`
  let s: String = \${text};
  s.chars().rev()
    .collect::<String>()
\`

console.log(reversed)`
					)
				],
				[
					'Words',
					new Lesson(
						'words.js',
						`import { rs } from 'rustier'

const sentence = 'One small step'
const count = rs\`
  let text: String = \${sentence};
  text.split_whitespace().count() as u32
\`

console.log(count)`
					)
				],
				[
					'Slug',
					new Lesson(
						'slug.js',
						`import { rs } from 'rustier'

const title = 'Rust in JavaScript'
const slug = rs\`
  let title: String = \${title};
  title.to_lowercase()
    .split_whitespace()
    .collect::<Vec<_>>()
    .join("-")
\`

console.log(slug)`
					)
				]
			])
		},
		{
			title: 'And vice versa',
			description:
				'Call JavaScript from Rust with the `js!` macro. Pass Rust values into JavaScript with `@{}`.',
			group: new ExampleGroup('JavaScript in Rust examples', [
				[
					'URL',
					rustLesson(
						`use rustier::{js, JsEnv};

pub fn process(env: JsEnv) {
  let query = "rust parser".to_owned();
  js!(
    const url = new URL(
      "https://crates.io/search"
    );
    url.searchParams.set(
      "q", @{query}
    );
    console.log(url.href);
  ).at(env).unwrap();
}`
					)
				],
				[
					'Currency',
					rustLesson(`use rustier::{js, JsEnv};

pub fn process(env: JsEnv) {
  let price = 1299.5_f64;
  js!(
    const usd = new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD"
    });
    console.log(usd.format(@{price}));
  ).at(env).unwrap();
}`)
				],
				[
					'Date',
					rustLesson(`use rustier::{js, JsEnv};

pub fn process(env: JsEnv) {
  let seconds = 1_700_000_000_u32;
  js!(
    const date = new Date(@{seconds} * 1000);
    console.log(date.toISOString());
  ).at(env).unwrap();
}`)
				]
			])
		},
		{
			title: 'Pass anything',
			description:
				'Add `#[derive(Js)]` to a Rust struct to pass it between JavaScript and Rust.\n\nRustier automatically generates optimized JavaScript and Rust code to transfer values of that type.',
			group: new ExampleGroup('Conversion examples', [
				['Struct', rustLesson(order)],
				['List', rustLesson(list)],
				['Map', rustLesson(scores)]
			]),
			showValues: true
		}
	];
}

function rustLesson(source: string) {
	return new Lesson(
		'playground.rs',
		source,
		"import { rs, env } from 'rustier'\n\nrs`playground::process(${env})`"
	);
}

const order = `use rustier::{js, Js, JsEnv, JsError};

#[derive(Js)]
struct Order {
  price: u32,
  quantity: u32,
}

pub fn process(env: JsEnv) -> Result<(), JsError> {
  let order = js!(Order;
    return { price: 12, quantity: 3 };
  ).at(env)?;

  let total = order.price * order.quantity;
  js!(console.log(@{total})).at(env)
}`;

const list = `use rustier::{js, JsEnv, JsError};

pub fn process(env: JsEnv) -> Result<(), JsError> {
  let mut fruit = js!(Vec<String>;
    return ["pear", "apple", "pear"];
  ).at(env)?;

  fruit.sort_unstable();
  fruit.dedup();

  js!(console.log(@{fruit})).at(env)
}`;

const scores = `use rustier::{js, JsEnv, JsError};
use std::collections::BTreeMap;

pub fn process(env: JsEnv) -> Result<(), JsError> {
  let scores = js!(BTreeMap<String, u32>;
    return { Ada: 8, Lin: 12 };
  ).at(env)?;

  let winner = scores.into_iter()
    .max_by_key(|(_, score)| *score)
    .map(|(name, _)| name);

  js!(console.log(@{winner})).at(env)
}`;
