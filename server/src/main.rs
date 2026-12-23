mod graphql;

use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{Router, extract::State, routing::post};
use tower_http::cors::CorsLayer;

type Result<V> = std::result::Result<V, Box<dyn std::error::Error>>;

async fn handle_graphql(
    State(schema): State<graphql::Kf2Schema>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

#[tokio::main]
async fn main() -> Result<()> {
    let schema = graphql::build_schema();    

    let app = Router::new()
        .route("/graphql", post(handle_graphql))
        .with_state(schema)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:1234").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
