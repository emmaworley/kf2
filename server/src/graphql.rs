use async_graphql::{EmptyMutation, EmptySubscription, Object, Schema};

pub struct Query;

#[Object]
impl Query {
    async fn hello(&self) -> &str {
        "hello world!"
    }
}

pub type Kf2Schema = Schema<Query, EmptyMutation, EmptySubscription>;

pub fn build_schema() -> Kf2Schema {
    Schema::build(Query, EmptyMutation, EmptySubscription).finish()
}
