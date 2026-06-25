use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};

use jsonwebtoken::{
    decode,
    DecodingKey,
    Validation,
};

use crate::models::jwt_claims::Claims;

pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req.headers().get("Authorization");

    println!("{:?}", auth_header);

    if auth_header.is_none(){
        return Err(StatusCode::UNAUTHORIZED);
    }

    let auth_header = auth_header
        .unwrap()
        .to_str()
        .unwrap();

    if !auth_header.starts_with("Bearer "){
         return Err(StatusCode::UNAUTHORIZED);
    }

    let token = auth_header.replace("Bearer ", "");

    let secret = std::env::var("JWT_SECRET").unwrap();

    println!("{:?}", secret);

    let result = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    );

    if result.is_err() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let claims = result.unwrap();

    req.extensions_mut()
        .insert(claims.claims);

    Ok(next.run(req).await)
}