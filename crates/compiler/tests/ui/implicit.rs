//@ ui_drop(u8) -> JsValue
//@ ui_dynamic(bool) -> JsValue
use rustier::{JsEnv, JsError, js};

struct Guard(JsEnv);

fn release(env: JsEnv) {
    let _ = js!(ui_drop(@{1u8})).at(env);
}

impl Drop for Guard {
    fn drop(&mut self) {
        release(self.0);
    }
}

trait Run {
    fn run(&self) -> Result<(), JsError>;
}

impl Run for Guard {
    fn run(&self) -> Result<(), JsError> {
        js!(ui_dynamic(@{true})).at(self.0)
    }
}

fn entry(env: JsEnv) -> Result<(), JsError> {
    let guard = Guard(env);
    let run: &dyn Run = &guard;
    run.run()
}
