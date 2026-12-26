use diesel::{prelude::*, sql_types::Text};

#[declare_sql_function]
extern "SQL" {
    fn lower(x: Text) -> Text;
}
