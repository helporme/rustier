use rustier::Js;

#[derive(Js)]
#[js(case = "camelCase")]
pub struct Settings {
    display_name: String,
    enabled: bool,
}

pub fn enable(mut settings: Settings) -> Settings {
    settings.enabled = true;
    settings
}
