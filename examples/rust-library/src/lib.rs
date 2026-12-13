use rustier::{JsError, JsValue, js};

pub fn for_each_word(text: String, visit: JsValue) -> Result<(), JsError> {
    let env = visit.env();

    for word in text.split_whitespace() {
        js!(@{visit.clone()}(@{word.to_owned()})).at(env)?;
    }

    Ok(())
}
