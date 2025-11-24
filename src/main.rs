use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

// Data structures
#[derive(Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    email: String,
}

#[derive(Serialize)]
struct ApiResponse {
    message: String,
    data: Option<serde_json::Value>,
}

// GET endpoint - Hello World
#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().json(ApiResponse {
        message: "Welcome to Rust API!".to_string(),
        data: None,
    })
}

// GET endpoint - Get user by ID
#[get("/users/{id}")]
async fn get_user(id: web::Path<u32>) -> impl Responder {
    let user = User {
        id: *id,
        name: format!("User {}", id),
        email: format!("user{}@example.com", id),
    };
    
    HttpResponse::Ok().json(user)
}

// POST endpoint - Create user
#[post("/users")]
async fn create_user(user: web::Json<User>) -> impl Responder {
    HttpResponse::Created().json(ApiResponse {
        message: "User created successfully!".to_string(),
        data: Some(serde_json::to_value(&user.into_inner()).unwrap()),
    })
}

// GET endpoint - List all users
#[get("/users")]
async fn list_users() -> impl Responder {
    let users = vec![
        User {
            id: 1,
            name: "Alice".to_string(),
            email: "alice@example.com".to_string(),
        },
        User {
            id: 2,
            name: "Bob".to_string(),
            email: "bob@example.com".to_string(),
        },
    ];
    
    HttpResponse::Ok().json(users)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Starting Rust API server on http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .service(hello)
            .service(get_user)
            .service(create_user)
            .service(list_users)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}