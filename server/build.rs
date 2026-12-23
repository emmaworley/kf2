use std::{env, fs, path::PathBuf};

#[path = "src/graphql.rs"]
mod graphql;

fn main() {
    let schema = graphql::build_schema();
    let schema_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("schema.graphql");
    fs::write(
        schema_path, 
        format!("// @generated automatically by kf2/server/build.rs.\n\n{}", schema.sdl()),
    ).unwrap();
}
