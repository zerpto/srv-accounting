use loco_rs::{app::AppContext, auth::jwt::JWT};
use serde_json::{Map, Value};
use uuid::Uuid;

fn sign(ctx: &AppContext, user: Uuid, claims: Map<String, Value>) -> String {
    let secret = &ctx.config.get_jwt_config().expect("jwt config").secret;
    JWT::new(secret)
        .generate_token(3600, format!("usr-{user}"), claims)
        .expect("a token")
}

/// A signed access token for `user` in `tenant`, shaped like IAM's: the `pid`
/// is `usr-<uuid>` and the `tenant_id` claim is `ten-<uuid>`.
pub fn token_for(ctx: &AppContext, user: Uuid, tenant: Uuid) -> String {
    let mut claims = Map::new();
    claims.insert(
        "tenant_id".to_string(),
        Value::String(format!("ten-{tenant}")),
    );
    sign(ctx, user, claims)
}

/// A signed access token for a `user` who has no company yet.
pub fn token_without_tenant(ctx: &AppContext, user: Uuid) -> String {
    sign(ctx, user, Map::new())
}
