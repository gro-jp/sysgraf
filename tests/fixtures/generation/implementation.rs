use axum::{Router,Form,extract::State,http::StatusCode,routing::{get,post}};
use maud::{html,Markup};
use serde::Deserialize;
use std::sync::{Arc,Mutex};
type Tasks=Arc<Mutex<Vec<String>>>;
#[derive(Deserialize)]
struct NewTask { title:String }
fn list(tasks:&[String])->Markup {html! {ul {@for task in tasks {li {(task)}}}}}
async fn index(State(tasks):State<Tasks>)->Markup {
    let tasks=tasks.lock().unwrap();
    html! {(maud::DOCTYPE) html lang="en" {head {meta charset="utf-8";title {"Tasks"} script defer src="/static/htmx.min.js" {}}
        body {main {h1 {"Tasks / タスク"} form hx-post="/tasks" hx-target="#tasks" {label for="title" {"Title / 名前"} input id="title" name="title" required; button {"Add / 追加"}} div id="tasks" {(list(&tasks))}}}}
    }
}
async fn create(State(tasks):State<Tasks>,Form(input):Form<NewTask>)->Result<(StatusCode,Markup),(StatusCode,Markup)> {
    let title=input.title.trim();
    if title.is_empty() {return Err((StatusCode::UNPROCESSABLE_ENTITY,html!{p role="alert" {"Enter a title / 名前を入力してください"}}));}
    let mut tasks=tasks.lock().unwrap();tasks.push(title.to_owned());Ok((StatusCode::CREATED,list(&tasks)))
}
pub fn router()->Router {
    Router::new().route("/",get(index)).route("/tasks",post(create)).route("/static/htmx.min.js",get(|| async {([("content-type","text/javascript; charset=utf-8")],include_str!("../static/htmx.min.js"))})).with_state(Tasks::default())
}
