use rustier::{FromJs, JsCallError, JsValue, ToJs};

#[derive(FromJs, ToJs)]
#[js(case = "camelCase")]
pub struct Settings {
    display_name: String,
    enabled: bool,
}

pub fn enable(input: JsValue) -> Result<JsValue, JsCallError> {
    let env = input.env();
    let mut settings = Settings::from_js(input)?;
    settings.enabled = true;
    settings.to_js(env)
}
