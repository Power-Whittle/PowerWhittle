//! A module's plain Lua script: handed a request, answering with what it made.

use powerwhittle_scripting::{Limits, ScriptError, run_script};
use serde_json::json;

#[test]
fn a_script_answers_its_request() {
    let source = r#"
        function run(request)
          return { doubled = request.n * 2, names = { request.name, "two" } }
        end
    "#;
    let answer = run_script(
        "double",
        source,
        &json!({ "n": 21, "name": "one" }),
        Limits::default(),
    );
    assert_eq!(
        answer,
        Ok(json!({ "doubled": 42, "names": ["one", "two"] }))
    );
}

#[test]
fn a_script_that_fails_or_never_ends_says_so_and_reaches_nothing() {
    let failed = run_script(
        "fails",
        r#"function run() error("Select a shape first.", 0) end"#,
        &json!({}),
        Limits::default(),
    );
    assert_eq!(
        failed,
        Err(ScriptError::Failed("Select a shape first.".into()))
    );
    let looping = run_script(
        "loops",
        "function run() while true do end end",
        &json!({}),
        Limits::default(),
    );
    assert_eq!(looping, Err(ScriptError::TooLong));
    let reaching = run_script(
        "reaches",
        "function run() return io.open('x') end",
        &json!({}),
        Limits::default(),
    );
    assert!(
        matches!(reaching, Err(ScriptError::Failed(_))),
        "{reaching:?}"
    );
    let empty = run_script("empty", "local x = 1", &json!({}), Limits::default());
    assert!(
        matches!(empty, Err(ScriptError::Failed(why)) if why.contains("function run(request)"))
    );
}
