use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn evaluate(input: &str) -> Result<f64, String> {
    let expr = parse::parse(input)?;
    Ok(eval::eval(&expr))
}
