use rustier::{Js, JsError, JsValue, js};

pub fn for_each_word(text: String, visit: JsValue) -> Result<(), JsError> {
    let env = visit.env();

    for word in text.split_whitespace() {
        js!(@{visit.clone()}(@{word})).at(env)?;
    }

    Ok(())
}

#[derive(Js)]
pub struct User {
    pub name: String,
    pub age: u32,
    pub favorite_colors: Vec<String>,
}
