use rustier::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(rustier::convert::Js)]
#[js(case = "camelCase")]
pub struct Record<T> {
    some_value: T,
    #[js(rename = "__proto__")]
    magic_key: String,
    optional: Option<bool>,
    #[js(skip)]
    _ignored: NotConvertible,
}

#[derive(Default)]
struct NotConvertible;

#[derive(Js)]
#[js(case = "snake_case")]
pub enum Fruit {
    GreenApple,
    #[js(rename = "pear!")]
    Pear,
}

#[derive(Js)]
#[js(tag = "kind")]
pub enum Item {
    Empty,
    Pair(Fruit, i16),
    Named { count: u32 },
}

#[derive(Js)]
pub enum Batch<T> {
    Empty,
    One(T),
    Many { items: Vec<T> },
}

#[derive(Js)]
pub struct Ticket<T> {
    #[js(rename = "token")]
    pub payload: Rs<T>,
    pub count: u8,
}

#[derive(Js)]
pub enum Action<T> {
    Store(Rs<T>),
}

#[derive(Js)]
pub struct Tree<T> {
    value: T,
    children: Vec<Self>,
}

#[derive(Js)]
pub struct Collections {
    array: [i32; 2],
    tuple: (f32, bool),
    vec: Vec<char>,
    set: HashSet<u8>,
    ordered_set: BTreeSet<String>,
    record: HashMap<String, Item>,
    map: BTreeMap<i32, u8>,
}

pub fn round_trip<T: Js>(input: JsValue) -> Result<JsValue, JsError> {
    JsValue::from(input.env(), input.to::<T>()?)
}
