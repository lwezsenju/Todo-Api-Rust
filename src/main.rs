use actix_web::{App, HttpResponse, HttpServer, Responder, delete, get, post, put, web};
use sea_orm::{ActiveModelTrait, ActiveValue, ConnectionTrait, Database, DatabaseConnection, EntityTrait, IntoActiveModel, ModelTrait, Statement};
use serde::Deserialize;
use todo::{Entity as TodoEntity, ActiveModel as TodoActiveModel};
mod todo;
#[actix_web::main]
async fn main() {
    let conn = db().await;

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(conn.clone()))
            .service(todo_list)
            .service(add_todo)
            .service(get_single_todo)
            .service(delete_todo)
            .service(update_todo)
    })
        .bind("0.0.0.0:3000")
        .unwrap()
        .run()
        .await
        .unwrap()
}

#[get("/todo_list")]
async fn todo_list(conn: web::Data<DatabaseConnection>)-> impl Responder{
    let todos = TodoEntity::find().all(conn.get_ref()).await.unwrap();
    let todos_json = serde_json::to_string_pretty(&todos).unwrap();
    HttpResponse::Ok().body(todos_json)
}


#[get("/todo/{id}")]
async fn get_single_todo(conn: web::Data<DatabaseConnection>, path: web::Path<i32>)-> impl Responder {
    let id = path.into_inner();

    let todo_op = TodoEntity::find_by_id(id).one(conn.get_ref()).await.unwrap();

    match todo_op{
        None=>{
            let msg = format!("No todo : {id} found");
            HttpResponse::NotFound().body(msg)
        },
        Some(todo)=>{
            let todo_json = serde_json::to_string_pretty(&todo).unwrap();
            HttpResponse::Ok().body(todo_json)
        }

    }

}

#[delete("/delete_todo/{id}")]
async fn delete_todo(conn: web::Data<DatabaseConnection>, path: web::Path<i32>)-> impl Responder {
    let id = path.into_inner();

    let todo_op = TodoEntity::find_by_id(id).one(conn.get_ref()).await.unwrap();

    match todo_op{
        None=>{
            let msg = format!("No todo : {id} found");
            HttpResponse::NotFound().body(msg)
        },
        Some(todo)=>{
            todo.delete(conn.get_ref()).await.unwrap();
            HttpResponse::Ok().body("Todo Deleted!")
        }

    }

}
#[put("/update_todo/{id}")]
async fn update_todo(conn: web::Data<DatabaseConnection>, path: web::Path<i32>, todo_req: web::Json<TodoReq>)-> impl Responder {
    let id = path.into_inner();

    let todo_op = TodoEntity::find_by_id(id).one(conn.get_ref()).await.unwrap();

    match todo_op{
        None=>{
            let msg = format!("No todo : {id} found");
            HttpResponse::NotFound().body(msg)
        },
        Some(todo)=>{
            let mut todo = todo.into_active_model();
            todo.content= ActiveValue::Set(todo_req.content.clone());
            todo.update(conn.get_ref()).await.unwrap();
            HttpResponse::Ok().body("Todo Updated!")
        }

    }

}

#[post("/add_todo")]
async fn add_todo(conn: web::Data<DatabaseConnection>, todo_req: web::Json<TodoReq>)-> impl Responder
{
    let todo = TodoActiveModel {
        content : ActiveValue::set(todo_req.content.clone()),
        ..Default::default()
    };
    todo.insert(conn.get_ref()).await.unwrap();
    HttpResponse::Ok().body("Todo added")
}



async fn db()->DatabaseConnection{
    let conn = Database::connect("sqlite://db.sqlite").await.unwrap();
    let db_backend = conn.get_database_backend();

    let stmt = Statement::from_string(db_backend,"
    CREATE TABLE IF NOT EXISTS todos (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        content TEXT )");
    conn.execute(stmt).await.unwrap();
    conn
}


#[derive(Deserialize)]
struct TodoReq {
    content: String, 
}